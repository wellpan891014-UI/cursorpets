# CursorPets — Muse 交付独立源码审查

日期：2026-12-26（北京时间）
审查对象：私有仓库 main，固定提交 `4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd`；前两次变更 `85c3e981`、`d34195e0`。
结论：**原型工作有进展，可以保留并修复；本次验收不通过，不具备可复现构建、正式发布或商业授权条件。** 本报告不改变产品架构或阶段批准状态。

## 1. 审查范围与证据
- 【源码核验】确认仓库为指定账号 Private、main 历史连续；固定提交树含 72 个文件，其中 app/ 48 个。读取 60 份非历史调研、非锁文件的文本源码和文档，并单独检查 Cargo.lock。阅读 Muse 的《Codex检查说明-CursorPets.md》和待调整清单；重点审查新增代码、窗口、状态、配置、资源和管理记录，不声称审完 405 个依赖的所有源码。
- 【源码核验】与 [enorsona/cat-cursor 固定上游](https://github.com/enorsona/cat-cursor/tree/c3e4c6759dcd7420687b3212dd2702836f7bf321) 的 45 个文件逐路径比较 Git blob SHA：22 同哈希，23 修改，3 新增，0 上游文件缺失。原 MIT LICENSE 完整一致。可见 app/ 当前是完整上游的衍生实现，不是仅抽取若干模块。
- 【实测（静态/环境）】GitHub 文件树与 include_bytes! 引用核对；Actions runs API 返回 0，未见 .github/workflows 文件；本机 PowerShell Get-Command rustc,cargo,git,gh,cl.exe,link.exe 检查仅发现 Git 和 gh，rustc/cargo --version 未成功，本地工程无 .git 且没有 app/。因此没有下载运行未审查的第三方 EXE，没有安装 SDK，没有运行 cargo test/build 或发布。
- 【未验证】Windows 10/11、屏幕实际效果、用户真实点击穿透、鼠标操作、音效听感、长稳、CPU/内存、安装、离线、AMD 核显、混合 DPI。Muse 文档中“已修”“已实现”仅为自述/源码存在，不能当作独立实测。P0 PawCursor 隐藏回归不代表 CursorPets。

## 2. 缺陷清单（按优先级）

| ID | 级别 | 源码证据/发现 | 修复与验收条件 |
|---|---|---|---|
| R01 | 阻塞 | [app/crates/cat-app/src/sound.rs:127](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/sound.rs#L127) 无条件 include_bytes! 读取 meow/purr/fall/tap_left/tap_right.wav；5 文件均不在树。干净 checkout 编译会遇资源缺失（静态确定，不是已运行编译日志）。Sources 称 tap 在代码合成，但实际走嵌入 WAV。 | 提交合法且已验明的素材与哈希；或提供可重复离线生成、明确测试占位与正式资源区别。不靠 Muse 本机残余文件。新 Windows 工作副本 cargo build --locked / cargo test --workspace --locked 并留日志。 |
| R02 | 高 | [app/crates/cat-core/src/controller.rs:243](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-core/src/controller.rs#L243) Feed 只 reset_idle/start；[app/crates/cat-core/src/controller.rs:127](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-core/src/controller.rs#L127) purr_radius 初始 0；[app/crates/cat-core/src/controller.rs:468](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-core/src/controller.rs#L468) Feed 误用 Purr360 偏离圆心/半径和 far_time 退出条件。未摇晃时非原点指针可令 far_time >0.14，约 0.15 秒中断预定 2.6 秒（源码推导）；既有爪队列、拖动与滚轮也未明确清理/优先级，tick 可能抢占 Feed。 | 拆分 Feed 独立状态/计时，明确移动、点击、拖拽、滚轮、反复喂食及睡醒的中断策略；写状态机测试：初始非原点、完整三口和爱心、队列及冲突恢复。 |
| R03 | 高 | [app/crates/cat-app/src/tray.rs:110](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/tray.rs#L110) 托盘初始声音=true、陪跑=false、音量60%硬编码，与配置无关；[app/crates/cat-app/src/platform/win_mac.rs:147](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/platform/win_mac.rs#L147) reload_config 未同步 sound 实例或相应托盘勾选。[app/crates/cat-app/src/platform/win_mac.rs:433](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/platform/win_mac.rs#L433) 关闭陪跑强设(0,0)，而 [app/crates/cat-app/src/config.rs:311](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/config.rs#L311) 重新启动则恢复自定义 offset_x/y。音量多选项未统一 check_active；复选显示可能失真。 | 配置为唯一真值，启动/变更/重载同步运行对象和菜单，音量互斥；恢复正常配置偏移而非硬编码。首次安装、重启、编辑配置重载、只读文件和自定义偏移回归测试。 |
| R04 | 高 | [app/crates/cat-app/src/sound.rs:141](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/sound.rs#L141) rodio 持久混音免重开设备的方向合理，但 mpsc::channel 无界、每次声音新建 Sink、播放端失败后 OnceLock 仍保存失效 Sender、失败被忽略；切换静音仅影响未来触发，不清理已排队/正在播放的音；音量只缩放新 WAV。[app/crates/cat-app/src/sound.rs:121](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/sound.rs#L121) 在交互路径逐次同步打开并追加 sound-diag.log，无容量限制；PCM 缩放没有验证 WAV 格式。 | 有界队列及并发声部上限、故障可恢复、停止和音量策略、音频预解码或一致格式验证；移除热路径文件诊断或限量受控日志。压力测试高频点击、音频设备断开恢复、静音、关闭程序、持续办公，不要求关闭系统安全。 |
| R05 | 高 | [app/crates/cat-app/src/platform/win_mac.rs:174](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/platform/win_mac.rs#L174) 音效在 MouseDown 时触发，未通过状态机过滤/实际落爪；包含拖拽与中键映射为左音；即使隐藏宠物也可能响，需明确 UX；[app/crates/cat-app/src/platform/win_mac.rs:498](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/platform/win_mac.rs#L498) paw_restart 已计算但未使用，注释宣称每次挥爪重启、实际是按钮事件直触。睡满30秒逻辑存在，但禁音时仍置 sleep_purred，重新开音也不补响。 | 明确每一次真实有效点击反馈还是每次实际落爪反馈、隐藏/静音及中键规则，测试快速连点不漏音且无爆音、滚轮静音、睡眠计时。 |
| R06 | 高 | [app/crates/cat-app/src/platform/win_mac.rs:262](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/platform/win_mac.rs#L262) Windows 启动只用 primary_monitor 建立单个覆盖层；[app/crates/cat-app/src/platform/win_mac.rs:195](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/platform/win_mac.rs#L195) 用单一比例和窗口原点转换坐标，未见 Windows 跨屏切换/虚拟桌面覆盖。与多屏要求不符；混合 DPI 未测。 | 单/双屏、负坐标、不同 DPI 和屏幕拔插，猫与指针位置误差及点击穿透通过；先明确方案，再据审批改。 |
| R07 | 高 | [app/crates/cat-app/src/platform/win_mac/layered.rs:123](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/platform/win_mac/layered.rs#L123) 显式 rect 与 WS_EX_LAYERED 确有修改，但采用窗口矩形作尺寸而非已分配 DIB 尺寸，GetWindowRect 失败默认为(0,0)；样式写入未查结果。[app/crates/cat-app/src/platform/win_mac.rs:628](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/platform/win_mac.rs#L628) 置顶/穿透样式调用也未查返回。AMD 问题修复只是源码候选，驱动兼容、DPI、双屏和点击穿透没有实测证据。 | 尺寸/坐标保持一致、处理 API 失败、分别走 GPU 与分层回退。真机（尤其 AMD 核显）截图和操作录像，覆盖下层应用至少100次点击、选字/拖动/滚轮，确保正常指针不变。 |
| R08 | 高 | [app/crates/cat-core/src/state.rs:241](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-core/src/state.rs#L241) Feed 外置精灵图映射为 shake，而非专属 feed；`prototype/meiqiu-v0` 图集图片未提交且原型只提供旧动作表。[app/crates/cat-render/src/rig/surface.rs:136](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-render/src/rig/surface.rs#L136) 内置黑猫仅 girth 加宽及几何调整，程序化原版动作/骨骼大体沿用。尚未验证两个不同种类的独立角色包。 | 保留程序骨骼的工程优势，原创造型/动作独立设计与权属记录；定义 feed 等扩展动作、帧及回退、两种不同角色（煤球+第二原创占位）导入不改核心。 |
| R09 | 高 | [app/crates/cat-render/tests/dump_frames.rs:8](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-render/tests/dump_frames.rs#L8) 普通 #[test] 使用开发机绝对 Linux 路径，写入工作区外且无清理，只画帧不做断言；Windows 普通测试可能因路径/权限失败。[app/crates/cat-app/src/platform/hyprland.rs:753](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/crates/cat-app/src/platform/hyprland.rs#L753) Linux 对 TrayCommand 的 match 缺 SetSound/SetVolume/SetCompanion 三分支，无兜底，静态可见非穷尽；macOS 声音函数为 no-op。 | 截图导出作为显式工具或 ignored test + 临时目录；真正的回归写断言，跨平台支持如实标注，不将 Linux/macOS 当前状态声称已可用。 |
| R10 | 高 | 仓库没有 CI、安装脚本、Windows 可重复构建记录、安装卸载记录；Cargo.lock 405 条 package 记录（含本 workspace），registry 来源仅 crates.io，未做全量依赖许可/vulnerability/构建脚本/本地 native 依赖审计。 | 固定 Rust 工具链和 target，核验 Cargo.lock/传递许可证/SBOM、安全审计；无授权不加 SDK/发布；构建日志与提交对应；正式安装器待审批。 |
| R11 | 中 | [app/README.md:7](https://github.com/wellpan891014-UI/cursorpets/blob/4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd/app/README.md#L7) 上游 README 参考的 cat-cursor-xi.vercel.app 被替换成 CursorPets 名称/域名；Releases 仍指向 enorsona/CursorPets 而非指定私有仓库。文案说预览喵叫无声，但代码播放。待调整清单先称翻滚 whoosh 后又确认静音、铃铛/名牌有历史冲突。 | 纠正上游归属、正确链接和已确认最终清单；设置独立第三方 NOTICE 与原创产品说明。不伪称上游站点归属。保留翻滚静音、不加名牌等最终确认，不擅自重做审美。 |
| R12 | 中 | 项目根 PROJECT_PLAN/TASKS/DECISIONS/TEST_REPORT/CHANGELOG 仍是 P0 初版；原型文档另声称路线 B 获批准，但 app 实际为完整 fork。上游比较证明差异。本次用户仅要求独立审查。 | Muse 记录实际阶段批准、选择 B 的模块来源/自有代码边界和版本、回退方案，保留 P0 历史；未经负责人审批不发布。 |

## 3. 许可证/商业门槛
- 【源码核验】上游代码级 MIT 原文和版权归属完整保留在 app/LICENSE。MIT 允许修改和商业分发，前提是保留版权及许可通知（包括交付程序/安装包附带的 NOTICE/许可证）；并不自动证明第三方参考角色造型、动作编排、名称及图标都归属 CursorPets。上游 README 明确引用外部项目的 16 个动画片段；原型与商品使用需独立原创角色素材与审核，勿仅做换名/变胖即宣称原创。未发现 app/ 中跟随音频/PNG 二进制，不能反推所有程序化资产授权已清楚。未经全文溯源不能断言完全没有来自其他仓库的无证代码；目前 45/45 上游路径匹配可追踪，新增修改需 Muse 给出处与来源清单。此项仅代码初审通过。
- 【公开来源核验】[Meow.ogg](https://commons.wikimedia.org/wiki/File:Meow.ogg) 页面列出 Dan Crosby、CC BY-SA 3.0；[Purring cat bertie.ogg](https://commons.wikimedia.org/wiki/File:Purring_cat_bertie.ogg) 页面列出 Jim Mowatt、公共领域。实际 WAV 缺失，故尚不能核验样本与描述是否一致。sound.rs 注释称呼噜为 Insanejeff，与 SOURCES.md 的 Jim Mowatt 不一致。
- [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) 允许商用，但喵叫规范化、降调衍生晕倒等处理需署名、注明修改、告知许可链接并遵守相同方式共享与不得附加限制；这是资源本身的许可要求，不简单等同整个独立程序要开源。具体嵌入/分发条件需在产品发布前完成核对。建议独立文档和素材清单（原始链接、作者、许可证、加工步骤、源与最终 SHA256、随包署名），或经负责人同意换独立原创/明确 CC0 的资源。音效文件缺失、tap 声称合成而实际嵌 WAV、呼噜作者冲突均是未清项，商业放行暂缓。
- 【源码核验】实际使用本地输入事件与 Ctrl 状态、配置文件、日志写入；未在重点新增模块看到网络上传行为，不能替代完整安全/隐私审计。建议全局监听仅收集必要鼠标事件，不持久化位置或按键内容；明确告知并审查依赖。无编译运行或二进制扫描。本阶段未关闭安全防护、不上传第三方未授权素材。

## 4. P0.1 调研补充纠错
Muse 接管报告把 DeskBuddy 地址写成 DevSquadHQ/DeskBuddy，而 P0 所查为 [coldhighsun/DeskBuddy](https://github.com/coldhighsun/DeskBuddy)。本次 GitHub API 成功返回后者公开、未归档、MIT，故不可据另一地址的鉴权失败淘汰它。保持为对照候选；Windows 构建/资产与性能仍未验证。

## 5. 实际测试状态及复验门槛
| 项目 | 结果 |
|---|---|
| 固定源码、上游 blob 对比、文件缺失、依赖锁清单 | 静态核验完成 |
| Windows 干净构建、cargo test、CI | 未验证（缺5 WAV、本地无 Rust/Cargo、无 CI） |
| 连点、睡眠、喂食、音效、设置重启 | 仅核验源码，存在 R02–R05；真人运行未验证 |
| AMD/GPU/分层/点击穿透、多屏、DPI | 源码核验，未验证运行 |
| CPU/内存、60分钟长稳、离线及安装卸载 | 未验证 |
| 2 个原创独立角色包 | 未验证 |
基准沿用 PROJECT_PLAN：Win10/11、单/双屏、混合 DPI、办公 100 次穿透操作、统一硬件和采样场景、至少60分钟长稳，建议静止 CPU≤2%、移动≤5%、工作集≤100MiB。指标为建议而非实测。没有真实桌面证据，不给六维加权实测评分。

## 6. 建议下一轮（交 Muse 修复，等待负责人批准）
1. 第一优先 R01、R02、R03：可重复构建、喂食完整、设置真实有效；补充 R04–R05 音效可靠性与办公场景。
2. 第二优先 R06–R10：完成源码/供应链授权，Windows GPU/分层与双屏测试，建立单独可复验测试与原创角色扩展规范。
3. 同步 R11–R12：管理记录与产品归属、所有素材权属、P0.1 实测证据。确认仍处在原型/验证状态，代码批准后的正式架构和发行另审。
4. 不推翻现有项目，也不急着再加商品功能。禁止用缺资源的仓库、手头运行包或 README 代替干净构建和真实测试。待 Muse 回传固定 SHA、测试日志、报告和缺陷回归，再作复审。

**本次没有修改 app/ 源码、安装工具链、运行第三方程序、生成安装器或替用户审批后续开发。**
