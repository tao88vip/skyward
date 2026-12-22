# Unofficial Research Fork

This repository is an unofficial fork of
[Skyward](https://github.com/kirklin/skyward), maintained for personal
research, learning, and device-testing.

- It is not affiliated with or endorsed by the upstream Skyward project,
  Xiaomi, or any other device manufacturer.
- It is experimental software. No stability, compatibility, security,
  maintenance, release cadence, or update guarantee is provided.
- Flashing recovery or other partitions can cause data loss or leave a device
  unable to boot. Back up the device and retain the stock firmware before use.
- Features and accepted upstream changes may diverge without notice.

Before flashing, restoring, formatting, wiping or otherwise modifying any
partition, you must make and verify a backup of every partition that may be
written. The author and contributors accept no liability for data loss,
device damage or other loss. See [DISCLAIMER.md](DISCLAIMER.md).

## Development disclosure

The `sheng-support` branch (`v0.6.1` adaptation for HyperOS 4 / Android 17)
was developed with AI assistance using Antigravity (Gemini Neon).
AI-assisted code and documentation contributions are listed in
[CONTRIBUTORS.md](CONTRIBUTORS.md). Shimakaze is responsible for testing on
the physical device and for the feedback used to validate this fork.
AI-generated work does not replace a device test; a feature is only described
as verified when that test was actually performed.

The original project and this fork are licensed under
[AGPL-3.0-or-later](LICENSE). Upstream copyright and license notices are kept.
Source for every published binary release is available from the corresponding
Git tag in this repository.

---

# 非官方兴趣研究分支

本仓库是 [Skyward](https://github.com/kirklin/skyward) 的非官方 Fork，仅用于
个人兴趣研究、学习与设备测试。

- 与上游 Skyward、小米及其他设备厂商无隶属或背书关系。
- 属于实验性软件，不保证稳定性、兼容性、安全性、维护周期、发布节奏或更新。
- 刷写 Recovery 或其他分区可能导致数据丢失、设备无法启动。使用前请备份，
  并保留原厂固件和原厂分区。
- 功能可能与上游产生差异，也不保证跟随上游更新。

执行刷入、恢复、格式化、清除或其他会修改分区的操作前，必须先备份并验证
所有可能被写入的分区。作者及贡献者不对数据丢失、设备损坏或其他损失承担
责任。详见 [DISCLAIMER.md](DISCLAIMER.md)。

## 开发声明

`sheng-support` 分支（基于上游 `v0.6.1` 的 HyperOS 4 / Android 17 适配）
开发过程使用了 Antigravity（Gemini Neon）进行 AI 辅助代码与文档编写。
AI 辅助的贡献列在 [CONTRIBUTORS.md](CONTRIBUTORS.md) 中。Shimakaze 负责人工
真机测试与反馈，并据此判断功能是否通过验收。AI 生成或修改的内容不等于真机
验证；只有实际完成的测试才会标记为“已真机验证”。

原项目和本 Fork 均采用
[AGPL-3.0-or-later](LICENSE)。上游版权与许可证声明继续保留。公开发布的
二进制对应源码可从本仓库相应 Git tag 获取。
