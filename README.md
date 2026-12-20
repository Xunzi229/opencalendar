# OpenCalendar

一款常驻系统托盘的中文桌面日历，支持 Windows、macOS 和 Linux。点击图标即可查看农历、放假调休、假期倒计时和订阅的节日。

**[下载最新正式版](https://github.com/Xunzi229/opencalendar/releases/latest)** · [v0.2.7 更新说明与下载](https://github.com/Xunzi229/opencalendar/releases/tag/v0.2.7) · [软件更新](#软件更新) · [节日订阅教程](#节日订阅)

## 界面示例

以下截图来自 macOS 版 OpenCalendar。

| 月历与假期倒计时 | 每周起始日与显示选项 |
| :---: | :---: |
| ![月历中显示农历、休班标记和下个假期倒计时](html/screenshots/calendar.png) | ![个性化设置中预览周日开头的月历，独立开关农历与休班标记](html/screenshots/settings-appearance.png) |

<details>
<summary>查看深色模式、软件更新、节日订阅和菜单栏时钟</summary>

| 深色模式 | 软件更新 |
| :---: | :---: |
| ![深色玻璃背景下的个性化设置](html/screenshots/settings-dark.png) | ![关于页显示当前版本、检查更新按钮和自动检查开关](html/screenshots/settings-checked.png) |

| 按颜色区分不同的节日来源 | 自定义菜单栏日期和时间 |
| :---: | :---: |
| ![管理五个地区的节假日日历](html/screenshots/settings-sources.png) | ![macOS 菜单栏时钟的自定义格式及实时预览](html/screenshots/settings-clock.png) |

选择「精确到秒」后，菜单栏中的实际效果如下。

![菜单栏以单行显示年月日和时分秒](html/screenshots/bar-seconds.png)

</details>

## 使用月历

- 点击托盘图标显示或隐藏月历。工具栏可切换年份、月份或跳转到节假日。
- 同一用户只能运行一个实例。重复启动时保留当前窗口状态，退出后可再次启动。
- 月历默认从周日开始，可在“设置 → 个性化”中改为周一。今天用红底白字标出，选中其他日期时显示浅红底。点击日期可查看当天的农历、节日和黄历。
- 点击其他窗口或桌面时，设置会自动收起，再次打开时保留当前页面和输入。
- 在“设置 → 个性化”中可单独开关农历和休班标记。农历由系统 `Intl` 中国历计算，无需联网。
- macOS 在“设置 → 个性化 → 菜单栏显示”中可选原始图标、纯日号、月/日或星期。也可以直接选择时分、年月日、含星期或精确到秒。文字在原菜单栏位置横向显示，点击即可打开月历。
- 打开“自定义格式”后，默认显示 `YYYY-MM-DD HH:mm:ss`，可改成 `YYYY-MM-DD`、`MM-DD` 或 `HH:mm`。大写 M 表示月份，小写 m 表示分钟。选择任一预设可退出自定义模式。
- Windows 使用原始日历图标，隐藏托盘自定义选项。Linux 在“设置 → 个性化 → 托盘图标”中调整样式，文字显示效果取决于桌面面板。
- 悬停日期支持 `YYYY年M月D日 dddd` 或 `YY/MM/DD ddd` 等格式。双写月、日补零，`ddd` 显示“周日”，`dddd` 显示“星期日”。留空恢复默认提示，“恢复默认”同时重置图标。Linux 的系统托盘可能不显示悬停提示。
- 如需查看宜忌，在“设置 → 黄历服务”中保存 TianAPI Key。桌面端使用 SQLite 缓存黄历数据。

## 软件更新

从 v0.2.6 或更早的正式版升级，请先[手动下载新版](https://github.com/Xunzi229/opencalendar/releases/latest)。从 v0.2.7 起，可在「设置 → 关于」中检查后续更新。

桌面端默认在启动或跨日时检查 GitHub 最新正式版，每天最多自动检查一次。发现新版本时，月历的设置按钮和「关于」旁会出现红点。打开「设置 → 关于」可手动检查、查看发布说明或关闭自动检查。

点击「下载更新」会用默认浏览器下载对应系统和架构的安装包。下载后先从托盘退出旧版，再手动安装。Windows 默认下载安装版，如需免安装版，可从发布说明中的 Assets 下载不带 `-setup` 的 EXE。

## 节日订阅

首次添加时，点击月历工具栏的“订阅”，或打开“设置 → 节日订阅”。订阅只读，无需登录 Apple 账户，不会同步到个人 iCloud 日历。

1. **添加**　在“Apple 节假日日历”中选择中国大陆、中国香港、中国台湾、日本或美国，点击“＋ 订阅”。也可点击“＋ 订阅链接”，粘贴 `https://` 或 `webcal://` 地址，选好颜色后点击“订阅”。名称留空时使用日历名称或来源域名。
2. **查看**　月历用彩色圆点标记节日。选中日期可按来源查看当天的节日。再次点击“订阅”可浏览本月列表，点击条目跳转到对应日期。
3. **管理**　从本月列表进入“管理订阅”。点击“编辑”可改名、改色。关闭某个日历的开关会隐藏节日并暂停自动更新，保留本机缓存。
4. **刷新**　打开月历、跨日或恢复显示时，应用会检查已启用的订阅，每个来源按本机日期每天最多自动检查一次。更新失败会保留上次的节日，可随时点击“刷新”重试。
5. **移除**　选择“编辑 → 取消订阅 → 确认移除”，删除该订阅及本机缓存。

### 订阅源限制

- 使用可信的 ICS 直链。`webcal://` 会转为 HTTPS，不接受带用户名或密码的地址。桌面端和浏览器分别在本机保存完整链接和解析后的节日。
- 文件须为 UTF-8 编码，最大 2 MiB，读取超时为 15 秒。仅导入有标题的全天事件，忽略定时日程。节日名称和覆盖年份由来源提供。
- 单个事件最长 366 天。支持年度及简单的月、周、日重复规则。重复规则最多展开到 10 年后的年底，每个来源最多处理 10,000 个日期。

## 法定假期与倒计时

- 中国大陆的“休”“班”标记和假期倒计时由放假调休安排决定。订阅中的同名节日或“休”“班”字样不会改变这些结果。倒计时始终以今天为基准，切换月份或选中其他日期不会改变倒计时。
- 放假安排按年份维护在 `holidays/<年份>/holidays.json`，目前收录了 [2026 年](holidays/2026/holidays.json)和 [2027 年](holidays/2027/holidays.json)。构建时自动汇总并打包，首次启动离线也能查看。未收录的年份不推测放假或补班日期。
- 显示月历、跨日或恢复联网时，应用从 `main` 同步[汇总配置](holidays.json)。校验通过的年份会缓存到本机并覆盖相应内置安排。缺失或无效的年份继续使用缓存或内置数据。
- 按本机自然日检查，当天成功后不再请求。失败后至少间隔 5 分钟，等下次触发时再试。并发检查共用同一个请求，单次超时 10 秒，没有后台轮询。
- 无法写入本地存储时会提示，检查记录仅在本次会话有效。清除应用数据会一并清除缓存和检查记录。

### 维护放假安排

1. 只编辑对应年份的 `holidays.json`。例如，新增 2028 年安排时创建 `holidays/2028/holidays.json`。每个文件是一个数组，每项包含 `Name`、`StartDate`、`EndDate`、`CompDays`（补班日期）和 `URL`（政府网站 HTTPS 通知链接）。
2. 运行 `npm run holidays` 校验并生成根目录的 `holidays.json`。`npm run dev` 和 `npm run build` 也会自动生成，`npm test` 会检查汇总文件是否同步。
3. 将年度文件和生成的汇总文件一起提交到 `main`。已安装的应用可以从原地址同步，无需发布新版本。

## 开发与验证

项目使用 Tauri 2、Rust、React 19、TypeScript 和 Vite 构建。安装依赖并启动浏览器预览。

```bash
npm ci
npm run dev
```

Vite 开发服务器仅代理五个 Apple 预设地址。浏览器读取其他订阅需要来源允许跨域访问（CORS），静态构建也不包含开发代理。桌面端由 Rust 直接读取订阅。托盘、自动窗口尺寸、开机启动和黄历服务需在桌面端验证。

运行前端测试、类型检查和构建。验证范围见[项目优化计划与验收记录](OPTIMIZATION_PLAN.md)。

```bash
npm test
npm run typecheck
npm run build
```

在 GitHub Actions 的 [Calendar desktop preview](https://github.com/Xunzi229/opencalendar/actions/workflows/preview.yml) 中打开一次成功构建，从 Artifacts 下载对应平台的临时桌面包，保留 7 天。本地运行 `npm run tauri:dev` 或构建 `npm run tauri:build` 需要 Rust 1.89 或更高版本和平台构建依赖，Windows 还需要 MSVC C++ Build Tools 与 Windows SDK。

## 目录

```text
opencalendar/
├─ src/
│  ├─ renderer/
│  │  └─ src/
│  │     ├─ api/
│  │     ├─ global.d.ts
│  │     ├─ main.tsx
│  │     └─ styles.css
│  └─ shared/
├─ src-tauri/
│  ├─ capabilities/
│  ├─ src/
│  ├─ Cargo.toml
│  └─ tauri.conf.json
└─ TAURI_MIGRATION_PLAN.md
```

## 开机自动启动

在托盘菜单中打开“设置”，开启“开机自动启动”即可在下次登录系统后自动运行并驻留托盘；关闭开关会移除对应启动项。首次打开和重新返回设置页时会重新读取系统状态，修改后再次读取确认，不依赖本地缓存的开关值。

Windows 注册当前用户启动项，并检测任务管理器中的禁用状态；macOS 使用 LaunchAgent；Linux 使用 XDG 自启动项，遵循 `XDG_CONFIG_HOME`（AppImage 使用原始 AppImage 路径）。默认不启用；设置会立即生效，无需点击 TianAPI Key 的保存按钮。Windows 免安装 EXE 和 Linux AppImage 应先放到固定位置，再开启自动启动；移动文件后重新开启开关即可更新启动路径。

## 自动发布

GitHub Actions 在推送 `v*` 标签时构建 macOS、Windows、Linux 的 x64 / ARM64 安装包；也可以在 Actions → Release 中填写已有标签手动重试。

1. 同步更新 `package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` 和 `src-tauri/Cargo.lock` 的应用版本。
2. 更新 `.github/RELEASE_NOTES.md`，提交并推送代码。
3. 创建并推送标签，例如 `git tag v0.1.0` 和 `git push origin v0.1.0`。

工作流先执行前端测试和构建，再创建草稿 Release。六组平台构建全部成功后才公开 Release，并上传 `SHA256SUMS.txt`。失败时草稿保留，可重跑失败的任务；已公开版本不能覆盖发布，应创建新版本。

带预发布后缀的标签（例如 `v0.2.5-beta.1`）会发布为 Pre-release。Windows MSI 要求纯数字安装包版本，工作流将其映射为 `0.2.5.1`；应用版本和下载文件名仍使用 `0.2.5-beta.1`。发布工作流修复后，可以从最新 `main` 手动运行 Release，并填写原有草稿版本标签进行补建。

Windows ARM64 提供 NSIS 安装程序，Windows x64 另提供 MSI；macOS 提供 DMG 和应用压缩包；Linux 提供 DEB、RPM 和 AppImage。当前未配置平台签名证书或 Apple 公证凭据。

发布文件统一包含版本、系统和架构。Windows 另提供不带 `-setup` 后缀的免安装 EXE（需要系统 WebView2 Runtime）。已有版本可通过 Actions → Windows standalone EXE 补建 x64 / ARM64 可执行文件并更新校验文件。

## 图标维护

`src/renderer/public/calendar-icon.svg` 是新版 macOS 风格日历图标的矢量原稿（固定数字 17 是品牌图案，不表示当天日期）。编辑后执行 `npm run icons`，自动更新 Tauri 各平台图标，以及 `resources/icon.png` 和 `resources/icon.ico`。网页标识及 favicon 直接使用同一 SVG。

设置侧栏和「关于」页的图标显示本地星期和日号，到午夜自动换日。浏览其他月份或更改每周起始日不会改变图标上的日期。

托盘日期由 `scripts/generate-date-icons.mjs` 单独生成，采用大号深色数字、白底和窄红条，并输出 64px PNG，适配小尺寸托盘和高 DPI。

Windows 和 macOS 上，月历对准托盘图标中心，从底部任务栏向上弹出，从顶部菜单栏或任务栏向下弹出。切换月份或展开详情时保持对齐，靠近屏幕边缘时向内移动以显示完整窗口。Windows 与任务栏之间留 1 个逻辑像素。Linux 无法获取托盘图标位置，沿用工作区右下角定位。

点击托盘图标打开日历时，播放约 200ms 的轻微滑入和淡入动画。Windows 和 Linux 从下向上进入，macOS 从菜单栏方向进入。开启系统“减少动态效果”时直接显示。
