//! Errors to Sentry, outside the core: `main` initializes the client and adds [`layers`] with
//! `Components::tracing_layer`. Without `SENTRY_DSN` the client is disabled and the layers do
//! nothing, so local development and the tests need no configuration.
//!
//! What reaches Sentry is what the core already logs, so the logging rules hold: no headers,
//! tokens, query strings, bodies or personal data.
//! - Each `ERROR` event becomes an issue: an internal error (`500`, with its cause chain and
//!   without PostgreSQL `DETAIL`/`HINT`) or a panic.
//! - `tower_http`'s "response failed" for a `5xx` is the same failure seen from the response, so
//!   it is only a breadcrumb; that keeps one issue per failure, and a `503` (an unavailable
//!   database, a timeout: logged as `WARN`) creates none. Availability is watched with the
//!   metrics and `/health/ready`, not with error issues.
//! - `INFO` and `WARN` events are breadcrumbs: the context leading to the next issue.
//! - The request span's fields (`method`, `route`, `path`, `request_id`, `user_id`, the local
//!   UUID) go with each issue, to find its logs by `request_id`. The request ID is also the
//!   `api.request_id` tag, the one the frontend (`@wernyx/monitoring`) sets from `x-request-id`:
//!   one search finds the browser's error and the API's for the same request.

use sentry::{
    ClientInitGuard, ClientOptions,
    integrations::tracing::{BreadcrumbLayer, ErrorLayer, SpanLayer},
    protocol::{Context, Event},
};
use std::sync::Arc;
use wernyx::tracing_subscriber::{
    Layer, Registry,
    filter::{LevelFilter, filter_fn},
};

/// Starts the Sentry client before the async runtime, as Sentry requires. Reads `SENTRY_DSN`
/// (without it, nothing is sent), `SENTRY_ENVIRONMENT` and `SENTRY_RELEASE` (by default, the
/// crate's name and version). Keep the guard until the end of `main`: dropping it sends the
/// pending events.
pub fn init() -> ClientInitGuard {
    sentry::init(options())
}

fn options() -> ClientOptions {
    // No IP address, cookies or request headers: the API does not send them either way, and
    // the user is already the local UUID of the request span.
    let mut options = ClientOptions::new().send_default_pii(false);
    options.release = sentry::release_name!();
    options.before_send = Some(Arc::new(|event| {
        Some(tag_request_id(title_by_cause(event)))
    }));
    options
}

/// The layers to add with `Components::tracing_layer`.
pub fn layers() -> impl Layer<Registry> + Send + Sync + 'static {
    // Only the core's request span becomes a Sentry span, to carry its fields to the issues.
    // With the default `traces_sample_rate` (0) no transaction is sent: traces go through
    // OpenTelemetry (`otel` feature), not Sentry.
    let request_span = SpanLayer::new().with_filter(filter_fn(|metadata| {
        metadata.is_span() && metadata.name() == "http_request"
    }));
    // The error layer also sees spans to read their fields; it sends none.
    let issues = ErrorLayer::new()
        .enable_span_attributes()
        .with_filter(filter_fn(|metadata| {
            metadata.is_span()
                || (*metadata.level() == tracing::Level::ERROR
                    && !metadata.target().starts_with("tower_http"))
        }));
    let breadcrumbs = BreadcrumbLayer::new().with_filter(LevelFilter::INFO);
    request_span.and_then(issues).and_then(breadcrumbs)
}

/// The tag the frontend also sets from the `x-request-id` it received.
const REQUEST_ID_TAG: &str = "api.request_id";

/// Copies the request span's `request_id` to the [`REQUEST_ID_TAG`] tag, which Sentry can
/// search across projects (context fields are not searchable).
fn tag_request_id(mut event: Event<'static>) -> Event<'static> {
    let request_id = match event.contexts.get("Rust Tracing Fields") {
        Some(Context::Other(fields)) => fields
            .get("http_request:request_id")
            .and_then(|id| id.as_str())
            .map(str::to_owned),
        _ => None,
    };
    if let Some(request_id) = request_id {
        event.tags.insert(REQUEST_ID_TAG.to_owned(), request_id);
    }
    event
}

/// The core logs every internal error as "Internal error" and every panic as "Panic", with
/// the cause in a field. Sentry groups issues by message, so without this every `500` would
/// be the same issue; the title becomes the cause (`Internal error: connection refused`).
fn title_by_cause(mut event: Event<'static>) -> Event<'static> {
    let cause = match event.contexts.get("Rust Tracing Fields") {
        Some(Context::Other(fields)) => match event.message.as_deref() {
            Some("Internal error") => fields.get("error").and_then(|error| error.as_str()),
            Some("Panic") => fields.get("panic").and_then(|panic| panic.as_str()),
            _ => None,
        },
        _ => None,
    };
    if let (Some(cause), Some(message)) = (cause, &event.message) {
        event.message = Some(format!("{message}: {cause}"));
    }
    event
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tower::ServiceExt;
    use wernyx::{
        Application,
        axum::{body::Body, http::Request, response::IntoResponse as _, routing::get},
        http::ApiError,
        tracing_subscriber::layer::SubscriberExt,
        utoipa_axum::router::OpenApiRouter,
    };

    /// The events Sentry would send for one request to `uri`, through the core's layers.
    fn events_for(uri: &str) -> Vec<Event<'static>> {
        let router = OpenApiRouter::new()
            .route(
                "/boom",
                get(|| async {
                    ApiError::Internal(anyhow::anyhow!("connection refused")).into_response()
                }),
            )
            .route(
                "/busy",
                get(|| async { ApiError::RequestTimeout.into_response() }),
            );
        let app = Application::from_router(wernyx::service_info!(), router).into_router();
        let request = Request::get(uri)
            .header("x-request-id", "req-42")
            .body(Body::empty())
            .unwrap();
        sentry::test::with_captured_events_options(
            || {
                let subscriber = Registry::default().with(layers());
                let _default = tracing::subscriber::set_default(subscriber);
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap()
                    .block_on(app.oneshot(request))
                    .unwrap();
            },
            options(),
        )
    }

    #[test]
    fn an_internal_error_is_one_issue_titled_by_its_cause_with_the_request_id() {
        let events = events_for("/boom");
        assert_eq!(events.len(), 1, "{events:#?}");
        let event = serde_json::to_value(&events[0]).unwrap();
        assert_eq!(event["message"], "Internal error: connection refused");
        assert_eq!(events[0].level, sentry::Level::Error);
        // The request ID is a searchable tag, the same one the frontend sets.
        assert_eq!(event["tags"][REQUEST_ID_TAG], "req-42", "{event:#}");
    }

    #[test]
    fn client_errors_and_unavailability_are_not_issues() {
        for uri in ["/missing", "/busy"] {
            assert_eq!(events_for(uri).len(), 0, "{uri}");
        }
    }

    #[test]
    fn panics_are_titled_by_their_message() {
        let mut event = Event {
            message: Some("Panic".into()),
            ..Event::default()
        };
        event.contexts.insert(
            "Rust Tracing Fields".into(),
            Context::Other([("panic".to_owned(), json!("index out of bounds"))].into()),
        );
        assert_eq!(
            title_by_cause(event).message.as_deref(),
            Some("Panic: index out of bounds")
        );
        let other = Event {
            message: Some("Something else".into()),
            ..Event::default()
        };
        assert_eq!(
            title_by_cause(other).message.as_deref(),
            Some("Something else")
        );
    }
}
