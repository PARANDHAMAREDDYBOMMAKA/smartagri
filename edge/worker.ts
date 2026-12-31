type Env = {
  API_ORIGIN: string;
  EDGE_SECRET: string;
  AI_MODEL: string;
  WEATHER_URL: string;
  AI: { run(model: string, input: unknown): Promise<unknown> };
};

const WAKE_LIMIT_MS = 75_000;
const RETRY_EVERY_MS = 3_000;

const USED_UP = 'daily free allocation';

const encoder = new TextEncoder();

async function sameSecret(given: string | null, secret: string) {
  if (!given || !secret) return false;
  const [a, b] = await Promise.all(
    [given, secret].map((text) => crypto.subtle.digest('SHA-256', encoder.encode(text))),
  );
  const left = new Uint8Array(a);
  const right = new Uint8Array(b);
  return left.reduce((difference, byte, i) => difference | (byte ^ right[i]), 0) === 0;
}

async function askModel(request: Request, env: Env) {
  if (!(await sameSecret(request.headers.get('x-edge-secret'), env.EDGE_SECRET))) {
    return Response.json({ error: 'Not allowed.' }, { status: 401 });
  }
  try {
    return Response.json(await env.AI.run(env.AI_MODEL, await request.json()));
  } catch (error) {
    console.error('model failed', error);
    const status = String(error).includes(USED_UP) ? 429 : 503;
    return Response.json({ error: 'The model did not answer.' }, { status });
  }
}

async function askWeather(request: Request, env: Env) {
  if (!(await sameSecret(request.headers.get('x-edge-secret'), env.EDGE_SECRET))) {
    return Response.json({ error: 'Not allowed.' }, { status: 401 });
  }
  const url = new URL(env.WEATHER_URL);
  url.search = new URL(request.url).search;
  const reply = await fetch(url, { signal: AbortSignal.timeout(12_000) }).catch(() => null);
  if (!reply?.ok) console.error('weather failed', reply?.status, await reply?.text());
  return reply?.ok
    ? new Response(reply.body, { headers: { 'content-type': 'application/json' } })
    : Response.json({ error: 'No forecast.' }, { status: reply?.status ?? 504 });
}

const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

function isAsleep(response: Response) {
  if (response.headers.has('x-render-origin-server')) return false;
  const isPage = response.headers.get('content-type')?.includes('text/html') ?? false;
  return response.status >= 500 || isPage;
}

async function callServer(send: () => Promise<Response>) {
  const deadline = Date.now() + WAKE_LIMIT_MS;
  while (Date.now() < deadline) {
    const response = await send().catch(() => null);
    if (response && !isAsleep(response)) return response;
    await response?.body?.cancel();
    await pause(RETRY_EVERY_MS);
  }
  return Response.json(
    { error: 'The server is waking up. Try again in a minute.' },
    { status: 503 },
  );
}

async function forward(request: Request, env: Env) {
  const { pathname, search } = new URL(request.url);
  const headers = new Headers(request.headers);
  headers.set('x-client-ip', request.headers.get('cf-connecting-ip') ?? 'unknown');
  headers.set('x-edge-secret', env.EDGE_SECRET);
  const hasBody = request.method !== 'GET' && request.method !== 'HEAD';
  const body = hasBody ? await request.arrayBuffer() : undefined;
  const url = new URL(pathname + search, env.API_ORIGIN);
  return callServer(() =>
    fetch(url, { method: request.method, headers, body, redirect: 'manual' }),
  );
}

export default {
  fetch(request: Request, env: Env): Promise<Response> {
    const { pathname } = new URL(request.url);
    if (pathname === '/ai' && request.method === 'POST') return askModel(request, env);
    if (pathname === '/weather' && request.method === 'GET') return askWeather(request, env);
    return forward(request, env);
  },

  async scheduled(_event: unknown, env: Env): Promise<void> {
    await callServer(() => fetch(new URL('/api/health', env.API_ORIGIN)));
  },
};
