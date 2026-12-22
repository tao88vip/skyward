# Xiaomi Pad 6S Pro 12.4 (sheng) Feature and Test Status

Source version: `0.6.1` (upstream base `99785c2`)
Tested system: `OS4.0.4.0.XNXCNXM` (Android 17 / HyperOS 4)
Device layout: A/B (`recovery_a` / `recovery_b`, `boot`, `init_boot`, `vendor_boot`, `super`, Virtual A/B), Wi-Fi-only tablet

This branch is maintained for personal research and device testing. Stability,
compatibility, maintenance, release cadence, and future updates are not
guaranteed. See [FORK_NOTICE.md](FORK_NOTICE.md) and
[DISCLAIMER.md](DISCLAIMER.md).

Before any operation that changes a partition, back up and verify every
partition that may be written. The author and contributors accept no liability
for data loss, device damage or other loss.

## Status key

- **Verified on device**: completed on the current `sheng` hardware running
  `OS4.0.4.0.XNXCNXM`.
- **Implemented, awaiting acceptance**: code, build, and host/target checks
  pass, but the complete hardware workflow has not been exercised.
- **Partial / hardware differences**: limited by device hardware, fork
  packaging, or an unaccepted flow.
- **Unsupported / not applicable**: not applicable to this device's hardware
  or intentionally excluded.

## Verified on device

| Feature | Result |
| --- | --- |
| Recovery flash and boot | Flashed to `recovery_b` with SHA-256 read-back verification and booted cleanly |
| Display and tablet UI | Native landscape DRM mode `3048x2032` with upstream v0.6.1 widescreen UI |
| Automatic backlight & persistence | Panel DT brightness (`normal_max = 2047` / `max = 4095`) works and persists across Recovery reboots |
| Touch mapping & stylus filtering | `nt36532_touch` + `touch_report_debug`, `swap_xy + flip_y` mapping accurate; `NVTCapacitivePen*` stylus nodes skipped |
| Android 17 FBE decryption | `/data` unlocked via OS4 `described` chain (`qseecomd`, `ssgtzd`, `keymint-service-qti`, `gatekeeper@1.0-service-qti`, `boot@1.2-service`) |
| Cold-boot WLAN & persistence | `qca_cld3_kiwi_v2` loads cleanly on cold boot (`ENODEV` race fixed), `wlan0` comes UP, `wpa_supplicant` runs, and WLAN settings persist across Recovery reboots |
| USB MTP and root ADB | MTP service and root ADB shell work in Recovery |
| CPU governor | `init.kernel.post_boot.sh` runs and sets up the normal WALT CPU governor |

## Implemented, awaiting full acceptance

| Feature | Status |
| --- | --- |
| HyperOS online OTA check & download | WLAN initialization and persistence verified; end-to-end OTA check and full-package download/install not yet signed off |
| Install ROM / OTA ZIP / `payload.bin` / `adb sideload` | Upstream A/B install paths compiled and included; not yet tested on `sheng` |
| Partition image flash from Install | Implemented upstream; not yet exercised on `sheng` |
| Backup and restore | Configured for `/data`, boot/recovery partitions, and `persist` EFS; full device round-trip pending |
| Wipe data / caches & filesystem repair | Implemented upstream; not yet accepted on `sheng` |
| File manager, terminal, and USB OTG | Implemented upstream; end-to-end device acceptance pending |
| Dual boot | Static `skyward-system-init` is built and packed into the image; end-to-end dual-boot install/switch pending |
| `fastbootd`, slot switch, and reboot targets | Implemented upstream; per-target acceptance (including bootloader / fastbootd / EDL) pending |
| Extended sleep / wake stability | Not yet stress-tested on `sheng` |

## Partial support / hardware differences

| Feature | Note |
| --- | --- |
| EFS backup | Wi-Fi-only tablet: `[backup].efs` only includes `persist` (no cellular `modemst`/`fsg`/`fsc` or IMEI) |
| Touch coordinate transform | Native KMS panel is `3048x2032` landscape while the Novatek digitizer reports `20320x30480` portrait coordinates; handled via `swap_xy = true` and `flip_y = true` in `devices/sheng.toml` |
| Skyward online self-update | Upstream self-update tracks upstream releases; `sheng` builds are currently distributed through this fork's Releases (`v0.6.1-sheng`) |
| Reflash Skyward after system update | Upstream A/B flow is present, but not yet verified on `sheng` |

## Unsupported / not applicable

| Feature | Reason |
| --- | --- |
| Cellular EFS / IMEI backup | `sheng` is a Wi-Fi-only tablet without cellular modem partitions |
| Haptics / vibration feedback | No `[haptics]` actuator configured for `sheng` |
| Stylus pen input in Recovery UI | `NVTCapacitivePen`, `NVTCapacitivePenM80p`, and `NVTCapacitivePenP81c` are intentionally ignored so Recovery binds reliably to the finger touchscreen |

## Publication boundaries

- Never commit full partition dumps, `persist`, `keymaster`, `keystore`,
  serial numbers, or MAC addresses.
- Never commit WLAN passwords, private keys, signing keystores, or logs with
  personal data.
- Do not commit complete vendor firmware, proprietary binaries, or unredacted
  device handoff notes.
- Binary releases must link to the complete source at the corresponding Git tag
  and remain compatible with `AGPL-3.0-or-later`.
