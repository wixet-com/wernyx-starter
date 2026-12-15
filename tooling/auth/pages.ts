/**
 * The sign-in and consent pages an MCP client opens in the browser, one document for `/login` and
 * `/consent`, shared by server.mjs and the reference application's e2e/auth-server.ts. Better Auth opens them with the signed authorization request
 * in the query, which goes back as `oauth_query`. Values of the query are only written as text.
 */
export const AUTHORIZATION_PAGE = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Authorize an agent · Wernyx</title>
<style>
  :root { color-scheme: light dark; font-family: system-ui, sans-serif; }
  body { margin: 0; min-height: 100vh; display: grid; place-items: center;
    background: light-dark(#f4f5f6, #111820); color: light-dark(#212d36, #fff); }
  main { box-sizing: border-box; width: min(26rem, 100% - 2rem); padding: 2rem; border-radius: 6px;
    border: 1px solid light-dark(#d5dade, #35434e); border-top: 3px solid #fe6503;
    background: light-dark(#fff, #1a222a); }
  h1 { margin: 0 0 .5rem; font-size: 1.25rem; }
  p { margin: 0 0 1rem; line-height: 1.5; overflow-wrap: anywhere; }
  label { display: block; margin-bottom: 1rem; font-size: .875rem; font-weight: 600; }
  input { box-sizing: border-box; display: block; width: 100%; margin-top: .25rem; padding: .6rem;
    font: inherit; font-weight: 400; border-radius: 4px; border: 1px solid #7b8791; }
  button { padding: .6rem 1rem; font: inherit; font-weight: 600; border-radius: 4px; cursor: pointer;
    border: 1px solid #be3e00; background: #be3e00; color: #fff; }
  #deny { background: transparent; color: inherit; border-color: #7b8791; }
  #error { margin: 1rem 0 0; color: light-dark(#b42318, #ffa198); }
  [hidden] { display: none; }
</style>
</head>
<body>
<main>
  <h1 id="title"></h1>
  <p id="details"></p>
  <form id="form">
    <div id="credentials">
      <label>Email <input id="email" type="email" autocomplete="username"></label>
      <label>Password <input id="password" type="password" autocomplete="current-password"></label>
    </div>
    <button id="submit"></button>
    <button id="deny" type="button">Deny</button>
  </form>
  <p id="error" role="alert" hidden></p>
</main>
<script>
  const consent = location.pathname === '/consent';
  const query = location.search.slice(1);
  const params = new URLSearchParams(query);
  const el = (id) => document.getElementById(id);
  const scopes = (params.get('scope') || '').split(' ');
  const describe = (client) => client + ' wants to ' +
    (scopes.includes('mcp:write') ? 'read and change' : 'read') + ' your data in ' +
    params.get('resource') + '.';

  el('title').textContent = consent ? 'Authorize this agent?' : 'Sign in to authorize an agent';
  el('details').textContent = consent
    ? describe(params.get('client_id')) : 'Use your account in this application.';
  el('credentials').hidden = consent;
  el('email').required = el('password').required = !consent;
  el('deny').hidden = !consent;
  el('submit').textContent = consent ? 'Allow' : 'Sign in';

  // The name the client registered with; the id stays if it has none.
  if (consent) {
    fetch('/api/auth/oauth2/public-client?client_id=' + encodeURIComponent(params.get('client_id')))
      .then((response) => (response.ok ? response.json() : null))
      .then((client) => {
        if (client && client.client_name) el('details').textContent = describe(client.client_name);
      })
      .catch(() => {});
  }

  async function send(accept) {
    el('error').hidden = true;
    const path = consent ? '/oauth2/consent' : '/sign-in/email';
    const body = consent
      ? { accept, oauth_query: query }
      : { email: el('email').value, password: el('password').value, oauth_query: query };
    try {
      const response = await fetch('/api/auth' + path, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
      });
      const data = await response.json();
      if (!response.ok || !data.url) throw new Error(data.message || 'Authorization failed.');
      location.assign(data.url);
    } catch (error) {
      el('error').textContent = error.message;
      el('error').hidden = false;
    }
  }
  el('form').onsubmit = (event) => { event.preventDefault(); send(true); };
  el('deny').onclick = () => send(false);
</script>
</body>
</html>
`;
