# Spec Delta

## Purpose
以固定身份下载并复用原始 Hub 快照。

## ADDED Requirements

### Requirement: 显式来源与隔离
系统 SHALL 对普通下载保持主源行为，仅对显式匿名的已固定文件接受宿主提供的候选。

#### Scenario: 带凭据或 Git 对象
- **WHEN** 客户端携带 token 或文件带 Git 对象标识并传入额外来源
- **THEN** 发送请求前拒绝该组合

### Requirement: 来源竞争与断点
系统 SHALL 校验候选的范围、总长度和样本摘要，淘汰无效响应并在已有断点上接替。静态地址 MUST NOT 跟随跳转。

#### Scenario: 候选不可用
- **WHEN** 无合格来源
- **THEN** 回退到配置的主源且不扩展原计划

#### Scenario: 中途断流
- **WHEN** 已同步部分区间后来源断流或调用取消
- **THEN** 后续来源或重启的客户端按已保存区间继续，进度按尝试计数

### Requirement: 缓存完整性
系统 SHALL 在共享发布前校验长度、内容 SHA-256 和声明的 Git 对象摘要，已验证缓存不再探测。

#### Scenario: Git 对象与内容摘要长度相同
- **WHEN** 仓库使用 64 位 Git 对象标识
- **THEN** 使用 Git blob 头计算对象标识并独立检查内容，任何不一致均禁止发布

### Requirement: 下载日志最小化
下载库自身的重试与断点日志 MUST NOT 包含请求地址、文件路径或原始错误。

#### Scenario: 已签名地址限流
- **WHEN** 响应为 429 且重试耗尽
- **THEN** 保留状态码和次数，调用方仍收到原有响应，日志不包含地址或签名
