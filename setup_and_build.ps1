# Probably Stolen chem-site: Rust 설치 + WASM 빌드 (Windows)
# 하는 일:
#   1) cargo가 없으면 rustup 공식 설치 파일(static.rust-lang.org)로 Rust 설치
#      - Visual Studio C++ Build Tools가 있으면 MSVC, 없으면 GNU 툴체인 (VS 설치 불필요)
#   2) wasm32-unknown-unknown 타깃 추가
#   3) trunk가 없으면 GitHub 공식 릴리스의 Windows 바이너리 설치 (실패 시 cargo install)
#   4) trunk build --release  →  dist\ 생성
# 모든 출력은 build_log.txt 에 기록됨.

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = $PSScriptRoot
$log = Join-Path $root 'build_log.txt'
Start-Transcript -Path $log -Force | Out-Null

function Step($msg) { Write-Host ""; Write-Host "==== $msg ====" -ForegroundColor Cyan }

try {
    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    $env:Path = "$cargoBin;$env:Path"

    Step '1/4 Rust'
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Write-Host "이미 설치됨: $(cargo --version)"
    } else {
        $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
        $hasMsvc = $false
        if (Test-Path $vswhere) {
            $p = & $vswhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
            if ($p) { $hasMsvc = $true }
        }
        $hostTriple = if ($hasMsvc) { 'x86_64-pc-windows-msvc' } else { 'x86_64-pc-windows-gnu' }
        Write-Host "MSVC Build Tools: $hasMsvc  → 툴체인 $hostTriple"
        $init = Join-Path $env:TEMP 'rustup-init.exe'
        Invoke-WebRequest -Uri 'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe' -OutFile $init -UseBasicParsing
        & $init -y --default-toolchain stable --default-host $hostTriple --profile minimal
        if ($LASTEXITCODE -ne 0) { throw "rustup-init 실패 (exit $LASTEXITCODE)" }
        Write-Host "설치 완료: $(cargo --version)"
    }

    Step '2/4 wasm32 타깃'
    rustup target add wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { throw "wasm32 타깃 추가 실패" }

    Step '3/4 Trunk'
    if (Get-Command trunk -ErrorAction SilentlyContinue) {
        Write-Host "이미 설치됨: $(trunk --version)"
    } else {
        $ok = $false
        try {
            $zip = Join-Path $env:TEMP 'trunk.zip'
            Invoke-WebRequest -Uri 'https://github.com/trunk-rs/trunk/releases/latest/download/trunk-x86_64-pc-windows-msvc.zip' -OutFile $zip -UseBasicParsing
            Expand-Archive -Path $zip -DestinationPath $cargoBin -Force
            if (Get-Command trunk -ErrorAction SilentlyContinue) { $ok = $true; Write-Host "바이너리 설치: $(trunk --version)" }
        } catch { Write-Host "릴리스 바이너리 실패: $_ → cargo install 로 대체" }
        if (-not $ok) {
            cargo install trunk --locked
            if ($LASTEXITCODE -ne 0) { throw "trunk 설치 실패" }
        }
    }

    Step '4/4 빌드'
    Set-Location $root
    trunk build --release --public-url ./
    if ($LASTEXITCODE -ne 0) { throw "trunk build 실패" }
    Get-ChildItem (Join-Path $root 'dist') | Format-Table Name, Length
    Write-Host ""
    Write-Host "BUILD_OK  — dist\ 폴더 생성 완료. 로컬 실행: serve.bat" -ForegroundColor Green
}
catch {
    Write-Host ""
    Write-Host "BUILD_FAILED: $_" -ForegroundColor Red
}
finally {
    Stop-Transcript | Out-Null
}
