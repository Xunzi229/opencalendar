# OpenCalendar

常驻系统托盘或菜单栏的中文桌面日历，支持 Windows、macOS 和 Linux。点击图标就能查看农历、放假调休和下个假期倒计时。

**[下载最新版](https://github.com/Xunzi229/opencalendar/releases/latest)** · [v0.2.10 更新说明](https://github.com/Xunzi229/opencalendar/releases/tag/v0.2.10) · [反馈问题](https://github.com/Xunzi229/opencalendar/issues)

## 界面示例

| 月历与假期倒计时 | 个性化设置 |
| :---: | :---: |
| ![月历中的农历、休班标记和假期倒计时](html/screenshots/calendar.png) | ![时区、每周起始日、农历和休班标记设置](html/screenshots/settings-appearance.png) |

<details>
<summary>查看更多截图</summary>

| 放假安排与通知来源 | 元旦假期与订阅节日 |
| :---: | :---: |
| ![展开数据来源查看放假通知和检查日期](html/screenshots/calendar-source.png) | ![2027 年元旦假期、补班日期和各地区订阅节日](html/screenshots/calendar-newyear.png) |

| 深色模式 | 软件更新 |
| :---: | :---: |
| ![深色模式](html/screenshots/settings-dark.png) | ![检查更新](html/screenshots/settings-checked.png) |

| 节日订阅 | 菜单栏时钟 |
| :---: | :---: |
| ![法定节假日开关和按颜色区分的订阅日历](html/screenshots/settings-sources.png) | ![自定义日期和时间格式](html/screenshots/settings-clock.png) |

![macOS 菜单栏显示年月日和时分秒](html/screenshots/bar-seconds.png)

</details>

## 快速上手

1. 在[下载页](https://github.com/Xunzi229/opencalendar/releases/latest)选择对应系统和芯片的版本。Windows 提供安装版和免安装版，使用 M 系列芯片的 Mac 请选择 ARM64，Linux 桌面需支持 AppIndicator。
2. 启动后，点击托盘或菜单栏图标打开月历。选择日期查看当天详情，点击「今天」回到当天。
3. 点击月历右上角的齿轮打开设置，可开启「开机自动启动」。在「关于」中可以检查更新，下载后退出旧版再安装。

## 常用功能

- **放假调休**　「休」标记放假，「班」标记补班。中国大陆放假安排离线可查，联网后自动更新。点击「数据来源」可查看通知出处。可在「设置 → 节日订阅」中关闭法定节假日。
- **个性化**　在「设置 → 个性化」中选择全局底色，默认的渐变玻璃跟随系统深浅色。还可以设置每周起始日和时区，隐藏农历或休班标记。
- **节日订阅**　点击月历下方的「订阅」，选择地区或粘贴日历链接。点击带彩色圆点的日期即可查看节日。
- **菜单栏时钟（macOS）**　在「设置 → 个性化 → 菜单栏显示」中自定义日期和时间格式，可精确到秒。
- **黄历宜忌**　默认使用 [lunar-typescript](https://github.com/6tail/lunar-typescript) 在本地离线计算。可在「设置 → 黄历服务」中关闭显示，或选择 TianAPI 并保存密钥后在线查询。

## 许可协议

OpenCalendar 采用 [MITNC-1.0（MIT + NO CLAUDE）](LICENSE) 协议。除 Anthropic 及协议第 2 条列明的其他主体外，使用者可按协议使用、修改、分发和商用本项目。分发时须保留版权声明、许可声明和第 2 条的限制。
