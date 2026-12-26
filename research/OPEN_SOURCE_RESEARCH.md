# CursorPets 开源项目调研与技术选型报告 v0.1

**截至：2026-12-26（北京时间）｜阶段 P0｜建议待审查**  
范围：指定3个 + 自主检索5个，共8个公开候选。仅调研、源码核验与受限技术验证；未选择最终架构、未实现商品。

## 1. 总结和推荐

**优先：路线 B（复用经过授权审查的通用模块、自建原创核心），并保留路线 C 作为技术对照。** 目前没有一项候选同时通过完整代码及资产合规、依赖审计、真实桌面交互、混合 DPI、性能及安装测试。因此不建议立刻整仓 fork 商业化。

- **enorsona/cat-cursor**：从静态结构看最贴合“鼠标宠物引擎”；独立 core/render/app、Windows回退、外置精灵表，值得下一阶段优先构建测试。MIT 代码；其内建造型和动作参照特定第三方作品，必须在商用版本隔离并原创替换，不使用原角色/动作编排。
- **PawCursor**：本机唯一有编译和内部自测实证的候选。Windows 纯 C#，不用额外 SDK。可研究透明窗口、输入、运动、测试方法；需要避免全球系统指针替换、截图隐身和紧耦合猫模型作为正式架构。不使用未核实音频/图标。
- **DeskBuddy**：多角色数据包、WPF/分层测试和 installer 能力突出；12份角色配置静态校验均通过。MIT，生成脚本支持作者自绘主张；依赖审计和真实交互尚未完成。鼠标追随不是所有角色的核心，点击本体与拖拽功能不等价于全穿透。
- **Neko**：历史项目与跨平台功能可作低复杂度参考。BSD 2 代码，原始素材和声音不清楚，不整仓复用。
- 其余4个：未找到明确项目代码许可，**商业底座否决**。只做功能/公开目录的研究，不复制或执行。

## 2. 证据和合规判定方法

证据顺序：固定提交下 LICENSE、真实源码/依赖/构建配置、仓库树和 API 的 commit/release/issue；README 只作项目主张；本机实际运行以本地日志为准。星数和推进时间为查询时快照，不代表质量；搜索页面缓存可能对应旧版，不覆盖固定提交 API 结果。本文未引入上游宣传图片、声音或可执行程序。所有第三方依赖的传递许可证/已知漏洞、资产逐文件权属、安装包签名均尚未完成核验；未发现不等于不存在风险。

MIT：许可证允许使用、修改、分发、销售，需保留版权与许可声明；BSD 2-Clause：源码再分发保留版权、条件及免责声明，二进制分发在附带文档中复制这些内容。根许可证不能当然证明外部资源有权授权，也不当然授予商标权；无明确代码许可证禁止作为商业底座。参见 GitHub [Licensing a repository](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository)。这是工程合规筛查，正式发行前需重新验证并形成授权档案。

门槛（独立于技术分数）：
- G0：代码许可证明确且允许商业目标。
- G1：每项拟采用资产原创、可商用或独立替换；归档来源/许可/作者/日期。授权不清时弃用，不把未经许可的素材放入商业产品。
- G2：所有运行及构建依赖（包括原生库、更新器、字体）许可证、版本、漏洞、脚本经过审查。
- G3：真实桌面测试及安装/卸载通过。任何未满足门槛都不得批准直接开发底座。

## 3. 候选概览（GitHub API 快照，固定提交可展开）

| 项目 | 项目代码许可 | 活跃度/发布 | 定位 | 资格 |
|---|---|---|---|---|
| miniongk/PawCursor | MIT（已读） | 126 stars；2026-12-26 push；v1.5.5 Windows ZIP | Windows 原生 C#实时 3D | **仅候选代码**；素材替换、真实测试/安全复核 |
| enorsona/cat-cursor | MIT（已读） | 19 stars；2026-12-25 push；v0.3.1三平台归档 | Rust核心/渲染/平台分层 | **仅候选代码**；内置角色/动作隔离，依赖审计 |
| brocketdesign/cat-cursor | 未见项目级许可 | 507 stars；2026-12-26 push；v1.4 Win/Mac ZIP | Swift macOS + C# Windows 版本 | **否决**；许可不明 |
| crgimenes/neko | BSD-2-Clause（已读） | 667 stars；2026-12-15 push；v0.1.46 | Go/Ebitengine 2D | **仅候选代码**；历史精灵/音频不明 |
| coldhighsun/DeskBuddy | MIT（已读） | 3 stars；2026-12-15 push；v0.3.0 ZIP与Setup | C# WPF多角色、数据包 | **候选代码**；生成脚本证据较充分，依赖/交互复核 |
| iiviie/cursor-pets | 未见项目级许可 | 9 stars；2026-07-07 push/v0.1.0 | Rust+Tauri精灵表 | **否决**；issue #1 求补许可且资产授权链不全 |
| SixOfFive/DesktopPet | 未见项目级许可 | 2 stars；2026-06-15 push；v1.2.0 Setup | C# WinForms+OpenGL 3D | **否决**；部分 Kenney CC0 不覆盖代码 |
| ccyrene/clawd | 未见项目级许可 | 5 stars；2026-04-29 push；本次未查 release API（README指向他人仓库） | Rust+Tauri桌宠 | **否决**；代码许可与第三方IP、文件操作风险 |

日期来自仓库 API 的 UTC 时间，表只显示日期；详细 UTC 时间、提交和 release/issue 见 REPOSITORY_EVIDENCE.json。已读许可证版权主体：PawCursor/miniongk、enorsona/aria、Neko/Cesar Gimenes、DeskBuddy/coldhighsun。

## 4. 逐项技术审查

### 4.1 PawCursor — 指定候选 1，Windows 实测基准

**固定提交**：[732d06b](https://github.com/miniongk/PawCursor/tree/732d06bd1ab06cae18d788e6256cc876e9ce3dd5)。  
源码入口：[build.ps1](https://github.com/miniongk/PawCursor/blob/732d06bd1ab06cae18d788e6256cc876e9ce3dd5/build.ps1)；[Desktop.cs](https://github.com/miniongk/PawCursor/blob/732d06bd1ab06cae18d788e6256cc876e9ce3dd5/src/Desktop.cs)；[Kitten.cs](https://github.com/miniongk/PawCursor/blob/732d06bd1ab06cae18d788e6256cc876e9ce3dd5/src/Kitten.cs)；[MotionChecks.cs](https://github.com/miniongk/PawCursor/blob/732d06bd1ab06cae18d788e6256cc876e9ce3dd5/src/MotionChecks.cs)；[MIT](https://github.com/miniongk/PawCursor/blob/732d06bd1ab06cae18d788e6256cc876e9ce3dd5/LICENSE)。

- **代码与资产**：【源码】MIT；17个 C#，几何、花色、关节和动作在程序中生成；项目说明灵感来自商业猫咪鼠标产品。11个 WAV、cat.ico、宣传图存在但未找到单独权属清单，不能默认商用。内部测试用自生成静音 WAV、无上游图标。原创商品不用上游模型外观、现成动作编排或品牌。
- **Windows 支持/架构**：【源码】纯 C# .NET Framework 4.8 目标、WinForms、GDI 层叠窗口；自己实现实时几何投影/表面、动作和毛色，非 Sprite 帧序列为主。build.ps1 调用系统 Framework64 csc，不依赖 NuGet。
- **鼠标输入**：【源码】GetCursorInfo（指针位置与状态），GetAsyncKeyState（按钮边沿、按键/音量），RegisterRawInputDevices、GetRawInputData读取滚轮，10ms Timer；不使用需要额外权限的第三方监听工具。控制台快捷键及托盘。
- **透明/穿透**：【源码】WS_EX_LAYERED、WS_EX_TRANSPARENT、WS_EX_TOOLWINDOW 与 WS_EX_NOACTIVATE，UpdateLayeredWindow每像素 alpha；默认指针分离，但有可选 SetSystemCursor 和恢复逻辑；正式产品移除该路径。SetWindowDisplayAffinity 默认隐身截图，应由需求明确决定。
- **动画切换与角色**：【源码】Kitten、Movement/Pursuit/Gestures/Posture/Footwork；16核心动作，Coat 等固定12套猫花色，音效由状态触发。换皮颜色较易；制作完全不同宠物（守宫、兔子等）须重做几何、骨骼、步态/状态约束，预判扩展成本高。
- **多屏/HiDPI**：【源码】SetProcessDpiAwarenessContext、MonitorFromPoint、GetDpiForMonitor 以及 Screen.FromPoint；模拟比例通过，真实混合屏幕未验证。
- **维护/缺陷**：v1.5.5 近期频繁发布；[issue #1](https://github.com/miniongk/PawCursor/issues/1) 曾反馈快速鼠标跟不上，已关闭不代表当前实测无问题；[issue #5](https://github.com/miniongk/PawCursor/issues/5) 请求 macOS，代码强 Windows 绑定。
- **构建打包**：【实测】源码校验18/18（含许可），本机编译退出0；本地测试版 --test 完成自测并退出0，见 TEST_REPORT。上游发布 ZIP、未证明有独立安装器；安装器仍需另做。
- **依赖/安全**：框架/GDI/Win32+unsafe 内存像素写入；用户配置、主题注册表读取、可选更换系统指针、全局热键、截图排除。禁用相关副作用、审视 GDI释放、后台CPU，真实办公不干扰待测。测试模式不写设置。
- **判定**：代码有明确许可；完整资产/常规交互未通过门槛，整仓商用否决；可作为验证基准和经审查的通用窗口、输入、运动算法参考/可复用候选。

### 4.2 enorsona/cat-cursor — 指定候选 2，最贴合跨平台引擎设计

**固定提交**：[c3e4c67](https://github.com/enorsona/cat-cursor/tree/c3e4c6759dcd7420687b3212dd2702836f7bf321)。  
证据：[Cargo.toml](https://github.com/enorsona/cat-cursor/blob/c3e4c6759dcd7420687b3212dd2702836f7bf321/Cargo.toml)、[平台入口](https://github.com/enorsona/cat-cursor/blob/c3e4c6759dcd7420687b3212dd2702836f7bf321/crates/cat-app/src/platform/win_mac.rs)、[layered.rs](https://github.com/enorsona/cat-cursor/blob/c3e4c6759dcd7420687b3212dd2702836f7bf321/crates/cat-app/src/platform/win_mac/layered.rs)、[sprite.rs](https://github.com/enorsona/cat-cursor/blob/c3e4c6759dcd7420687b3212dd2702836f7bf321/crates/cat-core/src/sprite.rs)、[配置](https://github.com/enorsona/cat-cursor/blob/c3e4c6759dcd7420687b3212dd2702836f7bf321/config.example.toml)。

- **许可/资产**：【源码】MIT；固定树无独立 PNG/WAV 角色资产，程序生成内置猫图，README 明示动作灵感来自特定第三方16动画。未声称第三方授权；保守起见隔离所有内建造型及具体动作序列，原创替换；无音频文件，不等于可商用其声音/素材（未找到声音资源）。
- **架构/支持**：Rust 2024 workspace，cat-core（行为/物理、控制器、精灵表）、cat-render（wgpu、tiny-skia软件回退、3D/程序绘制）、cat-app（平台/配置/托盘）；release三平台含 Windows x64，非 Windows 各版本实测。
- **输入**：【源码】Windows rdev 全局鼠标监听及 GetCursorPos补采样，GetAsyncKeyState查询 Ctrl；macOS AppKit global monitor；Hyprland IPC/evdev。权限必要性、鼠标数据最小化、沙箱/UAC兼容待验。
- **透明/穿透**：【源码】winit透明置顶窗口、set_cursor_hittest(false)，Windows扩展样式 LAYERED/TRANSPARENT/NOACTIVATE；GPU透明交换链失败则新建 layered window、UpdateLayeredWindow软件位图。对核显/独显组合有特殊选择逻辑。正常指针保留；可选 dot 属视觉提示。
- **动画/角色**：【源码】controller.rs 状态机、按键队列与摇动检测，sprite.rs 解析元数据并按动作/方向取帧；config 支持外置 PNG+TOML/JSON，单独缩放，缺少若干状态可回退 idle。较适合未来原创角色；未实测新增角色流程/限制。
- **屏幕/DPI**：【源码】ScaleFactorChanged，Windows透明回退；macOS monitor 移动。真实混合 DPI/多屏未验。已关闭 [#1 双显卡黑屏](https://github.com/enorsona/cat-cursor/issues/1)、[#2 黑/白底遮挡](https://github.com/enorsona/cat-cursor/issues/2)、[#4 副屏跟随](https://github.com/enorsona/cat-cursor/issues/4)，不能假设完全修好；开放 [PR #3](https://github.com/enorsona/cat-cursor/pull/3) 涉及首帧前透明。
- **构建**：Cargo workspace、Cargo.lock；声明 cargo test --workspace、cargo build --release；v0.3.1 Windows ZIP 和 SHA256SUMS 存在。未实测，当前本机 Rust/Cargo 不存在，MSVC linker、包下载、真正 NSIS/MSI 方案尚待验证。
- **依赖/风险**：wgpu24、winit0.30、rdev0.5、windows-sys0.61、tray-icon0.29、tiny-skia0.12、image0.25、serde等；还含各平台依赖。build.rs/传递依赖/许可证及漏洞需完整清单审计；GPU回退的驱动/资源占用风险突出。
- **判定**：允许商用的通用代码候选（不是整体合规结论），优先下一轮实测并判断模块复用粒度。

### 4.3 brocketdesign/cat-cursor — 指定候选 3，代码许可否决

**固定提交**：[3204369](https://github.com/brocketdesign/cat-cursor/tree/320436985a25f86e9e4518ab54f4dce4d7f83117)。  
证据：[README](https://github.com/brocketdesign/cat-cursor/blob/320436985a25f86e9e4518ab54f4dce4d7f83117/README.md)、[Windows csproj](https://github.com/brocketdesign/cat-cursor/blob/320436985a25f86e9e4518ab54f4dce4d7f83117/windows/CatCursor.csproj)、[Overlay.cs](https://github.com/brocketdesign/cat-cursor/blob/320436985a25f86e9e4518ab54f4dce4d7f83117/windows/Overlay.cs)、[Native.cs](https://github.com/brocketdesign/cat-cursor/blob/320436985a25f86e9e4518ab54f4dce4d7f83117/windows/Native.cs)。

- **修正初查**：旧公开页面标题偏 macOS；固定提交已加入 Windows/、Windows CI 和 Windows ZIP，README 明说 Win10/11版本新、测试较少。因此不能误判为仅 macOS。
- **许可**：【事实】GitHub API license=null，完整树无项目级 LICENSE，README 宣称代码和绘制从零制作但未给予明确商用权利；Sounds 资源来源未核实。公开可浏览不等于可商用、可修改。
- **技术**：【源码】macOS Swift/AppKit，Windows C# .NET Framework 4.8 SDK、WinForms/WPF、HLSL（无额外 NuGet 包声明）；Windows GetCursorPos/GetAsyncKeyState、RawInput；layered bitmap UpdateLayeredWindow，设置位置与 DPI 缩放。Native.cs 有 SetSystemCursor/SystemParametersInfo，指针替换与本项目分离原则冲突。Follower/Pose/Rig/Style及模型设置，程序化形体可调色；不同角色的编辑难度不明。
- **多屏/DPI**：Native.Scale、MonitorFromPoint/工作区域；实际未验。
- **缺陷**：Windows [#18 动画后追随严重掉帧](https://github.com/brocketdesign/cat-cursor/issues/18)、[#20 选择 Emoji 崩溃](https://github.com/brocketdesign/cat-cursor/issues/20) 为开放报告，不代表所有机器。维护活跃，但较新 Windows 分支。
- **构建/安全**：Windows GitHub Actions dotnet build、测试；v1.4 双平台 ZIP。未运行，许可否决；系统指针修改、P/Invoke、声音素材风险。不复制其设计、编辑器及实现。
- **判定**：只作公开功能调查，不采用代码/美术/声音，不执行预编译程序。

### 4.4 crgimenes/neko — 自主发现，成熟度指标突出

**固定提交**：[e3d790f](https://github.com/crgimenes/neko/tree/e3d790ff53658e162d18b7ad0e91f20a72bc31a0)。  
证据：[LICENSE](https://github.com/crgimenes/neko/blob/e3d790ff53658e162d18b7ad0e91f20a72bc31a0/LICENSE)、[main.go](https://github.com/crgimenes/neko/blob/e3d790ff53658e162d18b7ad0e91f20a72bc31a0/cmd/neko/main.go)、[go.mod](https://github.com/crgimenes/neko/blob/e3d790ff53658e162d18b7ad0e91f20a72bc31a0/go.mod)、[Makefile](https://github.com/crgimenes/neko/blob/e3d790ff53658e162d18b7ad0e91f20a72bc31a0/Makefile)。
- **许可**：BSD-2-Clause代码已核验。README说明复用历史 Neko 精灵和声音，未证明独立权属；[issue #16](https://github.com/crgimenes/neko/issues/16) 明确提出寻找免版税声音。go:embed assets/neko.png 和 assets/*.wav，不允许直接打包含旧素材作为商品。
- **架构/输入**：Go、Ebitengine 2D；CursorPositionF、窗口坐标同步，移动窗口，SetWindowFloating、可设置 MousePassthrough，默认关闭（需显式配置）；简单移动/抓挠/清洁/睡觉时间状态。50 TPS声明，非实测帧率。
- **角色**：8×4、32px单元格、按固定帧表映射，可外部 sprite sheet；结构简单，但新增动作需改映射；[issue #23](https://github.com/crgimenes/neko/issues/23) 申请多猫、[#6](https://github.com/crgimenes/neko/issues/6) 更多动画。多个角色包/丰富点击手势扩展成本中等。
- **多屏/DPI**：源码 syncMonitor/窗口定位，实际混合 DPI与跨屏未验证。Win、mac、Linux releases；Windows AMD64 和 ARM64；无独立 installer证据。
- **依赖/风险**：Go 1.27.5（go.mod 当前约束）；Ebitengine2.10.7、Filo0.1.6、有音频/native间接依赖。配置脚本执行能力、嵌入资源、依赖许可证/漏洞待查；当前本机无 Go 未构建。
- **判定**：仅可评估独立、审查后的 BSD 通用代码，不采用历史形象/声音。可作低复杂度方案的对照。

### 4.5 coldhighsun/DeskBuddy — 自主发现，角色配置与维护架构参考

**固定提交**：[8a2cc72](https://github.com/coldhighsun/DeskBuddy/tree/8a2cc727f447eaad77f852dea63353dec2d57185)。  
证据：[LICENSE](https://github.com/coldhighsun/DeskBuddy/blob/8a2cc727f447eaad77f852dea63353dec2d57185/LICENSE)、[角色配置](https://github.com/coldhighsun/DeskBuddy/blob/8a2cc727f447eaad77f852dea63353dec2d57185/pets/cat/manifest.json)、[原创生成脚本](https://github.com/coldhighsun/DeskBuddy/blob/8a2cc727f447eaad77f852dea63353dec2d57185/tools/GenerateCatPet.ps1)、[WindowStyleHelper](https://github.com/coldhighsun/DeskBuddy/blob/8a2cc727f447eaad77f852dea63353dec2d57185/src/DeskBuddy.App/Interop/WindowStyleHelper.cs)、[包版本](https://github.com/coldhighsun/DeskBuddy/blob/8a2cc727f447eaad77f852dea63353dec2d57185/Directory.Packages.props)。

- **许可/资产**：MIT代码；README称12角色自绘矢量，GenerateCatPet.ps1实际有程序化姿态绘制且声明无第三方美术，PetVectorDrawing 等生成图集有源码证据；图标、全部角色、字体和其他资源还需逐项复核，商用仍只采用原创素材。
- **架构/Windows**：.NET 11 WPF、Domain/Application/Infrastructure/App分层，CI build/test/installer；README宣称1881个单元测试（非本次运行）。可用性偏办公桌面伴侣，不等同鼠标追逐引擎。目录与测试文件多，静态维护基础好，但用户规模低。
- **输入/窗口**：【源码】MonitorHelper.GetCursorPositionPixels 调 GetCursorPos，拖拽使用鼠标事件和设备像素坐标；WPF透明置顶与 WindowStyleHelper 无激活窗口、HTTRANSPARENT 命中测试策略。宠物可交互拖拽，因此全区域持续穿透未证实，与需求有差距。可能需重新定义“宠物不影响正常办公”。
- **动画/扩展**：/pets/角色目录、atlas.png、manifest.json 列出状态、帧和 FPS，缺失状态有回退（README主张）。【静态实证】12个配置 JSON结构校验通过，状态数11–31、帧尺寸64、单元格256、每行10列；角色配置不改源代码的设计很贴近目标，尚未实际新增/加载。
- **多屏/DPI**：Win32 monitor函数、GetDpiForMonitor、app.manifest PerMonitorV2、WM_DPICHANGED处理；实际多屏未测。
- **维护及缺陷**：近期 NuGet 依赖更新（#58/#59），fix #51/#52/#53涉及动作画面问题；未见开放issue不等于无缺陷。v0.3.0包含Setup/portable。README与global.json明确.NET11 SDK。
- **构建/安全**：dotnet build/test、Inno Setup7安装脚本，入口明晰。当前 SDK未发现，NuGet/签名/installer未实测。依赖 CommunityToolkit.Mvvm、GitHubReleaseUpdater、H.NotifyIcon.Wpf、Microsoft.Extensions.Hosting、Serilog等（中央版本文件）；读取前台应用/进程、自动更新功能影响隐私/离线，必须审计并移除不需要的传感器和网络能力。
- **判定**：候选代码及角色数据模型方向，优先测试其角色包与兼容性，但不是直接认定底座。

### 4.6 iiviie/cursor-pets — 自主发现，架构匹配但许可否决

**固定提交**：[2015d89](https://github.com/iiviie/cursor-pets/tree/2015d8913b858825527052cfba6100dee2a833f6)。证据：[Cargo.toml](https://github.com/iiviie/cursor-pets/blob/2015d8913b858825527052cfba6100dee2a833f6/src-tauri/Cargo.toml)、[lib.rs](https://github.com/iiviie/cursor-pets/blob/2015d8913b858825527052cfba6100dee2a833f6/src-tauri/src/lib.rs)、[pet.js](https://github.com/iiviie/cursor-pets/blob/2015d8913b858825527052cfba6100dee2a833f6/src/pet.js)、[issue #1](https://github.com/iiviie/cursor-pets/issues/1)。
- 代码未找到 LICENSE，Cargo未声明许可；#1直接询问增加许可。README明确精灵来自 oneko 及相关项目，权属链不清。直接商业底座否决。
- Rust+Tauri2、静态HTML/CSS/JS，device_query全局位置查询，Hyprland IPC；全屏透明点击穿透、不抢焦点，CSS transform+背景精灵表；有 idle/sleep、角色自定义 PNG+JSON manifest（含路径/尺寸检查）；设置窗口按需创建。
- README称 Windows 已构建仍需实际测试，跨屏/HiDPI坐标和 WebView合成未验证。release含MSI/NSIS；未执行；依赖插件 autostart/updater、网络更新与文件导入风险。未确认 DPI完整实现与实际性能；仅研究功能概念，禁止采用具体代码或精灵资源。

### 4.7 SixOfFive/DesktopPet — 自主发现，3D 与 CC0 部分素材但代码许可否决

**固定提交**：[4eeb333](https://github.com/SixOfFive/DesktopPet/tree/4eeb333e1866f52163af1ea2f9c02d499141ddce)。证据：[csproj](https://github.com/SixOfFive/DesktopPet/blob/4eeb333e1866f52163af1ea2f9c02d499141ddce/Neko.csproj)、[LayeredPetForm.cs](https://github.com/SixOfFive/DesktopPet/blob/4eeb333e1866f52163af1ea2f9c02d499141ddce/LayeredPetForm.cs)、[README](https://github.com/SixOfFive/DesktopPet/blob/4eeb333e1866f52163af1ea2f9c02d499141ddce/README.md)。
- 两组 Kenney 资源目录内 License.txt 写明 CC0，允许商业使用；但根代码没有明确许可，README称代码见repo license而当前树不存在，其他衍生素材亦未核全，因此库代码否决。
- Windows .NET9 WinForms/Silk.NET OpenGL/SharpGLTF，FBO→读回→premultiplied alpha→UpdateLayeredWindow，扩展样式透明/不激活。Pet.cs/WindowWalker状态，模型GLB与纹理；鼠标追随、睡觉、球和窗口攀爬；正常鼠标应分离但具体输入监听未深审。多屏Screen.AllScreens区域、PerMonitorV2声明；混合 DPI和物理帧率未验证。
- v1.2.0 Inno installer、self-contained publish，glfw3.dll需携带；未构建、未启动。GPU读回、原生DLL、包许可与不同显卡是风险，未见开放 issue 不代表无问题。仅将独立 CC0 素材的授权方式作为参考；正式作品坚持原创。

### 4.8 ccyrene/clawd — 自主发现，隐私/素材/文件操作风险较高

**固定提交**：[fea00f0](https://github.com/ccyrene/clawd/tree/fea00f0126d2aded71ec8916966c51a5cd3c22bf)。证据：[Cargo.toml](https://github.com/ccyrene/clawd/blob/fea00f0126d2aded71ec8916966c51a5cd3c22bf/src-tauri/Cargo.toml)、[file_eater.rs](https://github.com/ccyrene/clawd/blob/fea00f0126d2aded71ec8916966c51a5cd3c22bf/src-tauri/src/file_eater.rs)、[http_api.rs](https://github.com/ccyrene/clawd/blob/fea00f0126d2aded71ec8916966c51a5cd3c22bf/src-tauri/src/http_api.rs)。
- API无许可证，Cargo license为空。树含大量第三方游戏相关命名 WebM宠物资源，未证明商用权利；README有手绘 SVG 声明，但不能覆盖全部。许可否决。
- Rust+Tauri2.10、Win32窗口跟踪、状态事件/HTTP API、SVG/WebM角色包，置顶透明窗口、点击/拖拽、靠近鼠标时眼睛跟随（不是所需全局鼠标追逐）。README宣称混合 DPI，具体穿透和输入机制未深审、未验。
- README给 Windows10/11、Rust/MSVC/WebView2及 Tauri NSIS/MSI 构建；依赖 trash、axum、tokio等。文件投放移入回收站、HTTP接口、Claude插件是本项目不需的额外能力，存在误操作与授权/端口暴露风险。不运行或复用；维护与上游fork关系需分清。

## 5. 评分与筛选

权重由用户给定：动画与交互25、Windows兼容稳定20、扩展20、可维护15、功能10、CPU/内存10。  
评分方法：静态预测每项0–5（0=无证据/方向不符；1=弱；2=可行但缺关键能力；3=基本匹配；4=结构较强；5=已有清晰扩展/验证结构）。分项贡献 = 等级÷5×权重。没有统一真实性能测试，CPU/内存项均留空（即未知10分），而非赋0或假测值。动画/稳定分也只是静态设计预判，不代表实际流畅度或兼容性。PawCursor内部测试增加可信度但不替代真实使用。

| 候选 | 动画25（等级） | Windows20 | 扩展20 | 维护15 | 功能10 | CPU10 | 静态小计/90 | 理论区间/100 | 商业准入 |
|---|---:|---:|---:|---:|---:|---|---:|---:|---|
| enorsona | 4 | 3 | 4 | 4 | 4 | 未验证 | 68 | 68–78 | 仅候选模块；待清权 |
| DeskBuddy | 3 | 3 | 5 | 4 | 3 | 未验证 | 65 | 65–75 | 仅候选代码；待审查 |
| iiviie | 3 | 3 | 5 | 3 | 3 | 未验证 | 62 | 62–72 | **否决** |
| PawCursor | 4 | 4 | 2 | 3 | 4 | 未验证 | 61 | 61–71 | 仅候选代码；待清权 |
| brocketdesign | 4 | 3 | 3 | 3 | 4 | 未验证 | 61 | 61–71 | **否决** |
| Neko | 3 | 3 | 4 | 3 | 3 | 未验证 | 58 | 58–68 | 仅候选代码；待清权 |
| SixOfFive | 3 | 3 | 3 | 3 | 3 | 未验证 | 54 | 54–64 | **否决** |
| Clawd | 2 | 3 | 4 | 3 | 3 | 未验证 | 53 | 53–63 | **否决** |

等级例如 enorsona：4/5×25+3/5×20+4/5×20+4/5×15+4/5×10=68；加未知的0–10仅得条件区间，**不是统计置信区间，也不是最终得分或实际排名**。即使 iiviie 技术分较高，许可仍一票否决。所有通过代码许可门的项目都尚未通过G1–G3。

评分原因：enorsona 分层、透明回退与外置精灵表优；但新近 Win 透明问题，实际待验。DeskBuddy 角色数据包、CI和测试架构优；非专用追鼠且宠物交互可拦截。PawCursor 原生 Windows、回归已运行；对猫几何耦合导致异形角色扩展低分。Neko 简洁成熟，动作表固定、默认不穿透。后4项仅解释技术为何值得研究，不可作为胜出者。

### 后续最终评分要求
统一真实环境、每个指标0–5按明示标准赋分；动画指标实测交互延迟、画面流畅性和动作优先级；Windows验证多屏DPI、焦点/输入、长稳；扩展用同一原创2角色验证耗时；维护看测试、耦合、分层、安全审计；功能逐条验收；CPU/内存统一采样。最终只有许可门槛与安全/测试门槛通过的方案参与排序。

## 6. 技术路线比较

| 路线 | 优点 | 缺点/风险 | 本阶段结论 |
|---|---|---|---|
| A 整体二次开发合规开源项目 | 原型更快、现成动作/窗口/设置 | 源资产/动画权属与依赖风险；产品对原项目成型设计依赖；异形角色扩展可能重构；上游变更 | 暂不推荐立即确定。若未来找到角色可替换、授权全清、有实测的底座再评估 |
| B 复用合规通用模块，自建原创核心 | 避免底层重复工作；资产、UI与动作完全自主；角色包可统一，多平台边界明确 | 需审查并隔离模块和依赖；平台接口、事件调度、状态/渲染整合仍要开发 | **推荐作为下一阶段优先试验**（未批准、非最终架构）；优先分析 enorsona 分层、Paw 通用窗口/输入、DeskBuddy 数据包理念。相同功能但独立美术及交互设计 |
| C 独立核心引擎 | 最清晰的控制权、依赖/版权可控；可以按最小功能优化 | 鼠标输入、透明渲染、混合DPI、动画调度、安装都需从零验证；初期成本更高 | 同时保留最小技术验证对照；若 B 可复用模块审查失败或整合成本高，转 C |

**不决定语言**：Windows native C# 是当前最易复现实验；Rust 分层可跨平台，WPF/现代.NET角色配置成熟示例；Go轻量2D可比较。选择需基于安全、实测性能、维护能力和原创扩展成本，而非本机恰好有 csc。

下一阶段 P0.1（待审批）建议选 enorsona/DeskBuddy 两项本地构建与真桌面测试，再与 PawCursor真实模式（原创测试资源+隔离配置、移除指针替换/非必要监控）对比。若工具链暂不可用，优先在受控 VM 内安装官方 SDK 并保留版本锁定，不降安全防护。Neko 可作为低复杂度对照，先排除历史资产依赖。

## 7. 预计困难与风险（推断，须验证）

| 风险 | 影响 | 应对建议 |
|---|---|---|
| 透明层与穿透/焦点冲突 | 阻塞用户点击、键盘或办公 | 最小 pet overlay不激活，设置独立窗口，实测编辑与拖选及异常场景 |
| 多屏混合DPI、负坐标/拔插 | 漂移/跳转/定位错 | 统一物理像素与逻辑单位；受控矩阵；分离平台接口 |
| 动作优先级、目标急变、拖拽 | 生硬切换、追不上光标 | 设计原创行为状态优先级、过渡和平滑时间步；重复动作/快速输入回归 |
| 原创角色形状差异 | 猫/兔/守宫难共用骨骼，开发慢 | 独立数据包、帧清单、锚点/碰撞范围、状态回退；先2种角色验证 |
| CPU/GPU和内存、WebView/全屏图层 | 长期开机发热、显卡差异、渲染黑底 | 活动/空闲降频，小覆盖层或实际评估全屏方案；统一采样/长稳 |
| 输入监听、安全提示/隐私 | 被安全软件怀疑、用户不信任 | 仅必要鼠标事件，不采集文字/键盘记录/轨迹日志，不需管理员，离线默认，签名/透明隐私说明 |
| 安装、卸载、系统指针恢复 | 修改系统设置/残留进程 | 正常指针始终保留；默认不自启；安装/升级/卸载干净VM验证 |
| 许可证/第三方资产 | 无权商售、下架或损失 | 每个模块及依赖记录 SPDX/版权/来源版本；禁止未授权资源；原创资产清单/BOM/NOTICE |
| 未来 macOS | OS监听/权限、窗口与渲染差异 | 平台层边界，不为未知移植提前重型抽象；未来单独验证权限与性能 |

## 8. 实际成果、未完成项目、停止点

实际：8仓库真实及固定提交核验；4个代码根许可明确，4个商业否决；PawCursor 本地源码测试变体编译成功、隐藏800帧内部回归成功；DeskBuddy 12份角色配置静态校验成功。见 TEST_REPORT.md 和验证日志。  
未完成：2–3 个候选的正常 GUI 启动与实际鼠标动作、点击穿透、多屏/混合DPI、长期稳定及真实 CPU/内存、完整资产权属与传递依赖审计、实际离线安装/卸载。原始音频、上游安装器从未运行。  
**暂不批准任何作为直接商业开发底座；本轮交付后暂停，等待项目总负责人确认是否继续 P0.1。**
