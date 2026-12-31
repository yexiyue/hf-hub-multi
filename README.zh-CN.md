<div align="center">

# hf-hub-multi

**下载源可以换，已验证的文件和断点可以共用。**

[![Crates.io](https://img.shields.io/crates/v/hf-hub-multi?color=147d68)](https://crates.io/crates/hf-hub-multi)
[![API](https://docs.rs/hf-hub-multi/badge.svg)](https://docs.rs/hf-hub-multi)
[![CI](https://github.com/yexiyue/hf-hub-multi/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yexiyue/hf-hub-multi/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

[English](README.md) · [异步示例](hf-hub/examples/verified.rs) · [阻塞示例](hf-hub/examples/blocking.rs) · [三平台文件清单](hf-hub/examples/support/mod.rs)

</div>

面向 Rust 应用的 Hugging Face Hub 客户端。应用把可信权重清单随版本分发，就能让魔搭、GitCode、魔乐和指定的 HTTP(S) 直链参与下载。文件始终按原始 Hub 仓库和提交写入缓存，无需自建服务器或 CDN。

## 接入

```toml
[dependencies]
hf-hub = { package = "hf-hub-multi", version = "0.1" }
tokio = { version = "1", features = ["macros", "rt"] }
```

沿用 `use hf_hub::HFClient`。接口基于上游 1.x，使用旧版 `api::tokio::Api` 的项目需要迁移。默认启用 Rustls，阻塞调用另启用 `blocking`。

| 场景 | 调用方式 | 网络行为 |
| --- | --- | --- |
| 通用 Hub 请求 | `download_file().filename(…).send()` | 使用配置的 Hub 和关联存储 |
| 固定文件、私有模型 | `download_verified` 传空候选列表 | 校验本地缓存，缺失时请求主源 |
| 公开大权重 | 显式匿名并传入候选列表 | 自动选源，候选不可用时回退主源 |

在本仓库运行以下命令。第一次约下载 88 MB，第二次从相同缓存校验复用。可设置 `HF_HUB_CACHE` 指向已有的绝对目录。

```sh
cargo run --example verified
cargo run --features blocking --example blocking
```

[完整的单源接入示例](README.md#try-one-file) 展示了如何填写文件身份。接入更多平台时，按[清单示例](hf-hub/examples/support/mod.rs)逐个提供平台仓库、提交和文件名。直链用 `FileSource::Http { url, sample_sha256 }`，需提供最终文件地址，优先 HTTPS，不跟随跳转。

## 断网后如何恢复

```mermaid
flowchart TD
    A[原始仓库、提交、文件名和摘要] --> B{锁内校验缓存}
    B -->|命中| G[发布原始 Hub 快照]
    B -->|未命中| C{有合格的大文件候选}
    C -->|是| D[并发校验样本，首个通过者下载]
    D -->|断流| C
    C -->|否| E[主源 Xet 或 HTTP]
    D -->|完成| F{长度和完整 SHA-256 校验}
    E --> F
    F -->|通过| G
    F -->|失败| H[停止，不发布]
```

- 每次最多传入 8 个候选，在 8 MiB 偏移处读取 64 KiB。响应须满足 206、范围、总大小和样本摘要。小于样本末端的文件直接走主源。
- 进程共享 4 个范围请求槽，以 4 MiB 为区间保存已落盘前缀。取消异步任务或更换来源后，使用同一缓存和文件身份即可续传。完整性错误或磁盘故障会停止下载。
- 额外来源只用于显式 `.maybe_token(None)` 的公开权重。Git 普通文件需提供 `git_blob`，单独校验带 Git 对象头的 SHA-1 或 SHA-256。匿名主源缺少 Hub 元数据时可显式启用 `allow_plain_http`。
- `source_index` 对应候选下标。每次尝试独立统计 `network` 载荷，不含探测和协议开销。Xet 使用底层报告值。覆盖、落盘、校验分别看 `covered`、`durable`、`verified`，观察回调应快速返回。

从**可信本地文件**生成完整摘要和样本摘要。平台能否下载取决于具体文件和当时的网络。传入候选即允许该平台获知所请求的对象，请勿记录签名地址。

```sh
shasum -a 256 weights.safetensors
dd if=weights.safetensors bs=65536 skip=128 count=1 2>/dev/null | shasum -a 256
```

重试与断点日志省略请求地址、路径和原始错误。宿主仍需对收到的错误脱敏。

## 验证与发布

```sh
cargo test --locked --features blocking
cargo test --locked --features blocking --lib live_three_platform_resume -- --ignored --nocapture
```

第二条命令关闭主源，在独立临时目录用三个客户端依次从魔搭、GitCode 和魔乐续传公开权重，最后核对完整文件。多源扩展面向原生平台。

版本标签通过 Linux、macOS、Windows 检查后，由 GitHub Actions 发布。项目基于 [huggingface/hf-hub](hf-hub/SOURCE.md) 独立维护，采用 Apache-2.0 许可，与 Hugging Face 无官方隶属关系。
