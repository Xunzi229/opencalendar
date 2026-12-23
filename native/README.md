# OpenCalendar 原生预览

这是独立实验目录。原有的 Tauri 和 React 版、用户配置与发布工作流都不变。以下命令均从仓库根目录执行。

| 入口 | 当前实现 |
| --- | --- |
| `core/` | Rust 计算 42 格月历、农历、节日、调休和假期倒计时，读取本地 ICS，提供版本比较 |
| `platforms/windows/` | C# 与 WinUI 3 窗口，系统托盘日期图标使用 .NET NotifyIcon |
| `platforms/macos/` | SwiftUI 菜单栏日历，在支持的系统上使用 glassEffect，旧系统使用原生材质 |
| `platforms/linux/` | Rust 与 GTK4 独立窗口，暂未接入系统托盘 |
| `resources/` | 由 Node.js Intl 生成的离线农历月首表 |

## 体验

选中日期可查看完整农历与节日名称，详情中的倒计时始终从今天计算。齿轮菜单可切换周起始日、农历、休班标记、法定节假日和底色。默认渐变玻璃跟随系统深浅色。可以打开一个本地 `.ics`，导入内容只在本次运行期间生效，支持非重复的全天事件。

Windows 版点击托盘日期图标可隐藏或显示窗口，右键可打开设置或退出。关闭主窗口会退出预览。独立设置保存在 `%LOCALAPPDATA%\OpenCalendar.Native\settings.json`。本地生成的 `native/out/windows-x64/` 是完整运行目录，需保留 EXE 旁的库和资源，不提交到 Git。

## 构建

使用支持 Rust 2021 和 `LazyLock` 的稳定版 Rust。Windows 与 macOS 先构建本机架构的核心库。Linux 项目直接依赖核心 crate。

```sh
cargo test --manifest-path native/core/Cargo.toml --locked
cargo build --manifest-path native/core/Cargo.toml --release --locked
```

### Windows x64

使用 x64 Rust 工具链和 .NET 8 SDK。构建后运行输出目录中的 OpenCalendar.exe。

```powershell
dotnet build native/platforms/windows/OpenCalendar.csproj -c Release -p:Platform=x64 -p:SelfContained=true -o native/out/windows-x64
```

### macOS

需要 macOS 13 或更高版本及 Swift 5.9 或更高版本。运行后点击菜单栏中的日号。

```sh
swift run --package-path native/platforms/macos -c release
```

### Linux

安装 GTK4 开发库、pkg-config 和 Rust 工具链后运行。

```sh
cargo run --manifest-path native/platforms/linux/Cargo.toml --release
```

## 共享数据与边界

Windows 和 macOS 使用 `core/include/opencalendar.h` 中的 C 接口。传给 `oc_month` 的参数是以 NUL 结尾的 UTF-8 JSON，例如以下请求。

```json
{"today":"2026-12-22","selected":"2026-12-25","mondayFirst":false,"showHolidays":true,"ics":""}
```

`selected` 决定月份，支持 1901 至 2099 年。无效请求返回空指针，调用方读取结果后用 `oc_free` 释放一次。Linux 直接调用同一个 Rust 函数。

节假日编译时读取仓库根目录的 `holidays.json`，更新数据后重新构建核心。农历与现版使用相同的中文日历格式，若需重建数据，运行 `node native/resources/generate-lunar.mjs`。

此版聚焦月历交互。时区使用系统本地时间，尚未接入远程订阅、黄历服务、开机启动或自动更新。版本比较函数不会自动下载安装包。
