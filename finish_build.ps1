# trunk의 자체 다운로드가 이 PC의 DNS에서 막혀서, wasm-bindgen을 PowerShell로 직접 받아 설치한 뒤 빌드
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = $PSScriptRoot
Start-Transcript -Path (Join-Path $root 'build_log.txt') -Force | Out-Null
try {
    $bin = Join-Path $env:USERPROFILE '.cargo\bin'
    $env:Path = "$bin;$env:Path"
    $ver = '0.2.130'   # Cargo.lock 의 wasm-bindgen 버전과 일치해야 함
    Write-Host "==== 1/2 wasm-bindgen $ver ===="
    $have = (Get-Command wasm-bindgen -ErrorAction SilentlyContinue) -and ((wasm-bindgen --version) -match [regex]::Escape($ver))
    if (-not $have) {
        $name = "wasm-bindgen-$ver-x86_64-pc-windows-msvc"
        $tgz = Join-Path $env:TEMP "$name.tar.gz"
        Invoke-WebRequest -Uri "https://github.com/rustwasm/wasm-bindgen/releases/download/$ver/$name.tar.gz" -OutFile $tgz -UseBasicParsing
        $out = Join-Path $env:TEMP $name
        if (Test-Path $out) { Remove-Item $out -Recurse -Force }
        tar -xzf $tgz -C $env:TEMP
        Copy-Item (Join-Path $out '*.exe') $bin -Force
    }
    wasm-bindgen --version

    Write-Host "==== 2/2 trunk build ===="
    Set-Location $root
    $ErrorActionPreference = 'Continue'
    & trunk build --release --public-url ./ 2>&1 | ForEach-Object { "$_" } | Tee-Object -FilePath (Join-Path $root 'trunk_log.txt')
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($code -ne 0) { throw "trunk build 실패 (trunk_log.txt 참고)" }
    Get-ChildItem (Join-Path $root 'dist') | Format-Table Name, Length
    Write-Host "BUILD_OK" -ForegroundColor Green
}
catch { Write-Host "BUILD_FAILED: $_" -ForegroundColor Red }
finally { Stop-Transcript | Out-Null }
