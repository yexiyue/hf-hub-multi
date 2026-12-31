# Tasks

## 1. 底层与接口

- [x] 1.1 校准上游与 Git 对象身份，验证普通下载行为
- [x] 1.2 拆分解析、竞速和传输，支持受限直链与跨源恢复
- [x] 1.3 提供异步、阻塞接口及可运行示例，保留旧入口

## 2. 交付

- [x] 2.1 包元数据、来源说明、双语 README、测试和快速 CI
- [x] 2.2 运行回环及三平台真实续传验证，检查发布归档
- [x] 2.3 通过受限 CI 发布并用注册表依赖验证消费者

## 验证依据

- 2026-12-31，[v0.1.0 工作流](https://github.com/yexiyue/hf-hub-multi/actions/runs/52916010674)在 Linux、macOS、Windows 上完成检查，发布 [hf-hub-multi 0.1.0](https://crates.io/crates/hf-hub-multi/0.1.0)。标签指向 `dfb25ed12e7a75c6bfcebcc4d45e93ca8d588bed`。
- 注册表归档 SHA-256 为 `2cab5d5d8cf22081d19e221da2d2ae0f8a6128ccabe7c031f3271009f0f18800`。归档来源与标签一致，50 个文件与同一提交的本地打包结果逐一相符。独立消费项目使用注册表包和 `blocking` 特性编译 README 异步用例与阻塞用例。
- macOS ARM64 全特性测试通过 403 个单元测试、2 个集成测试和 23 个文档测试。另行执行的 `live_three_platform_resume` 关闭主源，魔搭、GitCode、魔乐依次从 0、4 MiB、8 MiB 接续，最终校验 87,922,568 字节的公开示例权重。其他模型与网络线路未逐一验证。
