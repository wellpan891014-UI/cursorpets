# Measure a reviewed, hash-verified CursorPets test executable on a real Windows desktop.
# Run from PowerShell as a normal user. It never changes system pointer settings,
# installs software, controls the mouse, records input, or terminates other apps.
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$ExePath,
    [Parameter(Mandatory=$true)][ValidatePattern('^[A-Fa-f0-9]{64}$')][string]$ExpectedSha256,
    [Parameter(Mandatory=$true)][ValidatePattern('^[A-Za-z0-9_-]+$')][string]$Label,
    [ValidateRange(10,3600)][int]$SecondsPerPhase=60,
    [ValidateRange(1,10)][int]$IntervalSeconds=1
)
$ErrorActionPreference='Stop'
$exe = (Resolve-Path -LiteralPath $ExePath).Path
if ([IO.Path]::GetExtension($exe) -ine '.exe') { throw 'Expected Windows .exe' }
$actual = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
if ($actual -ine $ExpectedSha256) { throw "Executable hash mismatch. Do not run it." }
$root = $PSScriptRoot
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$out = Join-Path $root ("validation\runtime-" + $Label + "-" + $stamp)
[void][IO.Directory]::CreateDirectory($out)
$config = Join-Path $out 'config.toml'
$configText = @'
[display]
show_cat = true
fps_limit = 60
[cat]
scale = 1.0
companion = false
[sound]
enabled = true
volume = 0.6
'@
[IO.File]::WriteAllText($config, $configText, [Text.UTF8Encoding]::new($false))
$logical = [Environment]::ProcessorCount
# This is a deliberately visible, interactive test app, not a hidden service.
$proc = Start-Process -FilePath $exe -WorkingDirectory $out -ArgumentList ('--config "' + $config + '"') -PassThru
$rows = [System.Collections.Generic.List[object]]::new()
try {
    Write-Host "Verify the pet appears. 15-second warm-up; use a neutral test desktop."
    Start-Sleep -Seconds 15
    foreach ($phase in @('idle','follow','click-scroll-drag')) {
        switch ($phase) {
            'idle' { Write-Host "IDLE: keep mouse still for $SecondsPerPhase seconds" }
            'follow' { Write-Host "FOLLOW: continuously move pointer at a representative speed for $SecondsPerPhase seconds" }
            'click-scroll-drag' { Write-Host "INTERACTION: use a harmless test document/window; alternate clicks, scrolling, dragging for $SecondsPerPhase seconds" }
        }
        $timer = [Diagnostics.Stopwatch]::StartNew()
        $proc.Refresh()
        if ($proc.HasExited) { throw 'CursorPets exited before samples could be collected' }
        $prevCpu = $proc.TotalProcessorTime.TotalSeconds
        $prevTime = $timer.Elapsed.TotalSeconds
        while ($timer.Elapsed.TotalSeconds -lt $SecondsPerPhase) {
            Start-Sleep -Seconds $IntervalSeconds
            $proc.Refresh()
            if ($proc.HasExited) { throw "CursorPets exited during $phase" }
            $t = $timer.Elapsed.TotalSeconds
            $c = $proc.TotalProcessorTime.TotalSeconds
            $dt = $t - $prevTime
            $cpu = if ($dt -gt 0) { [math]::Round(100 * ($c - $prevCpu) / ($dt * $logical),3) } else { 0 }
            $rows.Add([pscustomobject]@{
                phase=$phase; elapsed_s=[math]::Round($t,3); interval_s=[math]::Round($dt,3)
                normalized_cpu_pct=$cpu
                working_set_mib=[math]::Round($proc.WorkingSet64/1MB,3)
                private_mib=[math]::Round($proc.PrivateMemorySize64/1MB,3)
            })
            $prevTime=$t; $prevCpu=$c
        }
    }
} finally {
    $csv=Join-Path $out 'samples.csv'
    $rows | Export-Csv -LiteralPath $csv -NoTypeInformation -Encoding UTF8
    $summary = @($rows | Group-Object phase | ForEach-Object {
        $group=$_.Group
        $seconds=($group | Measure-Object interval_s -Sum).Sum
        $weighted=0.0
        foreach ($sample in $group) { $weighted += $sample.normalized_cpu_pct * $sample.interval_s }
        [pscustomobject]@{
            phase=$_.Name; samples=$group.Count
            average_cpu_pct=[math]::Round($weighted/$seconds,3)
            peak_cpu_pct=($group | Measure-Object normalized_cpu_pct -Maximum).Maximum
            peak_working_set_mib=($group | Measure-Object working_set_mib -Maximum).Maximum
            peak_private_mib=($group | Measure-Object private_mib -Maximum).Maximum
        }
    })
    [pscustomobject]@{label=$Label; exe_sha256=$actual; logical_processors=$logical; os_version=[Environment]::OSVersion.Version.ToString(); seconds_per_phase=$SecondsPerPhase; summary=$summary} |
        ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $out 'summary.json') -Encoding UTF8
    Write-Host "Samples written to $out. Close CursorPets from its tray menu when finished."
}
