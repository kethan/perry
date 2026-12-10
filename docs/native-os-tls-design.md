# Native OS TLS backends (Step 2 design)

Status: **design + scaffolding only** — no backend is wired yet. Step 1 (already
landed) decoupled TLS from plain-`node:http` binaries by routing every TLS edge
through slots; this document describes Step 2, which replaces the rustls stack
*inside TLS programs* with the operating system's own TLS.

## Why

A program that does want TLS still pays for rustls + ring + der + webpki on
disk — ≈1.0–1.1 MB in the measured `bench_http_server` attribution (rustls
495 KB, ring 318 KB, der 101 KB, webpki 76 KB). OS-provided TLS links against
a library the system already ships, so it adds ~0 bytes to the binary.

Reference implementation: **nyquest** (bdbai/nyquest) — a platform-native HTTP
client with no TLS code of its own. Measured on its side: 1.21 MiB → 357 KiB
statically linked, 3.4 MB → 522 KB. Caveats it documents that apply to us:
Android has no stable native-TLS API (fallback needed), Linux runtime-depends
on the system TLS library, and wire-level control is limited.

## Where the backends plug in (the seams Step 1 built)

Step 1 replaced every cross-module TLS call with a slot. Step 2 implements the
slots with OS TLS instead of rustls — no dispatcher or call-site changes:

| Seam | Registered by | Today's value | Step 2 change |
|---|---|---|---|
| `payload_transport::TlsAcceptor` (server accept) | `perry_ext_net::server_tls_acceptor` | rustls `ServerTls` | OS-TLS acceptor when the platform supports **server** TLS |
| `native_transport::CLIENT_TLS_INSTALL` (client session) | `js_ext_https_nm_install` | rustls `install_client_config` | OS-TLS client session when available |
| `client_turnloop::tls::PLAN` (client config) | `js_ext_https_nm_install` | rustls `build_plan` | OS-TLS plan (or keep rustls plan, install OS side — see open questions) |

The scaffolding lives in `crates/perry-ext-net/src/system_tls.rs`. It is
deliberately not referenced from any live path.

## Platform matrix

| Platform | Client TLS | Server TLS | Mechanism |
|---|---|---|---|
| macOS / iOS / tvOS / watchOS | native | native (deprecated but functional API) | Security.framework (`SSLContext`, `SecTrust`) |
| Windows | native | native | SChannel (`AcquireCredentialsHandle`, `InitializeSecurityContext`) |
| Linux / *BSD (system OpenSSL present) | native | native | system OpenSSL (`SSL_*`), dynamically loaded |
| Android, HarmonyOS | fallback | fallback | no stable app-facing TLS API → keep rustls |
| musl / fully static builds | fallback | fallback | nothing to link dynamically → keep rustls |

Fallback rule: **rustls stays as the default backend**; a native backend is
selected only when the build targets a platform above *and* the program opts
in (see build knobs). Silent fallback, never a hard link failure.

## Compatibility surface to preserve

The Node option surface currently served by `tls_client::TlsOptions` /
`server::tls` must keep working:

- client: `rejectUnauthorized`, `ca`, `cert`/`key`/`pfx` (+`passphrase`),
  `servername`, `checkServerIdentity`, ALPN (`https` sends none today),
  session resumption cache (rustls currently owns the resumption store —
  an OS backend moves it into the OS, which is an improvement).
- server: certificate chain + key loading, ALPN (`h2` + `http/1.1`),
  session tickets (`setTicketKeys`, `NodeTicketKey`), SNI.
- error codes: perry maps TLS failures to Node-style codes
  (`ERR_TLS_CERT_ALTNAME_INVALID`, `CERT_HAS_EXPIRED`, …). Each backend needs
  an error-classification table (Security.framework `errSSL*`, SChannel
  `SEC_E_*`, OpenSSL `X509_V_ERR*`).

Anything an OS backend cannot express exactly (e.g. OpenSSL-only cipher
knobs) degrades to the rustls backend for that request, not to an error.

## Build knobs (proposed)

- Cargo feature `native-tls` on `perry-ext-net` (off by default): compiles the
  backend modules; the default build stays bit-for-bit what ships today.
- At compile time, `perry compile --native-tls` (or
  `PERRY_NATIVE_TLS=1`) selects the platform backend at runtime registration
  and adds the link flags (`-framework Security`, `secur32.lib`,
  `-lssl -lcrypto` / `pkg-config openssl`).
- Runtime override `PERRY_TLS_BACKEND=rustls|system` for A/B measurement.

The dynamic-load variant (dlopen `libssl.so` at first use, like nyquest's
libcurl backend) avoids hard link-line dependencies on Linux; it is the
preferred Linux shape.

## Size / perf expectations

- On-disk: −~1.0 MB for TLS programs (the rustls/ring/der/webpki attribution
  above); plain-`node:http` programs are already TLS-free after Step 1.
- Handshake CPU: delegated to the OS library — comparable or better than
  rustls on Apple/Windows; on Linux it tracks the distro OpenSSL.
- Binary behavior change: TLS session tickets / resumption become
  OS-managed; `setTicketKeys` remains meaningful only on the rustls backend
  (documented divergence, matches Node's per-platform variance).

## Phasing

1. **Client backend** (this design's first implementation target): the
   `PLAN` + `CLIENT_TLS_INSTALL` slots are per-request and easy to swap;
   value is the fetch/https-client half of the ~1 MB.
2. **Server backend**: implement `TlsAcceptor` for Security.framework /
   SChannel / OpenSSL; ALPN + ticket parity is the hard part.
3. **Removal of the rustls fallback** is *not* planned: Android, static
   musl and the wire-control cases keep it (nyquest's same trade-off).

## Open questions

- OpenSSL presence detection on Linux at compile time vs. dlopen at runtime
  (leaning dlopen — no build-host dependency).
- Whether `PLAN` (config/identity) can stay rustls-shaped while only the
  session moves to the OS — probably yes for SNI/CA handling, but
  `checkServerIdentity` must run in perry either way (Node parity).
- Session-ticket key export (`setTicketKeys`) on Security.framework
  (`kSSLSessionTickets`) — verify API availability per OS version.
- Testing matrix: who runs the TLS test suite against each backend in CI
  (proposal: one Linux OpenSSL job + one macOS job; Windows SChannel on the
  existing Windows runner).
