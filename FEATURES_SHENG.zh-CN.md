# Xiaomi Pad 6S Pro 12.4（sheng）功能与测试状态

适用源码版本：`0.6.1`（上游基线 `99785c2`）
测试系统：`OS4.0.4.0.XNXCNXM`（Android 17 / HyperOS 4）
设备形态：A/B（`recovery_a` / `recovery_b`、`boot`、`init_boot`、`vendor_boot`、`super`、Virtual A/B），纯 WLAN 平板

本分支仅用于兴趣研究和设备测试，不保证稳定、持续维护或后续更新。详见
[FORK_NOTICE.md](FORK_NOTICE.md) 与 [DISCLAIMER.md](DISCLAIMER.md)。

执行任何会修改分区的操作前，必须先备份并验证所有可能被写入的分区。作者
及贡献者不对数据丢失、设备损坏或其他损失承担责任。

## 状态说明

- **已真机验证**：在当前运行 `OS4.0.4.0.XNXCNXM` 的 `sheng` 真机上实际执行成功。
- **已实现待真机验收**：代码、编译及主机/目标检查已通过，但缺少完整真机流程验收。
- **部分支持 / 硬件差异**：存在设备硬件、Fork 分发方式或功能边界。
- **不支持 / 不适用**：设备硬件不具备，或为保证主功能稳定而有意排除。

## 已真机验证

| 功能 | 验证结果 |
| --- | --- |
| Recovery 刷入与启动 | 已刷入 `recovery_b` 并完成 SHA-256 回读核对，正常启动进入 Skyward |
| 屏幕显示与平板 UI | 原生横屏 DRM 模式 `3048x2032`，保留上游 v0.6.1 宽屏/平板界面 |
| 自动背光与亮度持久化 | 从面板设备树自动识别亮度范围（`normal_max = 2047` / `max = 4095`），亮度设置跨 Recovery 重启保留 |
| 触控映射与笔节点过滤 | `nt36532_touch` + `touch_report_debug`，`swap_xy + flip_y` 坐标准确，已过滤 `NVTCapacitivePen*` 笔节点 |
| Android 17 FBE 解密 | 通过 OS4 `described` 推导链路（`qseecomd`、`ssgtzd`、`keymint-service-qti`、`gatekeeper@1.0-service-qti`、`boot@1.2-service`）成功解锁 `/data` |
| 冷启动 WLAN 与持久化 | 修复 `ENODEV` 竞态后，冷启动正常加载 `qca_cld3_kiwi_v2`，`wlan0` 拉起且 `wpa_supplicant` 正常运行，WLAN 状态与配置跨 Recovery 重启保留 |
| USB MTP 与 root ADB | Recovery 内 MTP 服务与 root ADB shell 正常可用 |
| CPU 调频策略 | `init.kernel.post_boot.sh` 正常执行并启用常规 WALT 调频器 |

## 已实现待真机验收

| 功能 | 状态 |
| --- | --- |
| HyperOS 在线更新检查与下载 | WLAN 冷启动与持久化已验证；系统在线更新检查与完整包下载/刷入尚未完成整套验收 |
| 安装 ROM / OTA ZIP / `payload.bin` / `adb sideload` | 上游 A/B 安装链路已编译打包，尚未在 `sheng` 上实际刷包测试 |
| 安装页刷写分区镜像 | 上游已实现，尚未在 `sheng` 上实测 |
| 备份与恢复 | 已配置 `/data`、启动/恢复分区及 `persist` EFS，尚未完成完整备份与还原验收 |
| 清除数据 / 缓存与文件系统修复 | 上游已实现，尚未在 `sheng` 上验收 |
| 文件管理、终端与 U 盘（USB OTG） | 上游已实现，端到端读写验收待完成 |
| 双系统 | 静态 `skyward-system-init` 已构建并打入镜像，双系统安装与切换流程尚未真机实测 |
| `fastbootd`、切换槽位与各类重启目标 | 上游已实现，bootloader / fastbootd / EDL 等逐项验收待完成 |
| 长时间亮熄屏稳定性 | 尚未在 `sheng` 上进行长时间休眠唤醒压测 |

## 部分支持 / 硬件差异

| 功能 | 说明 |
| --- | --- |
| EFS 备份 | 纯 WLAN 平板：`[backup].efs` 仅包含 `persist`（无蜂窝 `modemst`/`fsg`/`fsc` 或 IMEI） |
| 触控坐标变换 | 面板原生为 `3048x2032` 横屏，但 Novatek 驱动上报 `20320x30480` 竖屏坐标；通过 `devices/sheng.toml` 的 `swap_xy = true` 与 `flip_y = true` 校正 |
| Skyward 在线自更新 | 上游自更新指向原项目 Releases；`sheng` 镜像目前通过本 Fork Releases（`v0.6.1-sheng`）分发 |
| 系统更新后自动重刷 Skyward | 上游 A/B 逻辑已保留，尚未在 `sheng` 上真机验收 |

## 不支持 / 不适用

| 功能 | 原因 |
| --- | --- |
| 蜂窝基带 EFS / IMEI 备份 | `sheng` 为纯 WLAN 平板，无基带相关分区 |
| 线性马达振动反馈 | `sheng` 未配置 `[haptics]` 振动设备 |
| Recovery 界面内手写笔输入 | 为确保可靠绑定手指触控屏，有意忽略 `NVTCapacitivePen`、`NVTCapacitivePenM80p`、`NVTCapacitivePenP81c` 三个笔节点 |

## 发布边界

- 不提交完整分区镜像、`persist`、`keymaster`、`keystore`、设备序列号或 MAC 地址。
- 不提交 WLAN 密码、私钥、签名密钥和包含个人数据的日志。
- 不提交原厂完整固件、厂商二进制或未脱敏的测试交接记录。
- 发布二进制时提供对应 Git tag 的完整源码，并继续遵守
  `AGPL-3.0-or-later`。
