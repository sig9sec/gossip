Nostr NIP-44 encryption code

Can be used as a library in your project.  Run `cargo doc` to document public interfaces.

To test and benchmark:
```
cargo test --release -- --nocapture
```

## Provenance

This is a copy of <https://github.com/mikedilger/nip44> at commit
`61b72ea1c5bea60b1522f2cb6ea0166b92b39caf`. It lives in the gossip workspace because
upstream is no longer maintained and gossip needed a fix there.

Local changes relative to that commit:

- `decrypt` returns `Error::CiphertextTooShort` when the payload is too short to hold a
  version byte, a nonce and a MAC. It used to panic, and ciphertexts come from untrusted
  events sent by anyone.
- The test suite is kept passing under the clippy lints the gossip workspace enforces.
