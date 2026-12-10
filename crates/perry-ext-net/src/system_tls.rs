//! Native OS TLS backends — **scaffolding only** (see
//! `docs/native-os-tls-design.md`).
//!
//! Nothing in this module is referenced from a live path yet. Step 1 gave
//! perry three registration slots for TLS ([`crate::TlsAcceptor`] on
//! the server side; the client install/plan slots in perry-ext-http); this
//! module is where a native backend (Security.framework, Schannel, system
//! OpenSSL) will be constructed and registered instead of the rustls
//! implementation, once the backends exist.
//!
//! The rustls fallback stays the default on every platform: Android and
//! fully static builds have nothing native to link, and a backend is only
//! ever selected when it is both compiled in and explicitly chosen.

/// Which TLS implementation serves a program's slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// The shipped default: rustls + ring, statically linked.
    Rustls,
    /// macOS / iOS Security.framework.
    SecurityFramework,
    /// Windows SChannel.
    Schannel,
    /// The system's OpenSSL (`libssl`), dynamically loaded.
    SystemOpenSsl,
}

/// The backend this build would select today: always [`Backend::Rustls`]
/// until a native backend is implemented and opted into (design doc,
/// "Build knobs").
pub fn preferred_backend() -> Backend {
    Backend::Rustls
}

/// Whether the backend can serve *server* TLS (the
/// `payload_transport::TlsAcceptor` slot). rustls always can; among native
/// backends a client-only platform (Android/HarmonyOS) would return `false`
/// so the caller keeps the rustls acceptor.
pub fn supports_server_tls(backend: Backend) -> bool {
    matches!(
        backend,
        Backend::Rustls | Backend::SecurityFramework | Backend::Schannel | Backend::SystemOpenSsl
    )
}

/// The OS library a dynamically-loaded backend opens at first use
/// (`None` for statically-linked backends and for rustls). Part of the
/// scaffolding: no loader exists yet.
pub fn system_library_name(backend: Backend) -> Option<&'static str> {
    match backend {
        Backend::Rustls => None,
        Backend::SecurityFramework => None, // linked via `-framework Security`
        Backend::Schannel => None,          // secur32.lib, system import library
        Backend::SystemOpenSsl => Some("libssl.so.3"),
    }
}
