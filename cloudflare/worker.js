// The shared folder's server: one Durable Object per folder, on Cloudflare's free plan, with no R2.
//
// What it holds is a list of opaque ids, each with the sealed bytes of one file version. It never sees a name, a path, a type, a
// size it can trust, or a readable byte: the client seals every blob before it sends it, and the id is a keyed hash of the path.
// The only thing this code decides is who may write: a folder is opened with its id, and the id itself is the capability, which is
// why the worker never lists folders.

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const parts = url.pathname.split('/').filter(Boolean);
    // /f/<folder id>/<verb>
    if (parts[0] !== 'f' || parts.length < 3) return new Response('not found', { status: 404 });
    const folder = parts[1];
    if (!/^[0-9a-f]{32}$/.test(folder)) return new Response('bad folder', { status: 400 });
    const stub = env.FOLDERS.get(env.FOLDERS.idFromName(folder));
    return stub.fetch(request);
  },
};

export class Folder {
  constructor(state) {
    this.state = state;
    this.files = null;
  }

  async load() {
    if (this.files === null) this.files = (await this.state.storage.get('files')) || {};
    return this.files;
  }

  async fetch(request) {
    const url = new URL(request.url);
    const parts = url.pathname.split('/').filter(Boolean);
    const verb = parts[2];
    const id = parts[3];
    const files = await this.load();

    if (verb === 'index' && request.method === 'GET') {
      const entries = Object.entries(files).map(([id, f]) => ({
        id,
        version: f.version,
        size: f.size,
        written: f.written,
        device: f.device,
        // the file's path inside the folder, sealed by the client: this code keeps it and cannot read it
        path: f.path || '',
      }));
      return Response.json({ entries });
    }

    if (!/^[0-9a-f]{32}$/.test(id || '')) return new Response('bad id', { status: 400 });

    if (verb === 'blob' && request.method === 'GET') {
      const f = files[id];
      if (!f) return new Response('no such file', { status: 404 });
      const body = await this.state.storage.get('blob:' + id);
      return new Response(body, { headers: { 'content-type': 'application/octet-stream' } });
    }

    if (verb === 'blob' && request.method === 'PUT') {
      const body = new Uint8Array(await request.arrayBuffer());
      const prev = files[id];
      const version = prev ? prev.version + 1 : 1;
      const device = request.headers.get('x-device') || '';
      const written = Number(request.headers.get('x-written') || Date.now());
      // the sealed path, hex: kept as it came, so the other devices know where the file belongs
      const path = request.headers.get('x-path') || (prev && prev.path) || '';
      await this.state.storage.put('blob:' + id, body);
      files[id] = { version, size: body.length, written, device, path };
      await this.state.storage.put('files', files);
      return Response.json({ id, version, size: body.length, written, device, path });
    }

    if (verb === 'blob' && request.method === 'DELETE') {
      delete files[id];
      await this.state.storage.delete('blob:' + id);
      await this.state.storage.put('files', files);
      return new Response(null, { status: 204 });
    }

    return new Response('not found', { status: 404 });
  }
}
