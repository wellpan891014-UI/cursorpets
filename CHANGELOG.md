# 变更日志

## 2026-12-26 — P0 调研/初始化（v0.1）
- 初始化 AGENTS.md、PROJECT_PLAN.md、TASKS.md、DECISIONS.md、TEST_REPORT.md、CHANGELOG.md。
- 通过 GitHub API 和公开页面核验 8 个候选，记录固定提交、许可证、源码结构、维护、release 与 issue 证据。
- 发现 brocketdesign 最新版已新增 Windows 代码，但没有明确项目许可证；iiviie、SixOfFive、Clawd 同样未找到项目级商用许可。
- 在 validation/pawcursor-code-only/ 隔离保存 MIT 源码及许可，逐一验证 17 个 C# 源文件哈希；只编译自行生成静音测试资源和源码，不使用上游图标/WAV/预编译软件。
- 本地系统 .NET Framework 编译器编译成功，PawCursor 隐藏自测退出 0；保存测试日志、指标、源码清单。无真实桌面或安装器实测。
- DeskBuddy 的12份固定提交角色配置完成静态数据校验，12/12通过；未解码图集和启动应用。
- 给出静态技术预评分、A/B/C 路线比较及待审查建议；不确定最终语言或架构，不开发正式商品。
- 当前目录原先为空且不是 Git 仓库；本次仅建立文件跟踪体系，未初始化或推送 Git。没有修改全局系统设置、安全防护或网络代理。

## 2026-12-26 — 私有 GitHub 协作空间准备
- 根据负责人指令，目标仓库指定为 `wellpan891014-UI/cursorpets`（Private），拟用 `main`，已有远端历史时保留。
- 新增 `.gitignore`、README.md、GITHUB_SYNC.md，更新 AGENTS.md、TASKS.md、DECISIONS.md；测试源码、上游资产、EXE、原始日志和潜在敏感文件仅留本机。
- 完成18个文件的首次上传允许清单和常见敏感信息特征扫描（0命中）；在临时 Git 仓库复验忽略规则，实际可见文件与清单差异0。
- GitHub 账号可被连接器识别，但目标查询返回404，连接器不支持创建；本地 Git/gh 代理连接失败、浏览器超时。未新建或写入远端、未提交、未推送。待负责人创建/确认并授权指定仓库后继续。

## 2026-12-26 — 私有远程仓库首次提交
- 用户已创建并授权 `wellpan891014-UI/cursorpets`，核实 Private、可读写、空仓库；创建 main 的 README 初始化提交 `0b47237f1cd38e981a99cad33bcc7402c2079c1c`。
- 本阶段提交收录18个允许清单文件（含首条 README，其他17个在同一后继提交），排除第三方验证源码、EXE、音频和原始日志。使用 GitHub API，而非本机 git push；提交标识以远端 main 的实际历史为准。
- 本地 .git 保持未初始化。仍停留 P0，等待技术方案审查，不启动产品开发。

## 2026-12-26 — Muse 交付独立源码审查
- 审查 main 固定提交 `4311cdda19afcbb674dbe0d813d6ac3e1ce5aedd` 和上游 blob SHA；重核音效公开许可来源、代码状态和构建阻塞，记录 R01–R12 缺陷与验收门槛。
- 新增 [审查报告](research/MUSE_REVIEW_2026-12-26.md)，追加任务/测试/决策记录；未修改 Muse app/ 源码，无构建/发布/正式架构审批。

## 2026-12-26 — 用户批准接管修复
- 接收用户 WAV 压缩包，本地5/5结构核验及哈希记录；授权来源未完全核验不推送 WAV。
- 候选修订喂食、音效、设置、陪跑、托盘、多屏、分层窗口及回归代码，保留原架构和煤球形象；未取得 Windows 编译和实测结果。
- 新增 [接管报告](research/TAKEOVER_2026-12-26.md)。测试版与商品发布仍分开审核。

## 2026-12-26 — Windows CI 实际构建
- 添加 Windows Server 2025 最小权限 CI、锁定 Cargo 测试/Release 构建与哈希校验；实际运行 51961277228 成功。95 通过、0 失败、1 ignored；Windows EXE 产物 ID 17917722203。
- 新增 measure-windows.ps1 性能采样脚本并通过 PowerShell 语法检查；新增 Windows CI 验证报告。用户提供原版未签名EXE但缺构建记录，暂不运行；新 EXE 用户稍后手动下载，本机桌面运行未验证。
