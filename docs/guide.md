# 晴舟 · 使用与构建指南

一款用 Rust 绘制的横屏桌面天气应用，默认窗口 1100 × 694，使用系统中文字体和 wgpu 图形后端。运行时无需安装 Rust 或部署服务器。同一系统用户的两个主题版本共享设置、天气缓存和请求限额。

## 下载安装

打开 [GitHub Releases](https://github.com/fanta0625/qingzhou-weather/releases/latest)，按系统选择三主题版。首次启动使用演示数据，可在「设置」中填写自己的和风天气 Host 和 Key。

| 平台 | 安装文件后缀 |
| --- | --- |
| Windows 64 位 | `windows-x64-setup.exe` |
| Windows 32 位 | `windows-x86-setup.exe` |
| Linux x86_64 | `_amd64.deb` |
| Linux 32 位 x86 | `_i386.deb` |
| Linux 龙芯 LoongArch64，LP64D 新世界 ABI，支持 LSX | `_loong64.deb` |

Windows 安装程序面向当前用户，默认安装到 `%LOCALAPPDATA%\Programs\Qingzhou`，可从开始菜单启动。安装包未进行代码签名。可在系统「已安装的应用」中卸载，个人设置与密钥会保留。如需清除数据，请先在应用内清除。

## Linux 安装

用 `dpkg --print-architecture` 选择对应的安装包。已在 WSL2 的 Debian 13 amd64 下验证 X11 和 Wayland。各包的 glibc 最低版本以 DEB 依赖为准，amd64 使用系统 OpenSSL，交叉编译的 i386 与 loong64 静态链接 OpenSSL。所有架构都需要系统提供可用的图形驱动。安装与启动请使用普通桌面账户，仅安装软件包时使用 sudo。

在 Debian 13 或满足依赖的 Ubuntu 24.04 等系统中，进入下载目录执行以下命令。安装后也可从应用菜单启动「晴舟」。

```sh
sudo apt install ./qingzhou_0.1.2_amd64.deb
qingzhou
```

本地运行 Linux 打包脚本还会生成便携压缩包，可以在具备运行库的桌面环境中解压运行。需要可用的 Vulkan 或 EGL/OpenGL 驱动、X11 或 Wayland、xkbcommon、CA 证书，以及文鼎 PL 楷体、Noto CJK 和 Liberation Serif 字体。Debian 系字体包为 `fonts-arphic-ukai fonts-noto-cjk fonts-liberation`。压缩包不内嵌字体、系统库或个人数据。

```sh
tar -xzf qingzhou-0.1.2-linux-amd64.tar.gz
./qingzhou-0.1.2-linux-amd64/qingzhou
```

下载发布页中的 SHA256SUMS 后，可在同一目录执行 `sha256sum -c --ignore-missing SHA256SUMS`。Windows 配置无法在 Linux 上直接解密。卸载 deb 可用 `sudo apt remove qingzhou`，若要同时删除个人数据，请先在应用中点「清除本地数据」。

## Windows 本地构建版本

- **晴舟-纯代码.exe** 包含「水墨江湖」和「松林山居」。山峦、江岸、花枝、塔楼、舟影都由 Rust 绘制，无需背景图片。
- **晴舟.exe** 额外包含「江南水乡」的白墙、石桥和灯笼。三个主题均由代码绘制，无需背景图片。

## 高清画面

放大窗口或按空格进入沉浸模式，画面会按窗口尺寸和系统显示缩放比例绘制。山水采用抗锯齿矢量路径，底景缓存最高 4096 × 2688，受设备纹理尺寸上限约束。天气、天光和水面反射按实际绘制区域逐帧计算。大窗口会占用更多显存。原有的「像素山居」偏好会自动对应到「松林山居」。

## 观天与画境

- 点击右上角的月亮「暗色」切换到深色界面，点击同一位置的太阳「亮色」切回浅色。按钮显示下一次点击的效果。默认亮色，重启后沿用上次选择。同一画境的时段、季节和天气不变，切换时保留选中的日期和时辰。
- 顶栏的富春江、黄山、漓江、庐山、孤山切换山水构图。改变实际预报地点，请点左上城市名或顶栏「设置」。
- 点「画境」切换主题。全部主题可以手选春夏秋冬，或按预报地点月份自动切换，3 至 5 月为春，6 至 8 月为夏，9 至 11 月为秋，12 至 2 月为冬。切换季节保留实况，冬季是否下雪取决于天气。
- 「十二时辰」从当前观测开始，每两小时取一个点，最多显示 12 个点。点「后四时辰」向后移动四个点。点击曲线下方的时辰或七日卡可查看详情。
- 顶栏显示预报地点当地的日期和星期。「七日晴雨册页」按星期和公历月日排列，周六、周日用暖色标出。点选日期可查看农历和高低温。跨天后按日期匹配缓存，缺少预报的日期显示「—」。
- 「清气」为 AQI，优先显示中国标准，只有美国标准时标注 US。空气质量请求失败时显示横线。湿润为相对湿度，目力为能见度，紫外线为 UV 指数。日出日落按预报地点当地时间显示。
- 农历、干支年、节气、七十二候由 tyme4rs 在本地计算。题跋和宜忌按画面天气和季节选取，供赏玩。

## 随机题诗

- 点击左侧的竖排诗句或朱印可立即换一首。在「画境」的「题诗」一栏可以查看作者与篇名，也可以点「换一首」。
- 默认使用内置的 50 组诗句。按雨、雪、雾、星夜、朝晖、落霞和四季分为 10 组，优先匹配当前画面的天气，随后考虑时段和季节。同一分类随机洗牌，轮完一遍才重复。每 30 分钟或画面进入另一分类时自动更换。预览时题诗跟随预览场景。
- 只有点「联网取诗」才会向[古诗词·一言](https://gushi.ci/)请求当前分类的随机诗句，服务方能看到出口 IP 和所选分类。请求不附带城市、经纬度和和风天气密钥，不计入和风请求。两次在线请求至少间隔 15 秒。
- 两列各容纳 4 至 7 字，接口超时、格式不合适或诗句重复时改用本地诗库。联网结果仅用于本次显示，作者与篇名按接口返回显示。

## 日出日落与时光

- 点「画境」选择「时光 · 自动」和「天气 · 实况」，天空、山水、菜单栏和预报配色会随预报地点的当地时间及天气改变。亮暗模式由右上角按钮控制，日落后仍可使用亮色，白天也可使用暗色。日出与日落时间显示在右下方「岁时物候」中。
- [和风天气每日预报](https://dev.qweather.com/docs/api/weather/weather-daily-forecast/) 按经纬度和当地日期提供日出、日落、太阳正午和民用曙暮光时间。应用每隔约两秒按当地时钟更新光照，不需要为光照单独发起网络请求。天气实况仍按设置每 30 或 60 分钟刷新。
- 每日预报缓存 3 小时，跨天时重新请求。网络不可用时，优先选用缓存中匹配今天日期的天文数据。缺少日出或日落时对应时间显示「—」，动画以当地 06:00 或 18:00 近似，缺少正午时使用昼长中点。未配置账户时使用演示时间表。
- 想立刻查看变化，可以在「画境」选择「晴」，再选日出、上午、正午、午后、黄昏或夜晚。时光与天气可以分别预览，右侧预报数据保持不变。点击画面下方「退出预览」恢复自动时间和实况天气。
- 两种模式中的预报配色都随天气和时段微调。晴夜有银河和流星，暗色模式的时辰曲线上方还可见北斗七星。多云时星光减弱，雨、雪、雾和雷雨时隐藏。
- 日月位置、月牙、星空、水面倒影和闪电是艺术化模拟。雷雨时会出现短暂闪光，雨雪和浓雾时隐藏日月。

## 首次使用

已配置过的用户可以直接打开新版。未配置时默认展示庐山小雪，左上标有“演示数据”。演示数据是固定样例，不会发出定位或天气请求。

1. 在[和风天气控制台](https://console.qweather.com/)的“设置”中复制专属 [API Host](https://dev.qweather.com/docs/configuration/api-host/)，例如 `xxxxxxxx.xy.qweatherapi.com`。翻到项目管理，找到 API KEY 类型的凭据。
2. 在晴舟右上角打开“设置”，分别粘贴 Host 和 API Key。不要填写 JWT 私钥、凭据 ID 或项目 ID。
3. 选“IP 自动定位”或“手动城市”，点“保存并更新”。同名地点取搜索首项，可输入更精确的区县或 Location ID。IP 定位受代理、运营商影响，出错时可改为手动。
4. “更新于”显示观测地点的当地时间。默认每 30 分钟自动刷新，可在设置里改成 1 小时。最小化时暂停动画和自动请求，恢复时检查是否需要刷新。更新失败保留已有缓存，并显示错误。没有成功记录时继续显示演示标识。

## 本地缓存与限额

原有 Windows 用户可直接打开新版，继续使用已保存的 Host、Key 和城市。此版本直连和风天气，无需云函数。程序不含个人凭据。换电脑、系统或用户时需另行配置。

- 重启时复用当前刷新周期内的实况。手动刷新在最近 60 秒内复用同一地点的成功结果。逐小时预报和 AQI 缓存 1 小时，七日预报缓存 3 小时，按预报地点的日期在跨天时提前刷新。地点缓存 24 小时。
- 本版对当前电脑的当前用户设置滚动限额，任意 1 小时最多 12 次，任意 24 小时最多 150 次。每次向和风天气发出请求前计 1 次，失败也占用本地额度。超过上限后保留已有缓存，稍后重试。其他设备、旧版应用及使用同一 Key 的其他程序不计入本机计数。
- 加密计数文件只保存请求时间戳。多窗口通过 refresh.lock 避免同时刷新。设置里的“清除本地数据”也会重置本机计数，不影响服务商账单。

## 互动

- 在「画境」中选「秋」→「上午」→「晴」，依次点「微风」「中等风」「强风」，观察落叶的翻转与漂移、枝头摇动和水面波纹。选「无风」或「大风」可以对比两端。春天有花瓣，夏夜可见萤火。
- 共有 27 种天气预设。可比较少云、多云和阴天，细雨、阵雨和暴雨，小雪、阵雪和暴雪，或试试冰雹、冻雨、雨夹雪、浓雾、霾、浮尘、扬沙、沙尘暴、酷热和严寒。各预设组合不同的光照、粒子、遮蔽和水面效果。降雪越强，积雪越快，雨夹雪会让积雪消融。
- 时光、天气和风力可以独立预览。预览只改变画面、配色和题诗，气温、风级和预报仍显示原始数据。点「恢复实况」或「退出预览」可同时退出这三项预览。主题和季节会保留，想让季节自动变化，请选「随月份」。
- 实况模式使用已有的[和风天气实况](https://dev.qweather.com/docs/api/weather/weather-current/)数据。风速连续调节动画，风向影响横向漂移，阵风影响短时起伏。云量、降水强度、能见度影响云层、雨雪和远景。缺失字段按风级或天气类型估算。两次天气刷新之间由本地程序模拟动态变化，切换预览不会额外请求天气接口。
- 想看流星，可在「水墨江湖」或「松林山居」里选「夜晚」和「晴」，单击左侧天空中部。等待片刻也会有流星自动划过。
- 点击或拖动河面产生涟漪。可点枝头，在江南水乡还可点灯笼。
- 选“大雪”，等几秒让底边出现积雪。点击雪层弹起雪花，水平拖动扫雪。回暖或下雨后逐渐融化。积雪是视觉模拟，关闭程序后重置。
- 空格切换沉浸模式，Esc 返回。雷雨预览含短暂闪光。

## 密钥、网络和缓存

- Linux 使用 AES-256-GCM 加密账户、天气、请求记录与画境偏好。默认数据目录为 `~/.local/share/qingzhou/`，密钥文件为 `~/.config/qingzhou/master.key`，分别遵循 `XDG_DATA_HOME`、`XDG_CONFIG_HOME`。应用子目录权限为 0700，文件为 0600，建议使用 Linux 原生文件系统。密钥保存在本机文件中，能读取整个用户目录的人也能解密。请勿将密钥和数据一起分享。设置中清除数据会一并删除密钥。
- 使用 Windows 当前用户范围的 [DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) 加密保存配置及缓存。文件在 `%LOCALAPPDATA%\Qingzhou\account.dpapi` 和 `forecast.dpapi`。在设置中可以清除这两个文件。复制 EXE 不会复制凭据。
- 仅通过 HTTPS 向校验过的专属域名发送 [X-QW-Api-Key 请求头](https://dev.qweather.com/docs/configuration/authentication/)，禁止重定向。Key 不进入请求 URL。保存时留空可沿用原 Key，更换域名需要重填。保存后才联网校验，输入错误请重新保存。
- 加密可以降低文件被直接复制后泄密的风险。同一用户下运行的程序仍可能解密，运行时内存和系统剪贴板也不受文件加密保护。请勿把 Key 发给他人。
- 自动定位时 [ipwho.is](https://ipwhois.io/documentation) 可见出口 IP，应用只读取近似经纬度，不保存原始 IP，不给定位服务发送和风凭据。手动模式跳过 IP 服务。
- 和风天气 [城市搜索](https://dev.qweather.com/docs/api/geoapi/city-lookup/) 接收城市名称或经纬度，天气接口接收经纬度。数据来自 [实况](https://dev.qweather.com/docs/api/weather/weather-current/)、[小时预报](https://dev.qweather.com/docs/api/weather/weather-hourly-forecast/)、[七日预报](https://dev.qweather.com/docs/api/weather/weather-daily-forecast/) 和 [实时空气质量](https://dev.qweather.com/docs/api/air-quality/air-current/)。首次查询最多 5 次和风请求，仅更新实况用 1 次。调用费用以个人账号的计费方案为准。

## 用 GitHub Actions 发布

在 Actions 选择 **Build and release → Run workflow** 可按 Cargo.toml 的版本试打包，仅上传工作流产物。推送形如 `v1.2.3` 或 `1.2.3` 的正式版本标签才会发布到 GitHub Releases。标签决定安装包版本，建议同时更新 Cargo.toml 和 Cargo.lock。数字各段不能超过 65535。以未来版本为例，先提交变更，再执行以下命令。

```sh
git push origin main
git tag -a v0.1.3 -m "晴舟 v0.1.3"
git push origin v0.1.3
```

工作流并行构建 5 个安装包，检查 Windows 安装和卸载、Linux ELF 架构与启动版本。两个 Linux 交叉编译目标用 QEMU 执行单元测试和 `--version`，图形界面还需在对应设备上验证。全部通过后发布五个安装包和 SHA256SUMS。仅发布任务拥有仓库写入权限，无需配置天气 Key 或个人 GitHub 令牌。

## 构建与验证

### Linux

在 Debian 系桌面中使用当前 Rust stable。下面的命令会生成默认三主题版并打包到 `dist/linux/`。在其他系统上可只执行 Cargo 命令，直接运行 `target/release/qingzhou`。建议在目标发行版上编译，较旧的系统库可能不兼容预编译包。

```sh
sudo apt install build-essential pkg-config libssl-dev libxkbcommon-dev libwayland-dev libx11-dev libxkbcommon-x11-0 libvulkan1 libegl1 fonts-arphic-ukai fonts-noto-cjk fonts-liberation dpkg-dev
cargo test --release --locked
cargo build --release --locked
sh packaging/linux/build.sh
./target/release/qingzhou --verify-ui
```

双主题版可用 `cargo build --release --locked --no-default-features` 构建。截图验证需在图形环境中运行，使用演示数据，无需天气凭据。

### Windows

Windows x64 上使用 Rust stable MSVC 和 Visual Studio C++ Build Tools，运行以下 PowerShell 命令。

```powershell
cargo build --release --locked
cargo build --release --locked --no-default-features
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
.\target\release\qingzhou.exe --verify-ui
```

两条构建命令依次生成三主题版和双主题版，输出到同一个 target/release/qingzhou.exe，保留两版请在构建下一版前复制。最后一条使用演示状态，依次保存主界面、积雪、雨夜、设置、四季、松林山居、画境菜单、六个时段、雷雨、雪景、雨雾、多云、点击流星、换诗菜单、沉浸画面、秋日风力、特殊天气和风力菜单至 target/ui-0.png 到 ui-38.png 后退出。运行 `cargo run --release --locked --example wind` 可用相同的绘图代码在 target/wind 下导出 144 帧秋日风力对比图，按每秒 24 帧播放。可运行 `cargo run --release --locked --example light_grid` 将八张时光和天气截图汇总到 target/light-grid.png，整窗对比图保存为 target/themes.png。单元测试和截图无需 API Key。默认跳过外部诗词接口检查，可运行 `cargo test --release --locked live_poem -- --ignored` 请求一次写雪分类。另可手动执行 `cargo run --release --locked --example verify_weather` 检查本机账户，遵守刷新缓存，可能消耗请求额度，只打印预报数量和字段是否可用。加上 `-- --cache-only` 参数时仅检查本地天气缓存。

运行 `qingzhou.exe --verify-hd` 会在演示模式下开启 2560 × 1440 逻辑尺寸窗口，实际截图大小取决于显示缩放和窗口管理器。运行 `cargo run --release --locked --example hd_proof` 汇总高清截图和原尺寸局部细节。两个系统都可在截图命令后加 `--verify-dark` 输出暗色版本，使用单独的 dark 或 dark-hd 文件名前缀。

## 实现与素材

Rust + Iced 0.14 + tiny-skia + wgpu。src/dashboard.rs 绘制水墨界面，src/palette.rs 管理面板配色，src/poetry.rs 管理随机题诗，src/landscape.rs 按主题、时令和山水构图生成底景，src/lighting.rs 计算太阳时段和色彩，src/scene.rs 管理积雪和交互，src/scene.wgsl 负责云、雨雪、光照、落叶和波纹。src/weather.rs 管理和风天气及定位，src/store.rs 和 src/store/ 管理两个系统的加密存储。

两个版本均不嵌入背景底图，运行时也不调用图像生成服务。
