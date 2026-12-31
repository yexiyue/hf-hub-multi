# Proposal

## Why

固定模型在不同平台使用不同 URL 和提交号。应用需要在断网、重启和换源后继续使用同一份已验证缓存。Git 补丁依赖也阻碍下游通过 crates.io 发布。

## What Changes

- 独立发布 hf-hub-multi，保留 hf_hub 库名、标准仓库 API 和 Apache-2.0 来源。
- 提供异步和阻塞的固定文件下载入口。宿主可按文件传入魔搭、GitCode、魔乐或静态 HTTP 地址。
- 分离来源解析、候选选择、传输、文件身份校验和快照发布。应用负责模型目录、授权和任务保存。
- 只通过标签触发的 GitHub Actions 使用受限凭据发布。

## Capabilities

### New Capabilities
- `verified-downloads` 固定文件的多源选择、恢复和缓存一致性。
- `crate-release` 公共包接口与发布流程。

### Modified Capabilities

无。

## Impact

首发 0.1.0。保留旧固定文件调用接口，普通调用不向第三方发送请求。下游可用 Cargo 包别名切换，不迁移已有缓存。
