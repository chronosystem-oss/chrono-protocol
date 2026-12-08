# Browser Worker example

<!-- doc-languages:start -->
**English** | [日本語](README.ja.md) | [Français](README.fr.md) | [Español](README.es.md) | [العربية](README.ar.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

[Documentation](../../docs/README.md)
<!-- doc-languages:end -->

Requires Node 22+ and a locally prepared WASM package from
[scripts/build_web_package.py](../../scripts/build_web_package.py).
Use the `package/` subdirectory of the build output. The package directory must contain `src/`, `wasm/` and the bundled sodium dependencies
under `node_modules/`. No npm publication, CDN or server account is needed.

From the repository root:

```sh
node examples/web/serve.mjs /path/to/verified-web-package
# Open http://127.0.0.1:8787 in Chromium
```

Tap **Run encrypted conversation**; expect encrypted delivery/reply and
rejection of tampered/replayed/misrouted messages. Each run creates a short-lived
Worker; no session is persisted. Refresh/retry creates new identities. No plaintext
or private state is sent to the page. The loopback-only server resolves sodium ESM
imports for this demo; production uses its bundler and HTTPS, not this server.
Browser assets are fetched locally; “no relay” does not mean no asset HTTP requests.



Reproduction check (with the server running): install the locked development
packages with `npm ci --ignore-scripts` in `packages/web`, install its Playwright
Chromium, then run `node examples/web/check.mjs` from the repository root.
It presses the real page button twice and checks both fresh conversations.

Leaving the page cancels its worker/timer and restores the run button. Returning
from the browser page cache can start a fresh session; late replies from the old
worker are ignored. The reproduction check includes pagehide/pageshow lifecycle,
concurrent clicks, worker-construction failure and retry.
