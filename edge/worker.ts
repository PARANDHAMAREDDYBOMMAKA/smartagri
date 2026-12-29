type Env = { API_ORIGIN: string; EDGE_SECRET: string };

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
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
  },
};
