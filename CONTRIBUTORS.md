# Contributors

This fork records both code assistance and physical-device verification.

- **Shimakaze** — project direction, release decisions, physical-device
  testing, reproduction, hardware inspection, and feedback.
- **Antigravity (Gemini Neon)** — upstream `v0.6.1` adaptation for `sheng`
  (HyperOS 4 / Android 17): backward-compatible touch coordinate transforms
  (`swap_xy` / `flip_x` / `flip_y`) and stylus node filtering
  (`ignored_devices`), `devices/sheng.toml` and OS4 `described` snapshot,
  `qca_cld3_kiwi_v2` cold-boot `ENODEV` WLAN race fix, Windows host build
  compatibility, testing, and documentation.
- **Skyward upstream contributors** — the original project (including v0.6.1
  widescreen / tablet UI) and all inherited work; see
  <https://github.com/kirklin/skyward/graphs/contributors>.

AI-assisted changes are reviewed and validated as far as stated in
`FEATURES_SHENG.md` and `FEATURES_SHENG.zh-CN.md`. A feature is not described
as verified unless Shimakaze actually tested it on the physical device.

---

# 贡献者

本 Fork 同时记录代码协作和真机验证责任。

- **Shimakaze**：项目方向、发布决策、真机信息采集、人工真机测试、问题复现与反馈。
- **Antigravity（Gemini Neon）**：基于上游 `v0.6.1` 的 `sheng`（HyperOS 4 /
  Android 17）适配工作，包括可配置且向后兼容的触控坐标变换（`swap_xy` /
  `flip_x` / `flip_y`）与手写笔节点过滤（`ignored_devices`）、`devices/sheng.toml`
  及 OS4 `described` 快照、`qca_cld3_kiwi_v2` 冷启动 WLAN `ENODEV` 竞态修复、
  Windows 主机构建兼容、测试与文档编写。
- **Skyward 上游贡献者**：原项目（含 v0.6.1 宽屏 / 平板 UI）及其全部继承工作，见
  <https://github.com/kirklin/skyward/graphs/contributors>。

AI 辅助修改只按 `FEATURES_SHENG.md` 和 `FEATURES_SHENG.zh-CN.md` 中写明的
范围视为已验收。没有经过 Shimakaze 真机实际测试的功能，不会标记为“已真机
验证”。
