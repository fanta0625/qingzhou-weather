# 晴舟 · 使用与构建指南

一款用 Rust 绘制的横屏桌面天气应用，默认窗口 1100 × 694，使用系统中文字体和 wgpu 图形后端。运行时无需安装 Rust 或部署服务器。

## 下载安装

打开 [GitHub Releases](https://github.com/fanta0625/qingzhou-weather/releases/latest)，按系统和处理器架构选择安装包。新安装默认使用 Open-Meteo，首次启动会自动定位并请求天气。已有用户继续使用原来的数据源、城市和刷新间隔。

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
sudo apt install ./qingzhou_0.2.2_amd64.deb
qingzhou
```

本地运行 Linux 打包脚本还会生成便携压缩包，可以在具备运行库的桌面环境中解压运行。需要可用的 Vulkan 或 EGL/OpenGL 驱动、X11 或 Wayland、xkbcommon、CA 证书，以及文鼎 PL 楷体、Noto CJK 和 Liberation Serif 字体。Debian 系字体包为 `fonts-arphic-ukai fonts-noto-cjk fonts-liberation`。压缩包不内嵌字体、系统库或个人数据。

```sh
tar -xzf qingzhou-0.2.2-linux-amd64.tar.gz
./qingzhou-0.2.2-linux-amd64/qingzhou
```

下载发布页中的 SHA256SUMS 后，可在同一目录执行 `sha256sum -c --ignore-missing SHA256SUMS`。Windows 配置无法在 Linux 上直接解密。卸载 deb 可用 `sudo apt remove qingzhou`，若要同时删除个人数据，请先在应用中点「清除本地数据」。

## 画面与主题

「江南水乡」以矢量路径绘制街巷和石桥。「渲墨山水」使用内置的山水画，叠加随时间和天气变化的日月、云雾和水光。按空格可在预报界面和沉浸画面之间切换。

## 观天与画境

- 在「渲墨山水」中，右上角的亮色和暗色分别对应「素宣淡墨」与「青黛浓墨」。两套风格都随预报地点的日出日落调整光照。白天太阳从左向右移动，夜晚画面变暗，月亮按日落至日出的时间从左向右移动。月亮轨迹为艺术模拟。切换风格保留时段、季节和天气。
- 点击顶栏「孤山」可切到渲墨山水。改变实际预报地点，请点左上城市名或顶栏「设置」。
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
- Open-Meteo 提供日出和日落。[和风天气每日预报](https://dev.qweather.com/docs/api/weather/weather-daily-forecast/) 按经纬度和当地日期提供日出、日落、太阳正午和民用曙暮光时间。应用每隔约两秒按当地时钟更新光照，不需要为光照单独发起网络请求。天气实况仍按设置每 30 或 60 分钟刷新。
- 和风天气每日预报缓存 3 小时，跨天时重新请求。网络不可用时，优先选用缓存中匹配今天日期的天文数据。缺少日出或日落时对应时间显示「—」，动画以当地 06:00 或 18:00 近似，缺少正午时使用昼长中点。首次请求成功前使用演示时间表。
- 想立刻查看变化，可以在「画境」选择「晴」，再选日出、上午、正午、午后、黄昏或夜晚。时光与天气可以分别预览，右侧预报数据保持不变。点击画面下方「退出预览」恢复自动时间和实况天气。
- 两种模式中的预报配色都随天气和时段微调。晴夜有银河和流星，暗色模式的时辰曲线上方还可见北斗七星。多云时星光减弱，雨、雪、雾和雷雨时隐藏。
- 日月位置、月牙、星空、水面倒影和闪电是艺术化模拟。雷雨时会出现短暂闪光，雨雪和浓雾时隐藏日月。

## 首次使用

默认使用 [Open-Meteo](https://open-meteo.com/)，无需 Key，每小时自动刷新。免费接口[仅限非商业用途](https://open-meteo.com/en/terms)。天气取自[预报模型](https://open-meteo.com/en/docs)，空气质量取自 [CAMS](https://open-meteo.com/en/docs/air-quality-api)，显示美国 AQI。数据按 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) 使用，晴舟对天气代码、单位、显示精度和采样间隔做了转换。

在「设置」中可切换为手动城市，支持中文、拼音或按纬度在前的顺序输入坐标，例如 `36.19,113.12`。城市名称通过 [Open-Meteo 和 GeoNames](https://open-meteo.com/en/docs/geocoding-api) 查询，部分中文名称会再用拼音搜索。同名地点匹配不准时建议直接输入坐标。

### 可选的和风天气

1. 在[和风天气控制台](https://console.qweather.com/)的“设置”中复制专属 [API Host](https://dev.qweather.com/docs/configuration/api-host/)，例如 `xxxxxxxx.xy.qweatherapi.com`。翻到项目管理，找到 API KEY 类型的凭据。
2. 在晴舟右上角打开“设置”，选择“和风天气”，分别粘贴 Host 和 API Key。不要填写 JWT 私钥、凭据 ID 或项目 ID。
3. 选“自动定位”或“手动城市”，点“保存并更新”。同名地点取搜索首项，可输入更精确的区县或 Location ID。IP 定位受代理、运营商影响，出错时可改为手动。

“当地”显示按预报地点时区换算的系统时间，“观测”或“预报”显示数据对应的时间。自动刷新间隔可选 30 分钟或 1 小时。最小化时暂停动画和自动请求，恢复时检查是否需要刷新。更新失败保留已有缓存，并显示错误。没有成功记录时继续显示演示标识。

## 本地缓存与限额

切换到 Open-Meteo 会保留已保存的和风凭据，仅在切回和风天气后使用。切换数据源会清空天气缓存。清除本地数据会删除已保存的凭据和偏好，公开发行版会恢复 Open-Meteo 和自动定位。

- 重启时复用当前刷新周期内的实况。点击“刷新”或“保存并更新”会重新请求实况、逐小时、七日预报和空气质量，跳过本机自动限额。正在进行的请求不会重复发起。Open-Meteo 每次联网更新都会一并请求七日和逐小时预报，并单独请求空气质量。和风天气自动刷新时，逐小时预报和 AQI 缓存 1 小时，七日预报缓存 3 小时，按预报地点的日期在跨天时提前刷新。自动定位会随天气请求重新获取位置，手动城市的坐标缓存 24 小时。
- 自动请求按当前电脑的当前用户设置滚动限额，任意 1 小时最多 12 次，任意 24 小时最多 150 次。每次自动请求天气数据源前计 1 次，失败也占用本地额度。超过上限后保留已有缓存，稍后重试。其他设备、旧版应用及使用同一 Key 的其他程序不计入本机计数。
- 加密计数文件只保存请求时间戳。多窗口通过 refresh.lock 避免同时刷新。设置里的“清除本地数据”也会重置本机计数，不影响服务商账单。

## 互动

- 在「画境」中选「秋」→「上午」→「晴」，依次点「微风」「中等风」「强风」，观察落叶的翻转与漂移、枝头摇动和水面波纹。选「无风」或「大风」可以对比两端。春天有花瓣，夏夜可见萤火。
- 共有 27 种天气预设。可比较少云、多云和阴天，细雨、阵雨和暴雨，小雪、阵雪和暴雪，或试试冰雹、冻雨、雨夹雪、浓雾、霾、浮尘、扬沙、沙尘暴、酷热和严寒。各预设组合不同的光照、粒子、遮蔽和水面效果。降雪越强，积雪越快，雨夹雪会让积雪消融。
- 时光、天气和风力可以独立预览。预览只改变画面、配色和题诗，气温、风级和预报仍显示原始数据。点「恢复实况」或「退出预览」可同时退出这三项预览。主题和季节会保留，想让季节自动变化，请选「随月份」。
- 实况模式使用 Open-Meteo 或[和风天气实况](https://dev.qweather.com/docs/api/weather/weather-current/)数据。风速连续调节动画，风向影响横向漂移，阵风影响短时起伏。云量、降水强度、能见度影响云层、雨雪和远景。缺失字段按风级或天气类型估算。两次天气刷新之间由本地程序模拟动态变化，切换预览不会额外请求天气接口。
- 想看流星，可在「渲墨山水」里选「夜晚」和「晴」，等待流星自动划过。
- 点击或拖动河面产生涟漪。可点枝头，在江南水乡还可点灯笼。
- 选“大雪”，等几秒让底边出现积雪。点击雪层弹起雪花，水平拖动扫雪。回暖或下雨后逐渐融化。积雪是视觉模拟，关闭程序后重置。
- 空格切换沉浸模式，Esc 返回。雷雨预览含短暂闪光。

## 密钥、网络和缓存

- Linux 使用 AES-256-GCM 加密账户、天气、请求记录与画境偏好。默认数据目录为 `~/.local/share/qingzhou/`，密钥文件为 `~/.config/qingzhou/master.key`，分别遵循 `XDG_DATA_HOME`、`XDG_CONFIG_HOME`。应用子目录权限为 0700，文件为 0600，建议使用 Linux 原生文件系统。密钥保存在本机文件中，能读取整个用户目录的人也能解密。请勿将密钥和数据一起分享。设置中清除数据会一并删除密钥。
- 使用 Windows 当前用户范围的 [DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) 加密保存配置及缓存。文件在 `%LOCALAPPDATA%\Qingzhou\account.dpapi` 和 `forecast.dpapi`。在设置中可以清除这两个文件。复制 EXE 不会复制凭据。
- 仅通过 HTTPS 向校验过的专属域名发送 [X-QW-Api-Key 请求头](https://dev.qweather.com/docs/configuration/authentication/)，禁止重定向。Key 不进入请求 URL。保存时留空可沿用原 Key，更换域名需要重填。保存后才联网校验，输入错误请重新保存。
- 加密可以降低文件被直接复制后泄密的风险。同一用户下运行的程序仍可能解密，运行时内存和系统剪贴板也不受文件加密保护。请勿把 Key 发给他人。
- Windows 自动定位优先使用系统位置。系统位置不可用或精度不足时，以及在 Linux 上，会通过 [ipify](https://www.ipify.org/) 获取公网出口 IP，再尝试 [ipwho.is](https://ipwhois.io/documentation) 和 [IPinfo](https://ipinfo.io/)，这些服务可见出口 IP，不会收到和风凭据。若无法单独获取公网 IP，会尝试由定位服务识别请求来源。晴舟向所选天气服务发送保留两位小数的经纬度。手动城市模式跳过系统定位和 IP 查询。
- 和风天气 [城市搜索](https://dev.qweather.com/docs/api/geoapi/city-lookup/) 接收城市名称或经纬度，天气接口接收经纬度。数据来自 [实况](https://dev.qweather.com/docs/api/weather/weather-current/)、[小时预报](https://dev.qweather.com/docs/api/weather/weather-hourly-forecast/)、[七日预报](https://dev.qweather.com/docs/api/weather/weather-daily-forecast/) 和 [实时空气质量](https://dev.qweather.com/docs/api/air-quality/air-current/)。首次查询最多 5 次和风请求，仅更新实况用 1 次。调用费用以个人账号的计费方案为准。

## 用 GitHub Actions 发布

在 Actions 选择 **Build and release → Run workflow** 可按 Cargo.toml 的版本试打包，仅上传工作流产物。推送形如 `v1.2.3` 或 `1.2.3` 的正式版本标签才会发布到 GitHub Releases。标签决定安装包版本，建议同时更新 Cargo.toml 和 Cargo.lock。数字各段不能超过 65535。以本次发布为例，先提交变更，再执行以下命令。

```sh
git push origin main
git tag -a v0.2.2 -m "晴舟 v0.2.2"
git push origin v0.2.2
```

工作流并行构建 5 个安装包，检查 Windows 安装和卸载、Linux ELF 架构与启动版本。两个 Linux 交叉编译目标用 QEMU 执行单元测试和 `--version`，图形界面还需在对应设备上验证。全部通过后发布五个安装包和 SHA256SUMS。仅发布任务拥有仓库写入权限，无需配置天气 Key 或个人 GitHub 令牌。

## 构建与验证

### Linux

在 Debian 系桌面中使用当前 Rust stable。下面的命令会生成晴舟并打包到 `dist/linux/`。在其他系统上可只执行 Cargo 命令，直接运行 `target/release/qingzhou`。建议在目标发行版上编译，较旧的系统库可能不兼容预编译包。

```sh
sudo apt install build-essential pkg-config libssl-dev libxkbcommon-dev libwayland-dev libx11-dev libxkbcommon-x11-0 libvulkan1 libegl1 fonts-arphic-ukai fonts-noto-cjk fonts-liberation dpkg-dev
cargo test --release --locked
cargo build --release --locked
sh packaging/linux/build.sh
./target/release/qingzhou --verify-ui
```

截图验证需在图形环境中运行，使用演示数据，无需天气凭据。

### Windows

Windows x64 上使用 Rust stable MSVC 和 Visual Studio C++ Build Tools，运行以下 PowerShell 命令。

```powershell
cargo build --release --locked

cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
.\target\release\qingzhou.exe --verify-ui
```

Windows 打包时可运行 `./packaging/windows/build.ps1 -Arch x64 -BundleCurrentAccount`，从当前用户已保存的配置读取 Host 和 Key。默认仍使用 Open-Meteo，切换到和风天气时可使用内置凭据。仅凭据随程序分发，个人城市和缓存不会打包。内置 Key 可从客户端与构建缓存中提取，所有使用该 Key 的请求共享服务商额度和限流。普通构建不读取本机账户。

构建结果位于 `target/release/qingzhou.exe`。使用 `--verify-ui` 导出界面截图，使用 `--verify-sumi` 导出渲墨山水截图，可附加 `--verify-dark` 查看暗色效果。截图保存在 target 目录中，使用演示数据，无需 API Key。

运行 `cargo run --release --locked --example wind` 可用相同的绘图代码在 target/wind 下导出 144 帧秋日风力对比图，按每秒 24 帧播放。可运行 `cargo run --release --locked --example light_grid` 将八张时光和天气截图汇总到 target/light-grid.png，整窗对比图保存为 target/themes.png。单元测试和截图无需 API Key。默认跳过外部诗词接口检查，可运行 `cargo test --release --locked live_poem -- --ignored` 请求一次写雪分类。另可手动执行 `cargo run --release --locked --example verify_weather` 检查本机账户，遵守刷新缓存，可能消耗请求额度，只打印预报数量和字段是否可用。加上 `-- --cache-only` 参数时仅检查本地天气缓存。

运行 `qingzhou.exe --verify-hd` 会在演示模式下开启 2560 × 1440 逻辑尺寸窗口，实际截图大小取决于显示缩放和窗口管理器。运行 `cargo run --release --locked --example hd_proof` 汇总高清截图和原尺寸局部细节。两个系统都可在截图命令后加 `--verify-dark` 输出暗色版本，使用单独的 dark 或 dark-hd 文件名前缀。

## 实现与素材

Rust + Iced 0.14 + tiny-skia + wgpu。src/dashboard.rs 绘制水墨界面，src/palette.rs 管理面板配色，src/poetry.rs 管理随机题诗，src/landscape.rs 按主题、时令和山水构图生成底景，src/lighting.rs 计算太阳时段和色彩，src/scene.rs 管理积雪和交互，src/scene.wgsl 负责云、雨雪、光照、落叶和波纹。src/weather.rs 管理和风天气及定位，src/open_meteo.rs 接入 Open-Meteo，src/store.rs 和 src/store/ 管理两个系统的加密存储。

渲墨山水底图 assets/sumi.png 由 AI 辅助生成，编译时嵌入应用。运行时无需调用图像生成服务。

## 系统托盘

Windows 通知区域和支持 StatusNotifierItem 的 Linux 桌面会显示晴舟图标。悬停可查看城市、天气、气温、今日温度范围和观测时间。数据源提供时还会显示体感、湿度和风力。提示取自主窗口共用的实况数据，预览和悬停都不会发起请求。

- 单击图标显示或隐藏窗口。部分 Linux 面板会直接打开菜单，可选择「打开晴舟」。提示的排版和可见性由桌面面板决定。
- 右键菜单可刷新天气、进入设置，在天气、温度数字和晴舟图标间切换。晴天图标按当地日出日落切换日月。
- 默认关闭窗口后保留托盘，停止窗口动画，继续按设置自动刷新。取消「关闭时最小化到托盘」可恢复关闭即退出。要完全退出请选「退出晴舟」。
- 「登录时自动启动」默认关闭。开启后登录时以 `--tray` 模式启动。没有可用托盘时会显示主窗口，关闭窗口即可退出。
