//! Linker-retention anchors for perry-ext-http server module's `#[unsafe(no_mangle)]` FFI
//! symbols. Split out of lib.rs (#4975) to stay under the 2000-line CI cap;
//! see the `FORCE_LINK_*` tables below for the mechanism.

// #1652: force the linker to retain perry-ext-http server module's `#[unsafe(no_mangle)]`
// FFI symbols. The server functions are referenced only by codegen-generated callsites
// in the *user* program — never by this crate's Rust. Under LTO / staticlib
// emission they can therefore be dead-stripped, and the final link then
// fails with `Undefined symbols: _js_node_http_create_server` for any
// program that does `import { createServer } from 'node:http'` (the failure
// originally tracked at #589, reopened as #1652). Anchoring their addresses
// in a `#[used]` table makes the retention explicit so it can't silently
// regress when nobody's npm import happens to reference a given symbol.
//
// Resolution is by symbol name (C ABI): the `()` signatures below are only
// ever used to take the function's address, never to call it, so they need
// not match the real definitions — the linker keys off the `#[unsafe(no_mangle)]`
// symbol name alone.
//
// # Per-surface tables (TLS decoupling)
//
// One table mixing http, https and http2 symbols anchored the TLS surfaces
// from the plain one: whichever program pulled any anchored symbol also
// resolved the table's references to `js_node_https_create_server` /
// `js_node_http2_*`, and through them `server::tls` — rustls + ring, ~1 MB —
// into every binary linking this archive, TLS server or not. The tables are
// now split per surface: the http table references only http symbols, so a
// plain `node:http` program anchors no TLS entry point, and the https /
// http2 tables are each anchored only alongside their own surface (a TLS
// program's codegen references keep those symbols alive directly). Keep the
// surfaces in separate tables — folding a https/http2 symbol back into the
// http table reintroduces the TLS world into every server binary.
//
// `cfg(not(test))`: the anchors must NOT fire in `cargo test -p perry-ext-http`.
// Forcing the server functions into the unit-test binary drags in their
// transitive `perry_ffi_spawn_blocking*` references, which only the host
// (perry-stdlib) provides at the final perry-compile link — the test binary
// has no host, so it fails with `undefined symbol: perry_ffi_spawn_blocking`.
// The staticlib (the real perry-compile artifact) is built without `test`,
// so retention there is unaffected. Nothing cargo-depends on this crate, so
// gating on `test` is sufficient.
#[cfg(not(test))]
#[allow(clashing_extern_declarations)]
mod force_link_symbols {
    unsafe extern "C" {
        // http server + IncomingMessage + ServerResponse entry points.
        pub fn js_node_http_create_server();
        pub fn js_node_http_create_server_with_options();
        pub fn js_node_http_server_listen();
        pub fn js_node_http_server_listening();
        pub fn js_node_http_server_close();
        pub fn js_node_http_server_on();
        pub fn js_node_http_server_address_json();
        pub fn js_node_http_server_process_pending();
        pub fn js_node_http_server_has_active();
        pub fn js_node_http_server_close_all_connections();
        pub fn js_node_http_server_close_idle_connections();
        pub fn js_node_http_server_headers_timeout();
        pub fn js_node_http_server_set_headers_timeout();
        pub fn js_node_http_server_keep_alive_timeout();
        pub fn js_node_http_server_set_keep_alive_timeout();
        pub fn js_node_http_server_keep_alive_timeout_buffer();
        pub fn js_node_http_server_set_keep_alive_timeout_buffer();
        pub fn js_node_http_server_request_timeout();
        pub fn js_node_http_server_set_request_timeout();
        pub fn js_node_http_server_idle_timeout();
        pub fn js_node_http_server_set_idle_timeout();
        pub fn js_node_http_server_max_headers_count();
        pub fn js_node_http_server_set_max_headers_count();
        pub fn js_node_http_server_max_requests_per_socket();
        pub fn js_node_http_server_set_max_requests_per_socket();
        pub fn js_node_http_server_set_timeout_method();
        pub fn js_node_http_server_ref();
        pub fn js_node_http_server_unref();
        pub fn js_node_http_res_end();
        pub fn js_node_http_res_write();
        pub fn js_node_http_res_write_head();
        pub fn js_node_http_res_set_header();
        pub fn js_node_http_res_set_header_self();
        pub fn js_node_http_res_get_header();
        pub fn js_node_http_res_get_header_names();
        pub fn js_node_http_res_get_headers();
        pub fn js_node_http_res_has_header();
        pub fn js_node_http_res_has_header_value();
        pub fn js_node_http_res_remove_header();
        pub fn js_node_http_res_append_header();
        pub fn js_node_http_res_set_headers();
        pub fn js_node_http_res_set_status();
        pub fn js_node_http_res_get_status();
        pub fn js_node_http_res_set_status_message();
        pub fn js_node_http_res_get_status_message();
        pub fn js_node_http_res_finished();
        pub fn js_node_http_res_send_date();
        pub fn js_node_http_res_set_send_date();
        pub fn js_node_http_res_strict_content_length();
        pub fn js_node_http_res_set_strict_content_length();
        pub fn js_node_http_res_req_handle();
        pub fn js_node_http_res_headers_sent();
        pub fn js_node_http_res_writable_ended();
        pub fn js_node_http_res_writable_finished();
        pub fn js_node_http_res_flush_headers();
        pub fn js_node_http_res_add_trailers();
        pub fn js_node_http_res_cork();
        pub fn js_node_http_res_uncork();
        pub fn js_node_http_res_set_timeout();
        pub fn js_node_http_res_write_early_hints();
        pub fn js_node_http_res_write_continue();
        pub fn js_node_http_res_write_processing();
        pub fn js_node_http_res_on();
        pub fn js_node_http_im_method();
        pub fn js_node_http_im_url();
        pub fn js_node_http_im_http_version();
        pub fn js_node_http_im_headers_json();
        pub fn js_node_http_im_raw_headers_json();
        pub fn js_node_http_im_headers_distinct_json();
        pub fn js_node_http_im_trailers_json();
        pub fn js_node_http_im_raw_trailers_json();
        pub fn js_node_http_im_trailers_distinct_json();
        pub fn js_node_http_im_remote_address();
        pub fn js_node_http_im_remote_port();
        pub fn js_node_http_im_on();
        pub fn js_node_http_im_read();
        pub fn js_node_http_im_pause();
        pub fn js_node_http_im_resume();
        pub fn js_node_http_im_pause_self();
        pub fn js_node_http_im_resume_self();
        pub fn js_node_http_im_aborted();
        pub fn js_node_http_im_complete();
        pub fn js_node_http_im_destroy();
        pub fn js_node_http_im_destroyed();
        pub fn js_node_http_im_set_timeout();
        // https server.
        pub fn js_node_https_create_server();
        pub fn js_node_https_server_listen();
        pub fn js_node_https_server_close();
        pub fn js_node_https_server_close_all_connections();
        pub fn js_node_https_server_close_idle_connections();
        pub fn js_node_https_server_on();
        pub fn js_node_https_server_address_json();
        pub fn js_node_https_server_headers_timeout();
        pub fn js_node_https_server_set_headers_timeout();
        pub fn js_node_https_server_keep_alive_timeout();
        pub fn js_node_https_server_set_keep_alive_timeout();
        pub fn js_node_https_server_keep_alive_timeout_buffer();
        pub fn js_node_https_server_set_keep_alive_timeout_buffer();
        pub fn js_node_https_server_request_timeout();
        pub fn js_node_https_server_set_request_timeout();
        pub fn js_node_https_server_idle_timeout();
        pub fn js_node_https_server_set_idle_timeout();
        pub fn js_node_https_server_max_headers_count();
        pub fn js_node_https_server_set_max_headers_count();
        pub fn js_node_https_server_max_requests_per_socket();
        pub fn js_node_https_server_set_max_requests_per_socket();
        pub fn js_node_https_server_set_timeout_method();
        pub fn js_node_https_server_ref();
        pub fn js_node_https_server_unref();
        // http2 secure server.
        pub fn js_node_http2_create_secure_server();
        pub fn js_node_http2_server_listen();
        pub fn js_node_http2_server_close();
        pub fn js_node_http2_server_on();
        pub fn js_node_http2_server_address_json();
        // http2 settings helpers (#3168).
        pub fn js_node_http2_get_default_settings();
        pub fn js_node_http2_get_packed_settings();
        pub fn js_node_http2_get_unpacked_settings();
    }
}

/// `#[used]` anchor table for the plain `node:http` surface (server +
/// IncomingMessage + ServerResponse). See the module above (#1652).
/// Deliberately contains no https / http2 symbol: a reference from this
/// table to `js_node_https_create_server` would anchor the TLS stack in
/// every program that links the archive for `node:http` alone.
#[cfg(not(test))]
#[used]
static FORCE_LINK_HTTP_SERVER: &[unsafe extern "C" fn()] = {
    use force_link_symbols::*;
    &[
        js_node_http_create_server,
        js_node_http_create_server_with_options,
        js_node_http_server_listen,
        js_node_http_server_listening,
        js_node_http_server_close,
        js_node_http_server_on,
        js_node_http_server_address_json,
        js_node_http_server_process_pending,
        js_node_http_server_has_active,
        js_node_http_server_close_all_connections,
        js_node_http_server_close_idle_connections,
        js_node_http_server_headers_timeout,
        js_node_http_server_set_headers_timeout,
        js_node_http_server_keep_alive_timeout,
        js_node_http_server_set_keep_alive_timeout,
        js_node_http_server_keep_alive_timeout_buffer,
        js_node_http_server_set_keep_alive_timeout_buffer,
        js_node_http_server_request_timeout,
        js_node_http_server_set_request_timeout,
        js_node_http_server_idle_timeout,
        js_node_http_server_set_idle_timeout,
        js_node_http_server_max_headers_count,
        js_node_http_server_set_max_headers_count,
        js_node_http_server_max_requests_per_socket,
        js_node_http_server_set_max_requests_per_socket,
        js_node_http_server_set_timeout_method,
        js_node_http_server_ref,
        js_node_http_server_unref,
        js_node_http_res_end,
        js_node_http_res_write,
        js_node_http_res_write_head,
        js_node_http_res_set_header,
        js_node_http_res_set_header_self,
        js_node_http_res_get_header,
        js_node_http_res_get_header_names,
        js_node_http_res_get_headers,
        js_node_http_res_has_header,
        js_node_http_res_has_header_value,
        js_node_http_res_remove_header,
        js_node_http_res_append_header,
        js_node_http_res_set_headers,
        js_node_http_res_set_status,
        js_node_http_res_get_status,
        js_node_http_res_set_status_message,
        js_node_http_res_get_status_message,
        js_node_http_res_finished,
        js_node_http_res_send_date,
        js_node_http_res_set_send_date,
        js_node_http_res_strict_content_length,
        js_node_http_res_set_strict_content_length,
        js_node_http_res_req_handle,
        js_node_http_res_headers_sent,
        js_node_http_res_writable_ended,
        js_node_http_res_writable_finished,
        js_node_http_res_flush_headers,
        js_node_http_res_add_trailers,
        js_node_http_res_cork,
        js_node_http_res_uncork,
        js_node_http_res_set_timeout,
        js_node_http_res_write_early_hints,
        js_node_http_res_write_continue,
        js_node_http_res_write_processing,
        js_node_http_res_on,
        js_node_http_im_method,
        js_node_http_im_url,
        js_node_http_im_http_version,
        js_node_http_im_headers_json,
        js_node_http_im_raw_headers_json,
        js_node_http_im_headers_distinct_json,
        js_node_http_im_trailers_json,
        js_node_http_im_raw_trailers_json,
        js_node_http_im_trailers_distinct_json,
        js_node_http_im_remote_address,
        js_node_http_im_remote_port,
        js_node_http_im_on,
        js_node_http_im_read,
        js_node_http_im_pause,
        js_node_http_im_resume,
        js_node_http_im_pause_self,
        js_node_http_im_resume_self,
        js_node_http_im_aborted,
        js_node_http_im_complete,
        js_node_http_im_destroy,
        js_node_http_im_destroyed,
        js_node_http_im_set_timeout,
    ]
};

/// `#[used]` anchor table for the `node:https` surface. Its references stay
/// out of `FORCE_LINK_HTTP_SERVER` so a plain `node:http` link never resolves
/// them — resolving `js_node_https_create_server` pulls `https_server` →
/// `server::tls` → rustls/ring into the binary (see the module header).
#[cfg(not(test))]
#[used]
static FORCE_LINK_HTTPS_SERVER: &[unsafe extern "C" fn()] = {
    use force_link_symbols::*;
    &[
        js_node_https_create_server,
        js_node_https_server_listen,
        js_node_https_server_close,
        js_node_https_server_close_all_connections,
        js_node_https_server_close_idle_connections,
        js_node_https_server_on,
        js_node_https_server_address_json,
        js_node_https_server_headers_timeout,
        js_node_https_server_set_headers_timeout,
        js_node_https_server_keep_alive_timeout,
        js_node_https_server_set_keep_alive_timeout,
        js_node_https_server_keep_alive_timeout_buffer,
        js_node_https_server_set_keep_alive_timeout_buffer,
        js_node_https_server_request_timeout,
        js_node_https_server_set_request_timeout,
        js_node_https_server_idle_timeout,
        js_node_https_server_set_idle_timeout,
        js_node_https_server_max_headers_count,
        js_node_https_server_set_max_headers_count,
        js_node_https_server_max_requests_per_socket,
        js_node_https_server_set_max_requests_per_socket,
        js_node_https_server_set_timeout_method,
        js_node_https_server_ref,
        js_node_https_server_unref,
    ]
};

/// `#[used]` anchor table for the `node:http2` surface. Same separation rule
/// as `FORCE_LINK_HTTPS_SERVER`: HTTP/2's secure create path builds a rustls
/// configuration, so its symbols must not ride along with the plain http
/// table.
#[cfg(not(test))]
#[used]
static FORCE_LINK_HTTP2_SERVER: &[unsafe extern "C" fn()] = {
    use force_link_symbols::*;
    &[
        js_node_http2_create_secure_server,
        js_node_http2_server_listen,
        js_node_http2_server_close,
        js_node_http2_server_on,
        js_node_http2_server_address_json,
        js_node_http2_get_default_settings,
        js_node_http2_get_packed_settings,
        js_node_http2_get_unpacked_settings,
    ]
};
