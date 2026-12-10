- **Plain `node:http` binaries no longer carry the TLS stack.** A program
  that only serves HTTP used to link rustls + ring + der + webpki — about
  1 MB — because the shared server dispatcher, the value-form export
  dispatcher, the accept path and the linker anchor table all called https /
  http2 entry points directly. Those edges now go through function-pointer
  slots published only by `node:https` / `node:http2` (their namespace
  install hooks and their `createServer` entry points), the acceptor
  parameter is type-erased to `dyn TlsAcceptor`, and the anchor table is
  split per surface, so a plain http program takes no address in any TLS
  surface and `--gc-sections` drops it. TLS programs are unchanged. An
  `https:` request without a `node:https` import now fails as a request
  error instead of silently pulling rustls in. Also adds the Step-2 design
  for native OS TLS backends (`docs/native-os-tls-design.md`): Security
  Framework, Schannel and system OpenSSL with a rustls fallback for
  Android and static builds, following nyquest's model.
