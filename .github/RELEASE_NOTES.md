## OpenCalendar v0.2.10

### 本次更新

- **动态液态玻璃**　月历和设置窗口默认使用渐变玻璃，随系统切换深浅色。移动鼠标时，高光会跟随指针移动。
- **全局底色**　在「设置 → 个性化 → 全局底色」中，可以切换到纯白、雾蓝、薄荷绿、浅粉、深灰蓝或自定义颜色。月历、设置、下拉菜单和托盘日期图标会同步更新。
- **托盘与菜单栏**　Windows 和 macOS 的右键菜单换用新的图标和玻璃高亮，支持方向键选择、回车确认和 Esc 关闭。Linux 保留系统原生菜单。
- **日期详情**　节日名称、放假和补班标记移到星期旁边。切换普通日期和节日时，月历窗口不再因多出一行文字而忽高忽低。
- **Windows 更新**　从本版起，点击「下载更新」会按当前程序的架构和安装类型，打开对应的免安装 EXE、安装版 EXE 或 x64 MSI 下载链接。

### 如何升级

**正在使用 v0.2.9 的 Windows 免安装版或 MSI 版？** 本次请从下表下载同类型的文件。旧版的「下载更新」会打开 EXE 安装包链接。

其他 v0.2.9 用户可在「设置 → 关于」中点击「检查更新」，再点击「下载更新」。下载完成后，从托盘或菜单栏退出旧版，再运行安装包或替换应用文件。

### 下载

| 系统 | x64（Intel / AMD） | ARM64 |
| --- | --- | --- |
| Windows | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Windows_x64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Windows_x64.exe) · [MSI](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Windows_x64.msi) | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Windows_arm64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Windows_arm64.exe) |
| macOS | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_macOS_x64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_macOS_x64.app.tar.gz) | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_macOS_aarch64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_macOS_aarch64.app.tar.gz) |
| Linux | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Linux_amd64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Linux_x86_64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Linux_amd64.AppImage) | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Linux_arm64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Linux_aarch64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/Calendar_0.2.10_Linux_aarch64.AppImage) |

- Windows 免安装版需要 WebView2 Runtime。macOS 使用 M 系列芯片的设备请选择 ARM64。Linux 桌面需支持 AppIndicator。
- 本版未配置 Windows 代码签名或 Apple 公证。可下载 [SHA256SUMS.txt](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.10/SHA256SUMS.txt) 核对文件。

### 界面预览

| 全局底色 | 深色右键菜单 |
| --- | --- |
| ![个性化设置中的渐变玻璃底色](https://raw.githubusercontent.com/Xunzi229/opencalendar/v0.2.10/html/screenshots/settings-appearance.png) | ![深色模式下的托盘右键菜单](https://raw.githubusercontent.com/Xunzi229/opencalendar/v0.2.10/html/screenshots/tray-menu.png) |

[月历与使用说明](https://github.com/Xunzi229/opencalendar/blob/v0.2.10/README.md#界面示例) · [查看自 v0.2.9 以来的改动](https://github.com/Xunzi229/opencalendar/compare/v0.2.9...v0.2.10)
