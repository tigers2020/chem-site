# MSVC Build Tools 설치 → Rust MSVC 툴체인으로 전환 → WASM 빌드
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = $PSScriptRoot
Start-Transcript -Path (Join-Path $root 'build_log.txt') -Force | Out-Null
function Step($m) { Write-Host ""; Write-Host "==== $m ====" -ForegroundColor Cyan }

try {
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    function Has-Msvc { if (Test-Path $vswhere) { [bool](& $vswhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath) } else { $false } }

    Step '1/4 Visual Studio Build Tools 2022 (C++)'
    if (Has-Msvc) {
        Write-Host '이미 설치됨'
    } else {
        Write-Host '설치 중... (10~20분, UAC 창이 뜨면 "예")'
        winget install --id Microsoft.VisualStudio.2022.BuildTools -e --source winget `
            --accept-package-agreements --accept-source-agreements `
            --override "--passive --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
        if (-not (Has-Msvc)) { throw "Build Tools 설치 확인 실패 (winget exit $LASTEXITCODE)" }
        Write-Host '설치 완료'
    }

    Step '2/4 Rust MSVC 툴체인으로 전환'
    rustup set default-host x86_64-pc-windows-msvc
    rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal
    rustup default stable-x86_64-pc-windows-msvc
    rustup target add wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { throw "툴체인 전환 실패" }
    rustc -vV

    Step '3/4 이전 GNU 빌드 산출물 정리'
    Set-Location $root
    if (Test-Path (Join-Path $root 'target')) { cargo clean }

    Step '4/4 빌드'
    $ErrorActionPreference = 'Continue'
    & trunk build --release --public-url ./ 2>&1 | ForEach-Object { "$_" } | Tee-Object -FilePath (Join-Path $root 'trunk_log.txt')
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($code -ne 0) { throw "trunk build 실패 (자세한 내용: trunk_log.txt)" }
    Get-ChildItem (Join-Path $root 'dist') | Format-Table Name, Length
    Write-Host ""
    Write-Host "BUILD_OK  — dist\ 생성 완료. 로컬 실행: serve.bat" -ForegroundColor Green
}
catch {
    Write-Host ""
    Write-Host "BUILD_FAILED: $_" -ForegroundColor Red
}
finally { Stop-Transcript | Out-Null }
