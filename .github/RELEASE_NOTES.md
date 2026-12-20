## OpenCalendar v0.2.8

### 本次更新

- **放假调休**　内置 2026、2027 年中国大陆放假和补班安排。首次离线打开月历，也能在「数据来源」中看到对应的通知原文地址。
- **联网同步**　同步失败时保留上次可用的安排。间隔 5 分钟后，重新打开月历或恢复联网即可自动重试。
- **日期图标**　设置侧栏和「关于」页的图标显示当天的星期和日号，按本地时间在午夜自动换日。
- **许可协议**　本版采用 [MITNC-1.0（MIT + NO CLAUDE）](https://github.com/Xunzi229/opencalendar/blob/v0.2.8/LICENSE)，具体授权范围和限制见协议原文。

### 如何升级

v0.2.7 用户可在「设置 → 关于」中点击「下载更新」。如果尚未收到提醒，先点击「检查更新」。使用更早版本或 Windows 免安装版的用户，请从下表下载。

下载完成后，从托盘菜单退出旧版，再运行安装包或替换免安装文件。

### 下载

| 系统 | x64（Intel / AMD） | ARM64 |
| --- | --- | --- |
| Windows | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Windows_x64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Windows_x64.exe) · [MSI](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Windows_x64.msi) | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Windows_arm64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Windows_arm64.exe) |
| macOS | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_macOS_x64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_macOS_x64.app.tar.gz) | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_macOS_aarch64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_macOS_aarch64.app.tar.gz) |
| Linux | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Linux_amd64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Linux_x86_64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Linux_amd64.AppImage) | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Linux_arm64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Linux_aarch64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/Calendar_0.2.8_Linux_aarch64.AppImage) |

- Windows 免安装版需要 WebView2 Runtime。macOS 使用 M 系列芯片的设备请选择 ARM64。Linux 桌面需支持 AppIndicator。
- 本版未配置 Windows 代码签名或 Apple 公证。可下载 [SHA256SUMS.txt](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.8/SHA256SUMS.txt) 核对文件。

![OpenCalendar v0.2.8 个性化设置与当日日期图标](https://raw.githubusercontent.com/Xunzi229/opencalendar/v0.2.8/html/screenshots/settings-appearance.png)

[界面示例与使用说明](https://github.com/Xunzi229/opencalendar/blob/v0.2.8/README.md#界面示例) · [查看自 v0.2.7 以来的改动](https://github.com/Xunzi229/opencalendar/compare/v0.2.7...v0.2.8)
