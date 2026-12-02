param(
    [switch]$ForceBuild,
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$XtaskArgs
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path $PSScriptRoot -Parent
$exeDebug = Join-Path $repoRoot "target\debug\xtask.exe"
$exeRelease = Join-Path $repoRoot "target\release\xtask.exe"
$exe = $exeDebug

function Test-XtaskBinaryFresh {
    param(
        [string]$Root,
        [string]$ExePath
    )
    if (-not (Test-Path $ExePath)) { return $false }
    $exeUtc = (Get-Item $ExePath).LastWriteTimeUtc

    foreach ($topRel in @("Cargo.toml", "Cargo.lock", ".cargo\config.toml")) {
        $p = Join-Path $Root $topRel
        if ((Test-Path $p) -and ((Get-Item $p).LastWriteTimeUtc -gt $exeUtc)) {
            return $false
        }
    }

    $cratesDir = Join-Path $Root "crates"
    if (Test-Path $cratesDir) {
        $newestSource = Get-ChildItem -Path $cratesDir -Recurse -File -Include "*.rs", "Cargo.toml" -ErrorAction SilentlyContinue |
            Sort-Object LastWriteTimeUtc -Descending |
            Select-Object -First 1
        if ($newestSource -and ($newestSource.LastWriteTimeUtc -gt $exeUtc)) {
            return $false
        }
    }
    return $true
}

if (($XtaskArgs -contains "--deep") -and (Test-XtaskBinaryFresh -Root $repoRoot -ExePath $exeRelease)) {
    $exe = $exeRelease
}

if ($ForceBuild -or (-not (Test-XtaskBinaryFresh -Root $repoRoot -ExePath $exe))) {
    Write-Host "[run_xtask] Source newer than xtask.exe -> compiling xtask (-j 1)..." -ForegroundColor Yellow
    & cargo build --manifest-path $manifest -j 1 -p xtask
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
else {
    $cmdPreview = if ($XtaskArgs -and $XtaskArgs.Count -gt 0) { $XtaskArgs -join " " } else { "(no args)" }
    Write-Host "[run_xtask] Fresh binary hit (0 Slot0 wait) -> xtask.exe $cmdPreview" -ForegroundColor Cyan
}

if ($XtaskArgs -and $XtaskArgs.Count -gt 0) {
    & $exe @XtaskArgs
    exit $LASTEXITCODE
}
