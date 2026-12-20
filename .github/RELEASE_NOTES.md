## OpenCalendar v0.2.7

新增正式版更新提醒，重新设计设置页的按钮、开关和图标，支持浅色与深色外观。

**从 v0.2.6 或更早正式版升级，请先手动下载。** 下载完成后，从托盘菜单退出旧版，再运行安装包。使用免安装版的用户可以直接替换原文件。

如果你使用的是已带更新功能的测试包，可在「设置 → 关于」中点击「检查更新」，直接获取本次正式版。

### 下载

| 系统 | x64（Intel / AMD） | ARM64 |
| --- | --- | --- |
| Windows | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Windows_x64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Windows_x64.exe) · [MSI](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Windows_x64.msi) | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Windows_arm64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Windows_arm64.exe) |
| macOS | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_macOS_x64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_macOS_x64.app.tar.gz) | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_macOS_aarch64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_macOS_aarch64.app.tar.gz) |
| Linux | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Linux_amd64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Linux_x86_64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Linux_amd64.AppImage) | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Linux_arm64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Linux_aarch64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/Calendar_0.2.7_Linux_aarch64.AppImage) |

- Windows 免安装版需要 WebView2 Runtime。macOS 使用 M 系列芯片的设备请选择 ARM64。Linux 桌面需支持 AppIndicator。
- 本版未配置 Windows 代码签名或 Apple 公证。可下载 [SHA256SUMS.txt](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.7/SHA256SUMS.txt) 核对文件。

### 软件更新

- 从本版起，桌面端默认在启动或跨日时检查 GitHub 最新正式版，每天最多自动检查一次。发现新版本时，月历齿轮和设置侧栏的「关于」旁会出现红点。
- 在「设置 → 关于」可手动检查更新、查看发布说明或关闭自动检查。网络异常时会保留上次获取的版本信息，可手动重试。
- 点击「下载更新」后，默认浏览器会下载匹配当前应用架构的安装包。下载完成后由你手动安装。Windows 默认提供安装版，需要免安装版时请从发布页下载。

### 设置界面

- 设置面板和卡片采用半透明背景，侧栏和「关于」页换用简洁的线条图标，当前分类以紫靛色标记。
- 「保存」「检查更新」等主要操作使用高对比度实色按钮，「完成」「取消」采用半透明样式。开关和选中项随浅色、深色模式调整。

![OpenCalendar v0.2.7 软件更新面板](https://raw.githubusercontent.com/Xunzi229/opencalendar/v0.2.7/html/screenshots/settings-checked.png)

[查看完整界面示例和使用说明](https://github.com/Xunzi229/opencalendar/blob/v0.2.7/README.md#界面示例) · [查看自 v0.2.6 以来的改动](https://github.com/Xunzi229/opencalendar/compare/v0.2.6...v0.2.7)
