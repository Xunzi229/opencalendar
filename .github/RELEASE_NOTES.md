## OpenCalendar v0.2.9

### 本次更新

- **时区**　可在「设置 → 个性化」中搜索城市、时区或 UTC 时差。月历、农历、订阅更新时间和假期倒计时都按所选时区计算。
- **法定节假日**　放假调休改为独立开关，可在「设置 → 节日订阅」中启用或关闭。关闭后不再显示休班标记和假期倒计时，也不再加载年度放假数据。
- **节日订阅**　预设列表改为香港、台湾、日本和美国节假日。可从预设中移除不需要的日历，之后仍能恢复。中国大陆放假安排继续由法定节假日开关控制。
- **界面**　修复打开月历和切换月份时的布局跳动，菜单和设置页过渡保持一致。

### 如何升级

v0.2.8 用户可在「设置 → 关于」中点击「下载更新」。如果尚未收到提醒，先点击「检查更新」。使用更早版本或 Windows 免安装版的用户，请从下表下载。

下载完成后，从托盘菜单退出旧版，再运行安装包或替换免安装文件。

### 下载

| 系统 | x64（Intel / AMD） | ARM64 |
| --- | --- | --- |
| Windows | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Windows_x64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Windows_x64.exe) · [MSI](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Windows_x64.msi) | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Windows_arm64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Windows_arm64.exe) |
| macOS | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_macOS_x64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_macOS_x64.app.tar.gz) | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_macOS_aarch64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_macOS_aarch64.app.tar.gz) |
| Linux | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Linux_amd64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Linux_x86_64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Linux_amd64.AppImage) | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Linux_arm64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Linux_aarch64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/Calendar_0.2.9_Linux_aarch64.AppImage) |

- Windows 免安装版需要 WebView2 Runtime。macOS 使用 M 系列芯片的设备请选择 ARM64。Linux 桌面需支持 AppIndicator。
- 本版未配置 Windows 代码签名或 Apple 公证。可下载 [SHA256SUMS.txt](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.9/SHA256SUMS.txt) 核对文件。

![OpenCalendar v0.2.9 个性化设置与时区](https://raw.githubusercontent.com/Xunzi229/opencalendar/v0.2.9/html/screenshots/settings-appearance.png)

[界面示例与使用说明](https://github.com/Xunzi229/opencalendar/blob/v0.2.9/README.md#界面示例) · [查看自 v0.2.8 以来的改动](https://github.com/Xunzi229/opencalendar/compare/v0.2.8...v0.2.9)
