# CursorPets GitHub 同步与交接

日期：2026-12-26（北京时间）

## 目标仓库

- Owner: `wellpan891014-UI`
- Repository: `cursorpets`
- Visibility: **Private**
- 默认分支: `main`（已核实；不强制改名或覆盖已有历史）
- 仓库 URL：https://github.com/wellpan891014-UI/cursorpets

## 当前状态

- 用户已在 GitHub 创建并授权仓库。连接器复核：仓库为 Private，读写权限有效，初始无分支、无文件、无历史；未覆盖任何内容。
- `main` 已由 README 初始化提交建立，提交 `0b47237f1cd38e981a99cad33bcc7402c2079c1c` 已核验。包含本文件的下一次阶段提交收录 P0 允许清单中的剩余文件；完整阶段 SHA 以远端 main 与提交历史为准。
- 首次同步通过 GitHub API 创建提交并非本地 `git push`。本地目录不是 Git 仓库；当前环境对 `.git` 有只读限制，没有写入、创建或改动本地 Git 元数据。待本地网络和写权限恢复后，在保持既有远端历史的前提下接续 clone/fetch，不建立冲突的独立历史。
- 禁止上传密钥、Token、个人信息、缓存、未审查第三方源码、其原始资产及本机验证程序。未创建正式产品源码。

## 首次同步的允许清单（仅这些文件）

1. `.gitignore`、`README.md`、`GITHUB_SYNC.md`
2. `AGENTS.md`、`PROJECT_PLAN.md`、`TASKS.md`、`DECISIONS.md`、`TEST_REPORT.md`、`CHANGELOG.md`
3. `research/OPEN_SOURCE_RESEARCH.md`、`research/REPOSITORY_EVIDENCE.json`、`research/DESKBUDDY_MANIFEST_CHECK.json`
4. `validation/pawcursor-code-only/VALIDATION.md`、`SOURCE_MANIFEST.csv`、`SOURCE_VERIFICATION.csv`、`build-result.json`、`selftest-summary.json`、`selftest-metrics.csv`（同目录）

注意：不得提交 `validation/pawcursor-code-only/src/`、`bin/`、`test-resources/`、原始 LICENSE 副本、原始日志或个人资料等无关文件。清单外新增文件必须先检查来源、隐私与许可证。

**2026-12-26 本地预检**：首次清单18个文件均存在、可读为UTF-8；常见明文密钥、Token、私钥、邮箱和用户目录路径特征扫描0处命中。另在临时测试 Git 仓库中验证 `.gitignore`：实际可见18个文件与允许清单完全一致（差异0），测试用敏感文件和外部源码/产物路径被排除。临时测试仓库已清理；该检查不是正式提交，也不保证今后新增内容自动安全，正式推送前必须再次审查。

## 后续阶段同步规则

1. 开始前先查远端权限、Private 可见性、分支与最新 HEAD；本地 Git 可用时先 fetch、核查状态和差异。发现其他负责人提交，不覆盖其历史；遇到冲突暂停并报告。
2. 当前工作以 `TASKS.md`、`DECISIONS.md` 为事实来源，不因同步操作进入未经批准的开发阶段。
3. 每一阶段完成时更新任务、测试、决策和变更日志；只提交本阶段已经验收的项目内容和安全测试证据。查看 staged diff、文件名单和密钥/个人信息扫描结果；不能盲目执行 `git add .`。
4. 使用清楚的提交描述，如 `chore: initialize P0 research and collaboration`；后续分支可用 `phase/p0-1-validation` 等明确阶段名称。默认不强制推送，不重写历史，不删除他人分支。已有同名文件有差异时先确定合并方案，不覆盖。
5. 推送后再次核验远端 HEAD SHA、分支和 Private 可见性，把提交编号、完成任务及未解决事项汇报给总负责人。若使用 GitHub API 提交，则核实分支前进关系和远端内容，绝不把 API 提交冒称本机 git push。

## 授权提示

已授权，不需要在聊天内提供任何密码、Token 或密钥。日后仅在 GitHub 官网管理此私有仓库以及官方 GitHub App 中的仓库权限。保留全部远端文件和历史。

## 2026-12-26 接管同步更新
- 用户批准接管修复；Muse 固定提交 4311cdda，独立审查 668846fa，源码修复 1a9a90ee，Windows workflow a1893893，性能采样脚本 0c4528c7，正常追加到 main，不强推；以实际远端 HEAD 为最终编号。
- 本地目录因 .git 只读及代理不可达，使用 GitHub API 拉取固定源码文本快照；36/36 未改动 app 文件 Git blob 哈希一致。源代码及安全审查材料通过 API 提交，未发本地 git push。用户 WAV 留本地且已被 gitignore 排除。
- [CI run](https://github.com/wellpan891014-UI/cursorpets/actions/runs/51961277228) 成功，[测试 EXE](https://github.com/wellpan891014-UI/cursorpets/actions/runs/51961277228/artifacts/17917722203) 已上传 Actions；真实桌面验收尚未执行，不发布商品。
