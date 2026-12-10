//! Function-pointer tables the shared dispatchers read instead of calling
//! https / HTTP2 implementation code directly.
//!
//! Why this exists (TLS decoupling, plain-server binary shrink): every
//! program that links `perry-ext-http` also links the shared dispatchers
//! (`js_ext_http_server_dispatch_method` in `handle_dispatch` and the
//! value-form `js_ext_http_native_dispatch` in `native_dispatch`). A direct
//! call from either of them into `server::https_server` /
//! `server::http2_server` makes the linker resolve that whole module — and
//! through `https_server`'s `use crate::server::tls`, the rustls + ring TLS
//! stack (~1 MB) — into *every* binary, including plain `node:http`
//! servers that never touch TLS.
//!
//! Instead the https / HTTP2 method surfaces are published here as fn
//! pointers, registered at the point a TLS-capable handle or import can
//! come into existence (the family `createServer` entry points and the
//! `node:https` / `node:http2` namespace install hooks). The dispatcher
//! reads a slot; an empty slot is a logic error (the `is_https` / `is_h2`
//! probe or the family import guarantees it was filled), and the panic is
//! the loud form of that invariant.
//!
//! Taking a function's *address* here is the only thing registration does.
//! Whether the target is linked into a given binary is then decided as
//! usual: only a program that references `js_node_https_create_server`
//! (its own static codegen row) or `js_ext_https_nm_install` (its
//! `node:https` import) resolves this table's contents — and that program
//! wants TLS anyway. Keep this module free of `rustls` / `server::tls`
//! imports: it is the seam, and it must stay neutral.

use std::sync::OnceLock;

use perry_ffi::StringHeader;

use crate::server::types::ListenArgs;

/// The `node:https` server method surface. One struct per family so the
/// plain-http table can never name a TLS entry point.
pub(crate) struct HttpsSurface {
    /// `httpsServer.listen(port?, host?, backlog?, cb?)`.
    pub(crate) listen: unsafe fn(i64, ListenArgs) -> i64,
    /// `httpsServer.close([cb])`.
    pub(crate) close: unsafe extern "C" fn(i64, i64),
    /// `httpsServer.closeAllConnections()`.
    pub(crate) close_all: extern "C" fn(i64),
    /// `httpsServer.closeIdleConnections()`.
    pub(crate) close_idle: extern "C" fn(i64),
    /// `httpsServer.setTicketKeys(keys)`.
    pub(crate) set_ticket_keys: fn(i64, f64),
    /// `httpsServer.address()`.
    pub(crate) address_json: extern "C" fn(i64) -> *mut StringHeader,
    /// `httpsServer.on(event, cb)` / `addListener`.
    pub(crate) on: unsafe extern "C" fn(i64, *const StringHeader, i64) -> f64,
    /// `httpsServer.setTimeout(msecs[, cb])`.
    pub(crate) set_timeout_method: extern "C" fn(i64, f64, i64) -> i64,
    /// `httpsServer.ref()`.
    pub(crate) r#ref: extern "C" fn(i64) -> i64,
    /// `httpsServer.unref()`.
    pub(crate) unref: extern "C" fn(i64) -> i64,
    /// `https.createServer(...)` — also the value-form entry the
    /// `node:https` install hook publishes for `native_dispatch`.
    pub(crate) create: unsafe extern "C" fn(f64, i64) -> i64,
    /// Value-form `https.get(...)`.
    pub(crate) client_get: unsafe extern "C" fn(i64) -> i64,
    /// Value-form `https.request(...)`.
    pub(crate) client_request: unsafe extern "C" fn(i64) -> i64,
    /// Value-form `new https.Agent(...)`.
    pub(crate) agent_new: unsafe extern "C" fn(f64) -> i64,
}

/// The `node:http2` method surface (both `createServer` variants publish
/// it; h2 is a TLS-capable surface, but its slot keeps the shared
/// dispatcher from naming h2 entry points directly either).
pub(crate) struct Http2Surface {
    /// `http2SecureServer.listen(...)` / h2c listen.
    pub(crate) listen: unsafe fn(i64, ListenArgs) -> i64,
    /// `close([cb])` — the h2 surface folds close-all into it.
    pub(crate) close: unsafe extern "C" fn(i64, i64),
    /// `address()`.
    pub(crate) address_json: extern "C" fn(i64) -> *mut StringHeader,
    /// `on(event, cb)` / `addListener`.
    pub(crate) on: unsafe extern "C" fn(i64, *const StringHeader, i64) -> f64,
    /// Value-form `http2.createSecureServer(...)`.
    pub(crate) create_secure: unsafe extern "C" fn(f64, i64) -> i64,
    /// Value-form `http2.createServer(...)` (h2c).
    pub(crate) create_plain: unsafe extern "C" fn(f64, f64) -> i64,
}

/// Published by `https_server::register_dispatch` (from
/// `js_node_https_create_server` and `js_ext_https_nm_install`).
pub(crate) HTTPS: OnceLock<HttpsSurface> = OnceLock::new();

/// Published by `http2_server::register_dispatch` (from both `http2`
/// creates and `js_ext_http2_nm_install`).
pub(crate) HTTP2: OnceLock<Http2Surface> = OnceLock::new();

/// Install the https surface. Idempotent: the first publication wins, and
/// every later call publishes the same functions anyway.
pub(crate) fn register_https(surface: HttpsSurface) {
    let _ = HTTPS.set(surface);
}

/// Install the HTTP/2 surface. Idempotent (see [`register_https`]).
pub(crate) fn register_http2(surface: Http2Surface) {
    let _ = HTTP2.set(surface);
}

/// The published https surface. The `expect` message is the invariant:
/// only `js_node_https_create_server` can put an `HttpsServer` handle in
/// existence, and only a program importing `node:https` reaches value-form
/// https dispatch — both paths register before anything can read.
pub(crate) fn https() -> &'static HttpsSurface {
    HTTPS
        .get()
        .expect("https surface registered by node:https import or https.createServer")
}

/// The published HTTP/2 surface; see [`https`] for the invariant.
pub(crate) fn h2() -> &'static Http2Surface {
    HTTP2
        .get()
        .expect("http2 surface registered by node:http2 import or http2.createServer")
}
