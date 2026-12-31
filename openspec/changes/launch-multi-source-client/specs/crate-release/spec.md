# Spec Delta

## Purpose
以独立 Cargo 包交付经过验证的客户端。

## ADDED Requirements

### Requirement: 库接口
系统 SHALL 发布 hf-hub-multi 并保留 hf_hub 导入名、标准下载及异步与阻塞的固定下载示例。

#### Scenario: 使用 Cargo 别名
- **WHEN** 新消费者只从注册表安装并启用 blocking
- **THEN** 两种仓库调用均可编译且不依赖本机路径

### Requirement: 受限发布
系统 SHALL 仅在已验证的主分支提交、标签匹配版本和测试通过后由 Actions 发布。

#### Scenario: 普通构建
- **WHEN** PR 或普通分支触发检查
- **THEN** 检查作业没有发布权限和注册表凭据
