# PawCursor 隔离验证说明（非商品）

- 上游：https://github.com/miniongk/PawCursor/tree/732d06bd1ab06cae18d788e6256cc876e9ce3dd5
- 17 个 .cs + LICENSE 原样源码，MIT，保留许可；SOURCE_MANIFEST.csv 固定 blob SHA1 及字节数，SOURCE_VERIFICATION.csv 18/18 匹配。
- 未获取上游图标/WAV/宣传图/安装包。11 个 test-resources/*.wav 为本机生成的 8kHz 16bit 单声道 0.1s 全零 PCM。只用于事件回归，不代表音频试听。
- 编译命令（从本目录执行，已执行过，见 build-result.json）：
```powershell
$compiler = "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
$resources = Get-ChildItem .\test-resources\*.wav -File | ForEach-Object { "/resource:$($_.FullName),$($_.Name)" }
& $compiler /nologo /unsafe /codepage:65001 /optimize+ /platform:x64 /target:winexe '/out:bin\PawCursor-TestOnly.exe' @resources 'src\*.cs'
```
- 安全运行命令（**禁止双击、禁止不带--test启动**），仅限已核对哈希的自建 exe：
```powershell
$p = Start-Process -FilePath (Resolve-Path '.\bin\PawCursor-TestOnly.exe') -ArgumentList '--test' -WindowStyle Hidden -PassThru -RedirectStandardOutput '.\test.stdout.log' -RedirectStandardError '.\test.stderr.log'
if (!$p.WaitForExit(90000)) { $p.Kill(); throw 'Test timeout' }
$p.ExitCode
```
- 本次进程经过14.7秒，退出0，28条资源采样，见 selftest-summary.json、selftest-metrics.csv。
- 上游 --test使用隐藏窗口、模拟输入、不持久保存设置、不主动替换系统指针。常规运行会读取/写入应用配置、注册鼠标/快捷键、可能按用户设置修改箭头；未经单独隔离审查禁止常规启动。
- 本目录是 P0 技术验证快照，禁止复制到正式商品源码、提交发布或分发。允许在负责人批准后的新测试阶段重新验证。
