# hf-hub-multi

- Preserve the upstream Git history, Apache-2.0 attribution, and the hf_hub import name. Record the upstream commit in hf-hub/SOURCE.md.
- Keep standard Hub calls compatible. Platform access requires an explicit anonymous client and a caller-supplied manifest. Never put model catalogs, signed URLs or credentials in the library or logs.
- Keep resolution, selection, range transport and verified cache publication separate. All sources share the same cache lock and checkpoint format.
- Use named module files. Add a regression test for behavior changes and a compiling example for public APIs. Update both READMEs. Write OpenSpec content in Chinese.
- Run cargo +nightly fmt --all --check, cargo clippy --locked --all-targets --all-features -- -D warnings, cargo test --locked --all-features and cargo doc --locked --all-features --no-deps. Public network tests must be explicit.
- Release only through the tag workflow. Never print or persist tokens.
