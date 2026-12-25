## OpenCalendar v0.2.11

### 本次更新

- **离线黄历**　打开月历，点击任意日期即可查看当天的宜忌、干支纪年和生肖。默认在本机计算，无需联网或填写 API 密钥。
- **黄历设置**　在「设置 → 黄历服务」里，可以关闭「显示每日黄历」，也可以在「本地离线」和「TianAPI」之间切换。
- **今日标记**　当天日期右上角优先显示「今」，其他日期仍按设置显示「休」和「班」。当天的放假或补班信息可在日期详情中查看。
- **月历底栏**　移除了「数据来源」面板，保留假期和订阅入口。法定节假日仍可在「设置 → 节日订阅」中管理。

### 升级提示

**已使用 TianAPI 的用户请注意**，升级后默认启用本地离线黄历，已保存的密钥会保留。要继续使用在线查询，请在「设置 → 黄历服务 → 数据源」中选择「TianAPI」。

v0.2.10 用户可在「设置 → 关于」点击「检查更新」，然后选择「下载更新」。Windows 会按当前架构和安装类型选择文件。使用更早版本的免安装版或 MSI 版时，请从下表手动下载对应文件。

下载完成后，从系统托盘或菜单栏退出旧版，再运行安装包或替换应用文件。

### 下载

| 系统 | x64（Intel / AMD） | ARM64 |
| --- | --- | --- |
| Windows | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Windows_x64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Windows_x64.exe) · [MSI](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Windows_x64.msi) | [安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Windows_arm64-setup.exe) · [免安装版](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Windows_arm64.exe) |
| macOS | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_macOS_x64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_macOS_x64.app.tar.gz) | [DMG](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_macOS_aarch64.dmg) · [应用压缩包](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_macOS_aarch64.app.tar.gz) |
| Linux | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Linux_amd64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Linux_x86_64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Linux_amd64.AppImage) | [DEB](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Linux_arm64.deb) · [RPM](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Linux_aarch64.rpm) · [AppImage](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/Calendar_0.2.11_Linux_aarch64.AppImage) |

- Windows 免安装版需要 WebView2 Runtime。macOS 使用 M 系列芯片的设备请选择 ARM64。Linux 桌面需支持 AppIndicator。
- 本版未配置 Windows 代码签名或 Apple 公证。可下载 [SHA256SUMS.txt](https://github.com/Xunzi229/opencalendar/releases/download/v0.2.11/SHA256SUMS.txt) 核对文件。

### 界面预览

| 月历与每日宜忌 | 黄历服务设置 |
| --- | --- |
| ![月历中的今日标记、干支生肖和宜忌](https://raw.githubusercontent.com/Xunzi229/opencalendar/v0.2.11/html/screenshots/calendar.png) | ![本地离线黄历和 TianAPI 数据源切换](https://raw.githubusercontent.com/Xunzi229/opencalendar/v0.2.11/html/screenshots/settings-almanac.png) |

本地黄历使用 [lunar-typescript](https://github.com/6tail/lunar-typescript) 计算，应用内附带[许可声明](https://github.com/Xunzi229/opencalendar/blob/v0.2.11/src/renderer/public/lunar-typescript-LICENSE.txt)。

[使用说明](https://github.com/Xunzi229/opencalendar/blob/v0.2.11/README.md) · [查看自 v0.2.10 以来的改动](https://github.com/Xunzi229/opencalendar/compare/v0.2.10...v0.2.11)
