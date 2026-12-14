//! Invalid configuration cases fail before connecting to PostgreSQL.
use std::process::Command;

fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_wernyx-app-template"));
    command
        .env_clear()
        .env(
            "DATABASE_URL",
            "postgres://test:secret-not-for-logs@127.0.0.1:1/test",
        )
        // Fixed key used only for this test process.
        .env(
            "CURSOR_HMAC_KEY",
            "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=",
        )
        .env("MCP_RESOURCE_URL", "https://api.example.test/mcp")
        // These tests cover authentication; metrics have their own.
        .env("OTEL_SDK_DISABLED", "true");
    command
}

fn rejected(mut command: Command) -> String {
    let output = command.output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!stderr.contains("secret-not-for-logs"));
    assert!(!stderr.to_lowercase().contains("connection refused"));
    stderr
}

fn startup(provider: Option<&str>) -> String {
    let mut command = command();
    if let Some(provider) = provider {
        command.env("AUTH_PROVIDER", provider);
    }
    rejected(command)
}

#[test]
fn missing_and_unknown_providers_fail_closed() {
    assert!(startup(None).contains("AUTH_PROVIDER"));
    assert!(startup(Some("anonymous-fallback")).contains("AUTH_PROVIDER"));
    // Removed in 0.2.0: the API always verifies the token (see CHANGELOG).
    assert!(
        startup(Some("aws-gateway"))
            .contains("AUTH_PROVIDER must be better-auth-jwt, cognito or jwt")
    );
}

/// Without `AWS_LAMBDA_RUNTIME_API` or `WERNYX_RUNTIME`, the runtime is HTTP in any build.
#[test]
fn invalid_port_fails_before_authentication_and_database_access() {
    for value in ["", "0", "65536", "-1", "not-a-port"] {
        let mut command = command();
        command.env("PORT", value);
        assert!(rejected(command).contains("PORT must be an integer between 1 and 65535"));
    }
}

#[test]
fn lambda_is_detected_by_its_runtime_api_and_ignores_the_listener_port() {
    let mut command = command();
    command
        .env("AWS_LAMBDA_RUNTIME_API", "127.0.0.1:9001")
        .env("PORT", "not-a-port");
    let message = rejected(command);
    assert!(!message.contains("PORT must be"));
    if cfg!(feature = "runtime-lambda") {
        assert!(message.contains("AUTH_PROVIDER"));
    } else {
        // Without the runtime compiled in, HTTP is not served instead.
        assert!(message.contains("--features runtime-lambda"));
        assert!(message.contains("WERNYX_RUNTIME=http"));
    }
}

#[test]
fn explicit_runtime_overrides_detection() {
    // Lambda Web Adapter: HTTP server inside Lambda.
    let mut http_in_lambda = command();
    http_in_lambda
        .env("AWS_LAMBDA_RUNTIME_API", "127.0.0.1:9001")
        .env("WERNYX_RUNTIME", "http")
        .env("PORT", "not-a-port");
    assert!(rejected(http_in_lambda).contains("PORT must be"));

    let mut forced_lambda = command();
    forced_lambda
        .env("WERNYX_RUNTIME", "lambda")
        .env("PORT", "not-a-port");
    let message = rejected(forced_lambda);
    if cfg!(feature = "runtime-lambda") {
        assert!(message.contains("AUTH_PROVIDER"));
    } else {
        assert!(message.contains("--features runtime-lambda"));
    }

    let mut unknown = command();
    unknown.env("WERNYX_RUNTIME", "container");
    let message = rejected(unknown);
    assert!(message.contains("WERNYX_RUNTIME must be http or lambda"));
    assert!(!message.contains("container"));
}

#[test]
fn selected_provider_must_be_compiled_and_configured() {
    // Each provider requires its feature and, when compiled, its first required variable.
    for (provider, feature, compiled, first_variable) in [
        (
            "better-auth-jwt",
            "auth-better-auth-jwt",
            cfg!(feature = "auth-better-auth-jwt"),
            "AUTH_ISSUER",
        ),
        (
            "jwt",
            "auth-jwt",
            cfg!(feature = "auth-jwt"),
            "AUTH_JWT_ALGORITHM",
        ),
        (
            "cognito",
            "auth-cognito",
            cfg!(feature = "auth-cognito"),
            "AUTH_COGNITO_TOKEN_USE",
        ),
    ] {
        let message = startup(Some(provider));
        if compiled {
            assert!(message.contains(first_variable), "{provider}: {message}");
        } else {
            assert!(
                message.contains(&format!("--features {feature}")),
                "{provider}: {message}"
            );
        }
    }
}

#[cfg(feature = "auth-jwt")]
#[test]
fn generic_jwt_requires_an_explicit_supported_algorithm() {
    for (algorithm, expected) in [
        ("HS256", "AUTH_JWT_ALGORITHM must be EdDSA, RS256 or ES256"),
        ("rs256", "AUTH_JWT_ALGORITHM must be EdDSA, RS256 or ES256"),
        // Valid: configuration continues up to the first missing variable.
        ("RS256", "AUTH_ISSUER"),
    ] {
        let mut command = command();
        command
            .env("AUTH_PROVIDER", "jwt")
            .env("AUTH_JWT_ALGORITHM", algorithm);
        let message = rejected(command);
        assert!(message.contains(expected), "{algorithm}: {message}");
        if algorithm != "RS256" {
            assert!(
                !message.contains(algorithm),
                "do not repeat the received value"
            );
        }
    }
}

#[cfg(feature = "auth-cognito")]
#[test]
fn cognito_configuration_is_checked_before_jwks_or_database_access() {
    for (name, value, expected) in [
        (
            "AUTH_COGNITO_TOKEN_USE",
            "refresh",
            "AUTH_COGNITO_TOKEN_USE must be access or id",
        ),
        (
            "AUTH_COGNITO_USER_POOL_ID",
            "evil.example/x_abc",
            "AUTH_COGNITO_USER_POOL_ID",
        ),
        (
            "AUTH_COGNITO_CLIENT_ID",
            "client/1",
            "AUTH_COGNITO_CLIENT_ID",
        ),
        ("AUTH_JWKS_CACHE_SECONDS", "0", "AUTH_JWKS_CACHE_SECONDS"),
    ] {
        let mut command = command();
        command
            .env("AUTH_PROVIDER", "cognito")
            .env("AUTH_COGNITO_TOKEN_USE", "access")
            .env("AUTH_COGNITO_USER_POOL_ID", "eu-west-1_AbCdEf123")
            .env("AUTH_COGNITO_CLIENT_ID", "client1")
            .env(name, value);
        let message = rejected(command);
        assert!(message.contains(expected), "{name}: {message}");
        assert!(!message.contains("error sending request"));
    }
}

#[cfg(feature = "auth-better-auth-jwt")]
#[test]
fn jwt_configuration_is_checked_before_jwks_or_database_access() {
    for (name, value) in [
        ("AUTH_JWKS_URL", "http://not-loopback.invalid/keys"),
        ("AUTH_JWKS_CACHE_SECONDS", "0"),
        ("AUTH_HTTP_TIMEOUT_SECONDS", "0"),
    ] {
        let mut command = command();
        command
            .env("AUTH_PROVIDER", "better-auth-jwt")
            .env("AUTH_ISSUER", "https://auth.example.test")
            .env("AUTH_AUDIENCE", "application")
            .env("AUTH_JWKS_URL", "http://127.0.0.1:1/keys")
            .env(name, value);
        let message = rejected(command);
        assert!(!message.contains("error sending request"));
    }
}

/// Valid configuration up to metrics startup, which happens before connecting.
#[cfg(all(feature = "otel", feature = "auth-better-auth-jwt"))]
fn otel_startup() -> Command {
    let mut command = command();
    command
        .env_remove("OTEL_SDK_DISABLED")
        .env("AUTH_PROVIDER", "better-auth-jwt")
        .env("AUTH_ISSUER", "https://auth.example.test")
        .env("AUTH_AUDIENCE", "application")
        .env("AUTH_JWKS_URL", "http://127.0.0.1:1/keys");
    command
}

#[cfg(all(feature = "otel", feature = "auth-better-auth-jwt"))]
#[test]
fn otel_requires_explicit_valid_configuration() {
    assert!(rejected(otel_startup()).contains("OTEL_SERVICE_NAME"));
    let mut command = otel_startup();
    command.env("OTEL_SDK_DISABLED", "maybe");
    assert!(rejected(command).contains("OTEL_SDK_DISABLED"));
    let mut command = otel_startup();
    command
        .env("OTEL_SERVICE_NAME", "api")
        .env("OTEL_METRICS_EXPORTER", "console");
    assert!(rejected(command).contains("OTEL_METRICS_EXPORTER"));
    let mut command = otel_startup();
    command
        .env("OTEL_SERVICE_NAME", "señal")
        .env("OTEL_METRICS_EXPORTER", "emf");
    assert!(rejected(command).contains("namespace"));
}

/// The MCP resource URL is the exact audience of its tokens: without it, or without its canonical
/// form, the application does not start.
#[cfg(feature = "auth-better-auth-jwt")]
#[test]
fn mcp_resource_url_is_required_canonical_and_distinct_from_the_api_audience() {
    let configured = |resource: Option<&str>, audience: &str| {
        let mut command = command();
        command
            .env_remove("MCP_RESOURCE_URL")
            .env("AUTH_PROVIDER", "better-auth-jwt")
            .env("AUTH_ISSUER", "https://auth.example.test")
            .env("AUTH_AUDIENCE", audience)
            .env("AUTH_JWKS_URL", "http://127.0.0.1:1/keys");
        if let Some(resource) = resource {
            command.env("MCP_RESOURCE_URL", resource);
        }
        rejected(command)
    };
    for resource in [
        None,
        Some("http://api.example.test/mcp"),
        Some("https://api.example.test/mcp/"),
        Some("https://api.example.test/other"),
        Some("https://API.example.test/mcp"),
        Some("https://api.example.test/mcp?x=1"),
    ] {
        let message = configured(resource, "application");
        assert!(
            message.contains("MCP_RESOURCE_URL"),
            "{resource:?}: {message}"
        );
        assert!(!message.contains("error sending request"));
    }
    let message = configured(
        Some("https://api.example.test/mcp"),
        "https://api.example.test/mcp",
    );
    assert!(message.contains("AUTH_AUDIENCE"), "{message}");
}
