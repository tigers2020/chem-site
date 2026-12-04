# chem-site 를 DGX Spark 로 배포 (Windows PC 에서 실행)
#   1) 릴리스 빌드 → dist_release\
#   2) ~/.ssh/config 의 호스트 중 DGX Spark(aarch64 + GB10) 를 찾음  (또는 deploy_dgx.bat <별칭>)
#   3) 프로젝트를 ~/00-workspace/chem-site 로 옮긴 뒤 dist + server.py + install.sh 복사
#   4) DGX 에서 install.sh 실행 → systemd --user 서비스 등록 + linger(재부팅 후 자동 시작)
#   5) PC 에서 접속 확인
param([string]$HostAlias = "")
$ErrorActionPreference = 'Continue'
$ProgressPreference = 'SilentlyContinue'
$root = $PSScriptRoot
Start-Transcript -Path (Join-Path $root 'deploy_log.txt') -Force | Out-Null
function Fail($m) { Write-Host ""; Write-Host "DEPLOY_FAILED: $m" -ForegroundColor Red; Stop-Transcript | Out-Null; exit 1 }
function Step($m) { Write-Host ""; Write-Host "==== $m ====" -ForegroundColor Cyan }
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"

Step '1/5 릴리스 빌드'
# 개발 서버(trunk serve)가 켜져 있으면 빌드와 충돌하므로 종료
Get-Process trunk -ErrorAction SilentlyContinue | Stop-Process -Force
Set-Location $root
& trunk build --release --public-url / --dist dist_release 2>&1 | ForEach-Object { "$_" } | Select-Object -Last 5
if ($LASTEXITCODE -ne 0 -or -not (Test-Path (Join-Path $root 'dist_release\index.html'))) { Fail "trunk build" }
if (Select-String -Path (Join-Path $root 'dist_release\index.html') -Pattern 'autoreload' -Quiet) { Fail "dev build (autoreload) in dist_release" }

Step '2/5 DGX Spark 찾기'
$ssh = 'ssh'; $scp = 'scp'
$opts = @('-o', 'BatchMode=yes', '-o', 'ConnectTimeout=8')
# NVIDIA Sync 호스트를 먼저 본다 (User=tigers2020 + nvsync.key).
$prefer = @('DGX_Spark', 'dgx_spark', 'tigers2020@spark-4a04.local', 'tigers2020@spark-4a04')
if ($HostAlias -eq "") {
    $cfg = Join-Path $env:USERPROFILE '.ssh\config'
    $cands = @()
    if (Test-Path $cfg) {
        $cands = Select-String -Path $cfg -Pattern '^\s*Host\s+(.+)$' | ForEach-Object { $_.Matches[0].Groups[1].Value -split '\s+' } |
            Where-Object { $_ -and $_ -notmatch '[\*\?!]' } | Select-Object -Unique
    }
    $cands = @($prefer + $cands) | Select-Object -Unique
    Write-Host "후보: $($cands -join ', ')"
    $found = @()
    foreach ($h in $cands) {
        $info = & $ssh @opts $h "uname -m; hostname; nvidia-smi --query-gpu=name --format=csv,noheader 2>/dev/null | head -1" 2>$null
        $txt = ($info -join ' ')
        Write-Host ("  {0,-36} {1}" -f $h, $(if ($txt) { $txt } else { '(접속 안 됨)' }))
        if ($txt -match 'aarch64' -and ($txt -match 'GB10|DGX|Spark|spark-')) { $found += $h }
    }
    if ($found.Count -eq 0) { Fail "DGX Spark SSH 실패 → deploy_dgx.bat DGX_Spark 또는 tigers2020@spark-4a04.local" }
    $HostAlias = $found[0]
}
# 이름 해석이 안 되면 mDNS(.local) 로도 시도
$tried = @()
foreach ($h in @($HostAlias, "$HostAlias.local")) {
    if ($h -like '*.local.local') { continue }
    $tried += $h
    & $ssh @opts $h "true" 2>$null
    if ($LASTEXITCODE -eq 0) { $HostAlias = $h; break }
    $HostAlias = $null
}
if (-not $HostAlias) { Fail "SSH 키 접속 실패: $($tried -join ', ') — NVIDIA Sync 키/계정(tigers2020) 확인" }
Write-Host "대상: $HostAlias"

Step '3/5 파일 복사'
# 프로젝트는 홈 루트가 아니라 ~/00-workspace/chem-site 에 둔다.
# 예전에 ~/chem-site 또는 홈 디렉터리 자체에 풀어 둔 체크아웃이 있으면 먼저 옮긴다.
$migrate = @'
set -eu
mkdir -p "$HOME/00-workspace"
if [ -d "$HOME/chem-site" ] && [ ! -e "$HOME/00-workspace/chem-site" ]; then
  mv "$HOME/chem-site" "$HOME/00-workspace/chem-site"
fi
top=$(git -C "$HOME" rev-parse --show-toplevel 2>/dev/null || true)
origin=$(git -C "$HOME" remote get-url origin 2>/dev/null || true)
if [ "$top" = "$HOME" ] && printf '%s' "$origin" | grep -q 'chem-site'; then
  dest="$HOME/00-workspace/chem-site"
  mkdir -p "$dest"
  git -C "$HOME" ls-files -z | while IFS= read -r -d '' f; do
    mkdir -p "$dest/$(dirname "$f")"
    if [ -e "$HOME/$f" ]; then mv "$HOME/$f" "$dest/$f"; fi
  done
  if [ -d "$HOME/.git" ] && [ ! -e "$dest/.git" ]; then mv "$HOME/.git" "$dest/.git"; fi
fi
mkdir -p "$HOME/00-workspace/chem-site"
rm -rf "$HOME/00-workspace/chem-site/dist_new"
'@
& $ssh @opts $HostAlias $migrate
if ($LASTEXITCODE -ne 0) { Fail "move into ~/00-workspace/chem-site" }
& $scp -q -r -o BatchMode=yes (Join-Path $root 'dist_release') "${HostAlias}:00-workspace/chem-site/dist_new"
if ($LASTEXITCODE -ne 0) { Fail "scp dist" }
& $scp -q -o BatchMode=yes (Join-Path $root 'dgx\server.py') (Join-Path $root 'dgx\install.sh') "${HostAlias}:00-workspace/chem-site/"
if ($LASTEXITCODE -ne 0) { Fail "scp scripts" }
& $ssh @opts $HostAlias "cd ~/00-workspace/chem-site && rm -rf dist && mv dist_new dist && chmod +x install.sh server.py && ls dist"

Step '4/5 서비스 등록 (sudo 비밀번호를 물으면 이 창에 입력)'
& $ssh -t $HostAlias "bash ~/00-workspace/chem-site/install.sh"
$res = & $ssh @opts $HostAlias "cat ~/00-workspace/chem-site/deploy_result.txt" 2>$null
$res | ForEach-Object { Write-Host "  $_" }
if (-not ($res -match 'DEPLOY_OK')) { Fail "install.sh (위 결과 참고)" }
$port = (($res | Where-Object { $_ -like 'PORT=*' }) -replace 'PORT=', '').Trim()

Step '5/5 PC 에서 접속 확인'
$hn = ((& $ssh -G $HostAlias) | Where-Object { $_ -like 'hostname *' }) -replace '^hostname ', ''
$ips = (($res | Where-Object { $_ -like 'IPS=*' }) -replace 'IPS=', '').Split(',') | Where-Object { $_ -match '^\d+\.\d+\.\d+\.\d+$' }
$ok = $null
foreach ($h in @($hn) + $ips) {
    if (-not $h) { continue }
    $url = "http://${h}:$port/"
    try {
        $r = Invoke-WebRequest -Uri $url -UseBasicParsing -TimeoutSec 5
        if ($r.StatusCode -eq 200) { $ok = $url; break }
    } catch { Write-Host "  $url → $($_.Exception.Message)" }
}
if ($ok) {
    Write-Host ""
    Write-Host "DEPLOY_OK  $ok" -ForegroundColor Green
    Set-Content -Path (Join-Path $root 'dgx_url.txt') -Value $ok -Encoding UTF8
} else {
    Write-Host ""
    Write-Host "DEPLOY_OK_ON_DGX  서비스는 DGX에서 동작하지만 PC에서 포트 $port 접속 실패 (방화벽/네트워크 확인)" -ForegroundColor Yellow
}
Stop-Transcript | Out-Null
