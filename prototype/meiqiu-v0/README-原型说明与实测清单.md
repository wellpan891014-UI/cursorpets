# CursorPets 原型 v0：煤球精灵图皮肤（管线验证版）

状态：2026-12-26 总负责人批准路线 B（复用合规开源模块、自建核心引擎）+ 精灵图皮肤通道，首发煤球。
本包为管线验证版：占位美术为原创程序绘制（make_sheet.py），不是最终商品美术，不得对外销售或宣传。

## 组成

- `meiqiu_sheet_v0.png`：精灵图 1024×2304，8 列 × 18 行，每帧 128×128，透明底。
- `meiqiu_meta.toml`：动画元数据，键名与 enorsona/cat-cursor 引擎一致。
- `config.toml`：引擎配置（中文、定位圆点 smart、缩放 0.85、外部精灵图指向本包文件）。
- `make_sheet.py`：占位精灵图生成器，可改参数重出。

## 帧布局（行 = 动画，列 = 帧）

| 行 | 动画键 | 帧数 | fps | 循环 | 煤球表现（v0） |
|---|---|---|---|---|---|
| 0-7 | move_e/se/s/sw/w/nw/n/ne | 8 | 12 | 是 | 小跑上下弹跳、双爪交替、尾巴摆动（方向差异 v0 仅倾斜，最终版需 8 方向朝向） |
| 8 | idle | 8 | 6 | 是 | 呼吸起伏、眨眼 |
| 9 | rest | 8 | 3 | 是 | 压扁趴睡、闭眼、Zzz |
| 10 | click_left | 8 | 20 | 否 | 左爪挥出落下 |
| 11 | click_right | 8 | 18 | 否 | 右爪挥出落下 |
| 12 | click_middle | 8 | 18 | 否 | 双爪齐落、身体下沉 |
| 13 | scroll_up/down | 4+4 | 12 | 是 | 身体挤压回弹 |
| 14 | shake | 8 | 16 | 是 | 左右晃、闭眼、爱心 |
| 15 | stretch | 8 | 8 | 否 | 伸懒腰（身体拉长、双爪前伸） |
| 16 | loading | 8 | 10 | 是 | 双爪交替刨 |
| 17 | meow | 8 | 10 | 否 | 张嘴喵 |

引擎动作映射（enorsona cat-core）：Walk/Run→move_*，Idle/Sit/WakeUp→idle，LieDown/Sleep→rest，PawLeft/Right/Both→click_*，Roll→scroll_*，Purr360/SpinFall→shake，Stretch→stretch，Loading→loading，Meow→meow。缺失键自动回退 idle。

## Windows 实测步骤（用户电脑）

1. 从 https://github.com/enorsona/cat-cursor/releases 下载 Windows 版压缩包，解压。
2. 把本包 3 个文件（meiqiu_sheet_v0.png、meiqiu_meta.toml、config.toml）放进解压目录（与 cat-cursor.exe 同级）。
3. 在该目录打开终端运行：`.\cat-cursor.exe --config config.toml`
4. 若看到的是内置黑猫而非煤球，说明精灵图加载失败回退，检查文件名与 config 路径，并把终端日志发回。

## 实测清单（逐项回传结果+截图）

- [ ] 煤球成功显示（非内置皮肤），透明底无黑框
- [ ] 跟随鼠标移动流畅，8 方向移动动画正常
- [ ] 左键/右键/中键点击挥爪，落点与光标对齐
- [ ] 点击穿透：煤球盖住按钮时能点中下层应用
- [ ] 滚动、拖拽、快速晃动反应正常
- [ ] 静止 1 秒坐下、约 4 秒睡觉，移动唤醒
- [ ] 多显示器跨屏、高 DPI 缩放下不偏移不模糊
- [ ] 任务管理器 CPU/内存占用（静止与移动各记一次）
- [ ] 托盘菜单可调大小/语言，退出后无残留、系统光标正常
- [ ] 全屏应用/游戏时表现

## 引擎改造清单（原型后）

1. 品牌与文案：去除 cat-cursor 名称/托盘文案，换 CursorPets；保留 MIT 版权声明与 LICENSE。
2. 角色系统：多角色目录规范（每角色 sheet+meta+配置），托盘角色切换，角色独立缩放/音效配置。
3. 最终美术：煤球 8 方向朝向帧、完整动作集重绘（替换 v0 占位），再扩暴躁打工兔、睫角守宫。
4. 音效：原创猫叫/反馈音，音量与开关设置（不得用 PawCursor 或原版音频）。
5. 设置界面、开机自启、安装包（Inno Setup/NSIS）、卸载干净、离线运行确认。
6. 性能与兼容：办公状态 CPU/内存基线、多屏 DPI、显卡透明回退路径验证。
