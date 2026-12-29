type Env = {
  API_ORIGIN: string;
  EDGE_SECRET: string;
  AI_MODEL: string;
  AI: { run(model: string, input: unknown): Promise<unknown> };
};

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
    return Response.json({ error: 'The model did not answer.' }, { status: 503 });
  }
}

async function forward(request: Request, env: Env) {
  const { pathname, search } = new URL(request.url);
  const forwarded = new Request(new URL(pathname + search, env.API_ORIGIN), request);
  forwarded.headers.set('x-client-ip', request.headers.get('cf-connecting-ip') ?? 'unknown');
  forwarded.headers.set('x-edge-secret', env.EDGE_SECRET);
  try {
    return await fetch(forwarded);
  } catch {
    return Response.json(
      { error: 'The server is not answering. Try again in a minute.' },
      { status: 502 },
    );
  }
}

export default {
  fetch(request: Request, env: Env): Promise<Response> {
    const isModelCall = new URL(request.url).pathname === '/ai' && request.method === 'POST';
    return isModelCall ? askModel(request, env) : forward(request, env);
  },
};
