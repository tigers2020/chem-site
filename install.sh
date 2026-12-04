#!/usr/bin/env bash
# DGX Spark 에서 실행: chem-site 를 systemd --user 서비스로 등록하고 재부팅 후에도 유지(linger)
set -euo pipefail
APP="/home/tigers2020/00-workspace/chem-site"
RESULT="$APP/deploy_result.txt"
: > "$RESULT"
say() { echo "$*"; echo "$*" >> "$RESULT"; }

port_free() { ! ss -ltnH "sport = :$1" | grep -q .; }

# 포트: 재배포면 기존 포트 유지, 처음이면 8787부터 빈 포트
if [ -f "$APP/port" ]; then
  PORT="$(cat "$APP/port")"
else
  PORT=""
  for p in 8787 8788 8789 8790 8791 8792; do
    if port_free "$p"; then PORT="$p"; break; fi
  done
  [ -n "$PORT" ] || { say "DEPLOY_FAILED no free port in 8787-8792"; exit 1; }
  echo "$PORT" > "$APP/port"
fi
say "PORT=$PORT"

command -v python3 >/dev/null || { say "DEPLOY_FAILED python3 not found"; exit 1; }
[ -f "$APP/dist/index.html" ] || { say "DEPLOY_FAILED dist/index.html missing"; exit 1; }

UNIT_DIR="$HOME/.config/systemd/user"
mkdir -p "$UNIT_DIR"
cat > "$UNIT_DIR/chem-site.service" <<UNIT
[Unit]
Description=Probably Stolen chemistry calculator (static site, port $PORT)
After=network-online.target

[Service]
ExecStart=/usr/bin/env python3 $APP/server.py --port $PORT --dir $APP/dist
Restart=always
RestartSec=3

[Install]
WantedBy=default.target
UNIT

systemctl --user daemon-reload
systemctl --user enable chem-site.service >/dev/null
systemctl --user restart chem-site.service
say "SERVICE=$(systemctl --user is-active chem-site.service)"

# 로그아웃·재부팅 후에도 user 서비스가 돌도록
if [ "$(loginctl show-user "$USER" -p Linger --value 2>/dev/null || echo no)" != "yes" ]; then
  loginctl enable-linger "$USER" 2>/dev/null || {
    echo ">> 재부팅 후 자동 실행(linger) 설정에 sudo 비밀번호가 필요합니다."
    sudo loginctl enable-linger "$USER"
  }
fi
say "LINGER=$(loginctl show-user "$USER" -p Linger --value 2>/dev/null || echo unknown)"

# 방화벽(ufw)이 켜져 있으면 포트 열기
if command -v ufw >/dev/null && systemctl is-active --quiet ufw; then
  if sudo -n true 2>/dev/null || { echo ">> 방화벽에 포트 $PORT 를 열려면 sudo 비밀번호가 필요합니다."; true; }; then
    sudo ufw allow "$PORT/tcp" comment 'chem-site' >/dev/null && say "UFW=allowed $PORT/tcp" || say "UFW=failed"
  fi
else
  say "UFW=inactive"
fi

sleep 1
if curl -fsS "http://127.0.0.1:$PORT/" | grep -q "<html"; then
  say "LOCAL_HTTP=ok"
else
  say "DEPLOY_FAILED local http check"; exit 1
fi
if curl -fsSI "http://127.0.0.1:$PORT/$(ls "$APP/dist" | grep '\.wasm$' | head -1)" | grep -qi "application/wasm"; then
  say "WASM_MIME=ok"
fi
say "IPS=$(hostname -I 2>/dev/null | tr ' ' ',')"
say "DEPLOY_OK"
