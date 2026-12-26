# 任务跟踪（2026-12-26）

状态：完成 / 部分完成 / 阻塞 / 待审查 / 未授权

| ID | 任务 | 状态 | 证据或下一步 |
|---|---|---|---|
| A1 | 初始化六个管理文件 | 完成 | 本目录六文件 |
| A2 | 建立可追踪的调研与测试目录 | 完成 | research/、validation/ |
| B1 | 核验三个指定仓库存在和当前提交 | 完成 | REPOSITORY_EVIDENCE.json |
| B2 | 自主搜索其他成熟候选 | 完成 | 另调查 Neko、DeskBuddy、iiviie、SixOfFive、Clawd（共 8 个） |
| B3 | 代码、资产、维护、技术架构、构建与风险筛查 | 部分完成 | OPEN_SOURCE_RESEARCH.md；部分依赖传递许可证及漏洞未全面审计 |
| C1 | 检查网络及本地工具链 | 完成 | TEST_REPORT.md |
| C2 | PawCursor 固定提交源码构建与内置自测 | 完成（限定范围） | validation/pawcursor-code-only/；源码17/17哈希吻合、退出0，非原版全资源构建 |
| C3 | enorsona 本机构建、实测 | 阻塞 | 缺 Rust/Cargo、相关 linker 及依赖可达性未验证；暂无完整供应链审计 |
| C4 | DeskBuddy 本机构建、实测 | 阻塞 | 缺 .NET 11 SDK、NuGet 可达性未验证；资产/依赖仍需全量审查 |
| C4a | DeskBuddy 固定版本角色清单静态校验 | 完成（限定范围） | 12/12 JSON结构通过，实际图集边界和应用加载未验证；research/DESKBUDDY_MANIFEST_CHECK.json |
| C5 | Neko 本机构建、实测 | 阻塞/不优先 | 缺 Go，历史素材授权不清；仅考虑经审核的代码模块 |
| C6 | 真实桌面鼠标跟随、点击穿透、混合 DPI、真实 CPU/内存、长稳 | 阻塞 | 本次只验证 PawCursor 隐藏窗口内部回归；真实桌面体验、安装测试未验证 |
| D1 | 六项权重及候选技术预评分 | 完成（静态预判） | research/OPEN_SOURCE_RESEARCH.md；无最终实测总分 |
| D2 | A/B/C 路线比较和初步推荐 | 完成（建议） | DECISIONS.md；B 优先验证，未定架构 |
| D3 | 总负责人审查并授权下一阶段 | 待审查 | 暂停，不自动进入开发 |
| G1 | 检查 GitHub 目标账号、仓库与权限 | 完成 | 账号、Private、读写权限、初始空仓库和 main 已核实 |
| G2 | 准备 .gitignore、同步规范及安全文件清单 | 完成 | .gitignore、README.md、GITHUB_SYNC.md |
| G3 | 接入 Private 仓库、首次阶段提交 | 完成（本阶段提交） | 用户已创建并授权；API 初始化 README 后按允许清单提交 P0 成果，分支 main；以远端历史为验收证据，非本地 git push |
| G4 | 本机 Git 工作副本与远端历史同步 | 阻塞 | 本地 .git 写权限受限；保留远端历史，后续获授权后 clone/fetch 并核验，不强制推送 |
| P1+ | 正式原型、产品功能、安装商品 | 未授权 | 禁止启动 |

## 待负责人审查的问题
1. 是否允许补充 P0.1：准备受控 Windows 测试环境，安装核验来源的 Rust/.NET 11 SDK（另考虑 Go）。
2. 是否优先验证 enorsona 和 DeskBuddy，PawCursor 保持作行为、窗口及性能基准？
3. 是否认可 B 路线为**候选方向**（不是最终架构）及上述建议性能目标？

## Muse 原型独立复审记录（2026-12-26）
固定审查提交 `4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd`，详见 [MUSE_REVIEW_2026-12-26.md](research/MUSE_REVIEW_2026-12-26.md)。以下记录为审查发现，不修改此前审批状态。

| ID | 任务 | 状态 |
|---|---|---|
| MR1 | 核对 Muse 交付、固定上游及许可 | 完成（静态初审；完整依赖、素材来源仍未通过） |
| MR2 | 可重复构建、测试 | 阻塞：缺5个 WAV、无 CI、本机暂无 Rust/Cargo |
| MR3 | 喂食、配置、声音及 Windows 窗口缺陷 | 待 Muse 修复与回归，见 R02–R09 |
| MR4 | Windows 真机、多屏、DPI、资源、长稳、离线、原创角色验证 | 未验证 |
| MR5 | 依赖许可/安全、最终资产权属、选型及阶段审查 | 待负责人审批；不可发布 |

## 接管修复首轮
| ID | 状态 | 说明 |
|---|---|---|
| T01 | 已取得本地测试资源，商业待审 | ZIP 5/5 WAV 格式读取、SHA256 记录；仅本地使用，未提交 WAV |
| T02 | 源码已修改，编译未验证 | 喂食、配置、音频线程、陪跑、多屏与 DPI 候选修复；详见 [接管报告](research/TAKEOVER_2026-12-26.md) |
| T03 | 阻塞 | 本机 Rust/Cargo/MSVC 工具链未发现，现有网络代理访问失败；尝试隔离 CI |
| T04 | 未验证 | 窗口实际跟随、动画、穿透、性能、Windows 10/11、AMD、双屏混合 DPI |
| T05 | 待审 | 素材加工路径、依赖许可/漏洞和原创角色来源 |

## Windows CI 验收更新
- T02：Windows 自动化回归执行 95 项全部通过、1 ignored；多屏和桌面效果仍未验收。
- T03：CI Windows Server 2025 Release 构建及产物上传成功；本机工具链仍缺失，无需为本轮增加 SDK。
- T04：阻塞于用户手动将新版 ZIP 放入 validation，旧版 v0.15 需固定构建证据；前后对比未验证。
- 产物：[Windows 测试 EXE ZIP](https://github.com/wellpan891014-UI/cursorpets/actions/runs/51961277228/artifacts/17917722203)；详细见 [Windows CI 验证报告](research/WINDOWS_CI_VALIDATION_2026-12-26.md)。
