# The shared folder's server

One Durable Object per folder, on Cloudflare's free plan, with no R2 and no bucket.

- **What it stores**: a map of `id -> { version, size, written, device }` and one blob per id. The id is 32 hex characters made by
  the client from the file's path and the folder key, so the server cannot tell a name, a folder, or a type.
- **What it can read**: nothing. Every blob is XChaCha20-Poly1305 sealed on the device before it is sent, with the file's id as
  associated data, so a blob cannot be moved to another file's name either.
- **How a device is let in**: it holds the folder key. The folder's id is derived from the same key, so knowing the id is not enough
  to read anything; it only says which room to talk to.

## Endpoints

| method | path | body | answer |
|---|---|---|---|
| GET | `/f/<folder>/index` | — | `{ entries: [{ id, version, size, written, device }] }` |
| GET | `/f/<folder>/blob/<id>` | — | the sealed bytes |
| PUT | `/f/<folder>/blob/<id>` | sealed bytes; `x-device`, `x-written` headers | `{ id, version, size, written, device }` |
| DELETE | `/f/<folder>/blob/<id>` | — | `204` |

## Deploy

```
cd cloudflare
npx wrangler deploy
```

The worker is the only piece that runs on Cloudflare; the client in `crates/rf-sync` talks to it through the `Transport` trait, so
the same engine runs against `Memory` in tests and against this in the app.
