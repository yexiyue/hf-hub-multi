<div align="center">

# hf-hub-multi

**One verified file, even when the source changes.**

[![Crates.io](https://img.shields.io/crates/v/hf-hub-multi?color=147d68)](https://crates.io/crates/hf-hub-multi)
[![API](https://docs.rs/hf-hub-multi/badge.svg)](https://docs.rs/hf-hub-multi)
[![CI](https://github.com/yexiyue/hf-hub-multi/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yexiyue/hf-hub-multi/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](https://github.com/yexiyue/hf-hub-multi/blob/main/LICENSE)

[简体中文](https://github.com/yexiyue/hf-hub-multi/blob/main/README.zh-CN.md) ·
[Async example](https://github.com/yexiyue/hf-hub-multi/blob/main/hf-hub/examples/verified.rs) ·
[Blocking example](https://github.com/yexiyue/hf-hub-multi/blob/main/hf-hub/examples/blocking.rs) ·
[Source history](https://github.com/yexiyue/hf-hub-multi/blob/main/hf-hub/SOURCE.md)

</div>

A Rust Hub client for applications that ship a trusted model manifest. Keep your existing
`hf_hub` imports and choose extra sources per weight. A failed transfer can continue from
saved ranges on another provider, with one final SHA-256 check before the snapshot becomes visible.

| API | Where requests go |
| --- | --- |
| `download_file().filename(…).send()` | Your configured Hub and its normal storage backends |
| `download_verified` with an empty source list | The Hub, with a pinned revision, length and content digest |
| `download_verified` with candidates | ModelScope, GitCode, Modelers or direct HTTP(S), then the Hub |

## Install

```toml
[dependencies]
hf-hub = { package = "hf-hub-multi", version = "0.1" }
tokio = { version = "1", features = ["macros", "rt"] }
```

The alias keeps the import path. This independent distribution follows the upstream **1.x**
client API. Code using the older `api::tokio::Api` interface needs migration.
Rustls is enabled by default. Add `blocking` for synchronous handles.

## Try one file

Run from this repository. The first run downloads about 88 MB of public weights.
Both examples use the same cache. Set `HF_HUB_CACHE` to an absolute directory to share it.

```sh
cargo run --example verified
cargo run --features blocking --example blocking
```

The [example manifest](https://github.com/yexiyue/hf-hub-multi/blob/main/hf-hub/examples/support/mod.rs)
lists all three platforms. Here is the same file with just one alternate source.

```rust
use hf_hub::{HFClient, HFResult};
use hf_hub::repository::pinned::{FileSource, PinnedFile, Platform, PlatformFile};

#[tokio::main(flavor = "current_thread")]
async fn main() -> HFResult<()> {
    let client = HFClient::builder()
        .cache_dir(std::env::current_dir()?.join(".cache/huggingface/hub"))
        .maybe_token(None)
        .build()?;
    let repo = client.model("OpenMOSS-Team", "MOSS-Audio-Tokenizer-Nano");
    let file = PinnedFile {
        revision: "6aa02b01e445cc585582cf0ba480bc3ea6c8dd68",
        filename: "model-00001-of-00001.safetensors",
        size: 87_922_568,
        sha256: "34d9880d805eecb21bde975202b1c256dbd0eb98c8680b9d3aeffd2bc6ac2f67",
        git_blob: None,
    };
    let sources = [FileSource::Platform(PlatformFile {
        platform: Platform::ModelScope,
        repo: "openmoss/MOSS-Audio-Tokenizer-Nano",
        revision: "69915402104d7b86c89867be84e677bc173d5714",
        filename: file.filename,
        sample_sha256: "bb613e30a99d43c4e750d8ecf11e6a37da0612bb114522fcf9f135fa1d9e07c3",
    })];
    let path = repo.download_verified(file, Default::default(), &sources, |_| {}).await?;
    println!("{}", path.display());
    Ok(())
}
```

## How a source earns a download

1. **Check the cache.** Lock the original Hub blob and verify any existing bytes locally.
2. **Race a sample.** Up to eight caller-approved candidates compete for a 64 KiB range at offset 8 MiB. The first valid `206` with the expected size, range and sample digest wins. Smaller files go straight to the primary.
3. **Resume under the same lock.** Four shared range slots write 4 MiB chunks. On interruption the next eligible provider reuses durable prefixes. The primary can use Xet and fall back to HTTP. Drop the async future to cancel.
4. **Verify and publish.** Check the complete file size and raw SHA-256. Git blobs additionally require the Git object ID including its header. Integrity and disk failures stop the transfer.

To generate manifest values from **a trusted local copy**, run the following commands.

```sh
shasum -a 256 weights.safetensors
dd if=weights.safetensors bs=65536 skip=128 count=1 2>/dev/null | shasum -a 256
```

### Trust and progress

- Supply immutable revisions and verified mappings yourself. No catalog service or private CDN is required. Coverage and availability vary by file.
- Alternative sources require explicit anonymous mode (`.maybe_token(None)`) and a non-Git weight. For private or gated content keep the source list empty. Candidate requests reveal the requested object to the provider.
- Use `FileSource::Http { url, sample_sha256 }` for a final, trusted URL. Prefer HTTPS. Direct links never follow redirects. Keep signed URLs out of logs. `allow_plain_http` separately permits an anonymous primary that lacks Hub metadata.
- The observer should return quickly. `source_index` identifies a candidate. `network` counts payload **per attempt**, excluding probe traffic and protocol overhead. Xet reports transfer payload when available. `covered`, `durable` and `verified` track file bytes independently.
- Verified transfers require a native target and a writable cache. Pass the cache directory explicitly for consistent paths across apps.

Retry and checkpoint logs omit request URLs, paths and raw errors. Treat errors returned to your app as sensitive.

## Development

```sh
cargo test --locked --features blocking
cargo test --locked --features blocking --lib live_three_platform_resume -- --ignored --nocapture
```

Only the second command contacts public model providers. Release tags run tests on Linux,
macOS and Windows. GitHub Actions publishes from a matching tag on the main branch.

Licensed under Apache-2.0. Based on [huggingface/hf-hub](https://github.com/huggingface/hf-hub/tree/90ecc8b43be43eab2dee73ca5d717c948b1db2d7)
with independent changes. This project is unaffiliated with Hugging Face.
