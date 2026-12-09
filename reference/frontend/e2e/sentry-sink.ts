/*
 * A stand-in for Sentry's ingest for the end-to-end suite, started by playwright.config.ts: it keeps
 * the events the app's Sentry SDK sends (`POST /api/<project>/envelope/`) in memory and lists them at
 * `GET /events`, so the tests check what really leaves the browser. For tests only.
 */
import { createServer, type IncomingMessage, type ServerResponse } from 'node:http';

const port = Number(process.env['E2E_SENTRY_PORT'] ?? 3102);
const events: unknown[] = [];

/** An envelope is newline-delimited JSON: a header, then pairs of item header and item payload. */
function eventsOf(envelope: string): unknown[] {
  const [, ...lines] = envelope.split('\n').filter((line) => line.trim() !== '');
  const found: unknown[] = [];
  for (let i = 0; i + 1 < lines.length; i += 2) {
    const header: unknown = JSON.parse(lines[i] ?? '{}');
    if (
      typeof header === 'object' &&
      header !== null &&
      'type' in header &&
      header.type === 'event'
    ) {
      found.push(JSON.parse(lines[i + 1] ?? '{}'));
    }
  }
  return found;
}

function send(response: ServerResponse, status: number, body?: unknown): void {
  // The app runs on another port: the SDK's requests are cross-origin.
  response.writeHead(status, {
    'Access-Control-Allow-Origin': '*',
    'Access-Control-Allow-Headers': '*',
    'Content-Type': 'application/json',
  });
  response.end(body === undefined ? undefined : JSON.stringify(body));
}

async function read(request: IncomingMessage): Promise<string> {
  const chunks: Buffer[] = [];
  for await (const chunk of request) chunks.push(Buffer.from(chunk));
  return Buffer.concat(chunks).toString('utf8');
}

createServer((request, response) => {
  const path = new URL(request.url ?? '/', 'http://localhost').pathname;
  if (request.method === 'OPTIONS') return send(response, 204);
  if (request.method === 'GET' && path === '/events') return send(response, 200, events);
  if (request.method === 'POST' && /^\/api\/\d+\/envelope\/?$/.test(path)) {
    read(request).then(
      (body) => {
        events.push(...eventsOf(body));
        send(response, 200, {});
      },
      () => send(response, 400),
    );
    return;
  }
  send(response, 404);
}).listen(port, 'localhost', () => {
  console.log(`Sentry sink (e2e): http://localhost:${port}`);
});
