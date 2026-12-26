# Windows 构建验收与本地测试待办（2026-12-26，北京时间）

## 实际 Windows CI 结果
- 修复源码提交 `1a9a90ee3cf2a2c997d7b70707b6890766312e8e`；CI 工作流提交 `a1893893b7c435d8bcc658c529434976dd791b5a`，本次 workflow 实际 checkout 该提交。私有仓库 main 正常向前追加，未强推。
- [Windows runner 运行日志](https://github.com/wellpan891014-UI/cursorpets/actions/runs/51961277228)：Windows Server 2025，Rust/Cargo 1.100.1；checkout、工具链核验、`cargo test --workspace --locked`、`cargo build --release --locked --bin CursorPets`、哈希与上传均成功。
- 测试计数：cat-app 29、语言 CLI 集成 1、cat-core 32、cat-render 25、motion 集成 8，共 **95 通过、0 失败**；1 帧导出测试按设计 ignore（仅导出图，不作自动回归）。新增的非原点喂食、清除旧队列与重复喂食、音量和陪跑设置往返、物理负坐标屏幕范围、合成测试 WAV，以及 GDI 位图结构与 resize 测试均实际通过。
- Release 构建成功（6m14s）；生成 `CursorPets.exe`，SHA256 `B54C87F2786EAA2BCF3FDB12D314F8EF06577E13E727A879CE9366BBF33F1616`。产物 ZIP ID `17917722203`，大小 3427386 bytes，[下载测试版](https://github.com/wellpan891014-UI/cursorpets/actions/runs/51961277228/artifacts/17917722203)（需登录有权限账号；有效期到 2027-01-09）。ZIP SHA256 `bbea8e4cb91b479b9d2855173baf9dbae07c027d3a22ee9690c5b34a11150b1a`，取自 CI 日志。
- CI 资源缺失警告是预期行为：远端未放未经完整授权审查的 WAV，构建使用显式测试合成音。用户已提供实际 WAV，本地运行时将从 EXE 同级 assets/ 加载。
- 这是真实 Windows Server 编译与自动化测试（其中 CLI 及 GDI 测试真实执行），**并非 Windows 10/11 用户桌面的真实可见跟随、穿透、多屏、AMD 渲染、音效听感或性能实测**。无安装器，非商业发布。

## 本地完整性与 WAV 测试
- 已恢复全部 app 原始文件；未更改的 36 文件原始 Git blob 哈希 36/36 一致。Windows 本机 Rust/MSVC 缺失，GitHub Actions 替代构建，不在机器安装大型工具、不更改安全设置。SHA-verified 性能脚本 `measure-windows.ps1` 已提交并通过 PowerShell Parser 语法检查，尚未执行采样。
- 用户音效 ZIP 5 个 WAV 全量解码采样数一致，5/5 为 mono 16-bit PCM，所有文件独立削波样本 0；同时混音的峰值、设备重连和实际听感仍需测试。原始音色不做修改，fall 的192kHz采样率可待性能/听觉证据再优化。
- tap_left.wav: 0.09s/22050Hz，峰值 -2.87 dBFS，RMS -14.8 dBFS；tap_right.wav: 0.09s/22050Hz，峰值 -2.83 dBFS，RMS -14.8 dBFS；meow.wav: 0.779s/22050Hz，峰值 -4.21 dBFS，RMS -18.78 dBFS；purr.wav: 1.897s/22050Hz，峰值 -2.09 dBFS，RMS -14.7 dBFS；fall.wav: 0.881s/192000Hz，峰值 -5.48 dBFS，RMS -20.04 dBFS。
- 用户原版 ZIP `CursorPets-煤球-v0.15-陪跑模式.zip` SHA256 `2cc2ed79c1829354872e299dddae37bf9fe1478edc597c8a32efb6c2a9033c53`；EXE x64 PE、14,680,576 bytes、SHA256 `04ad6145fc973fa734788ef90d2b67924544a768b5d0d77bbbf5491cd264590e`、Authenticode NotSigned。ZIP 只有 EXE、MIT 许可、说明、配置；无固定提交或构建日志。用户确认先测新版、旧版记录稍后补；原版不执行、没有基线性能数据。说明中的 SmartScreen 提示不是本项目批准绕过安全检查的依据。
- 新版 ZIP 经 GitHub 专用下载连接器确认可下载，但本机签名 URL 下载实际 curl28（代理拒接）；用户将稍后手动放到 `validation/CursorPets-Windows-Test-Executable.zip`。目前没有声称已在本地执行该 EXE。
- 已在本地 `validation/windows-test/assets/` 复制5个核验 WAV；新版 ZIP 放入 validation 后，先核验 ZIP 和 EXE SHA256，再把 EXE 放到 windows-test/。用户已说明稍后放好。

## 本机验收执行清单
1. 确认新的 ZIP 哈希、固定 CI EXE SHA256 和只含预期 EXE；不禁用防护、不绕过 SmartScreen/签名限制。如安全系统拦截，记录并暂停。
2. 真实 Windows 启动（隔离 config），检查煤球图形与正常指针、跟随及动作、点击穿透、喂食完整三口、连点和音效、静音/音量、陪跑开关、自定义偏移、设置重载/重启、睡眠30秒呼噜、托盘退出。
3. 单/多屏、负坐标、100–200%混合 DPI、AMD GPU/分层回退、窗口焦点、拖拽/滚轮。真实交互结果截图或录像（不含私人数据）。
4. 同设备运行 `measure-windows.ps1 -ExePath <已核验的exe> -ExpectedSha256 <64位SHA256> -Label after`，先15秒预热，再采样静止、移动、交互各60秒；输出本地 CSV 和 JSON。补长稳测试。旧版须另取得构建日志、已审查源码及哈希确认，再用相同场景采样 before。无测量数据不写百分比改善。

## 验收状态
| 项目 | 结果 |
|---|---|
| 源码修复与 Windows 自动化回归 | 已实施；95/95执行测试通过 |
| Release 测试 EXE | 已实际生成，私有 Actions 产物可下载 |
| 真实用户桌面运行/操作、双屏/DPI、性能前后对照 | 未验证：等待用户手动放新版 ZIP 与原版溯源 |
| 录音权属最终审核、依赖许可证/漏洞、原创多角色 | 仍待完成，商业发布未批准 |

后续：优先按真实样本关注分层回退每帧清理全屏 DIB、UpdateLayeredWindow 的数据量及 idle 降帧方案；新动效/美术/安装器不在本轮修复验收范围。音效队列满会丢超量事件以避免内存不受控，需真机听测体验与混音峰值。
