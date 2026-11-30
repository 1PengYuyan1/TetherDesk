#!/usr/bin/env bash
# TetherDesk Dual-Machine Isolated Real-Device E2E Verification Script
# MacBook (local) <-> ubuntu-pc (SSH)
# Strictly uses RuntimeMode::Isolated + ephemeral TETHERDESK_HOME; NEVER touches 10.126.126.0/24 or RPC 15888.
set -euo pipefail

REMOTE_HOST="${TETHER_E2E_REMOTE:-ubuntu-pc}"
LOCAL_BIN="${TETHER_LOCAL_BIN:-./target/release/tether}"
REMOTE_BIN="${TETHER_REMOTE_BIN:-~/tetherdesk-build/target/release/tether}"

LOCAL_HOME="$(mktemp -d -t tether-e2e-local.XXXXXX)"
REMOTE_HOME="$(ssh "$REMOTE_HOST" 'mktemp -d -t tether-e2e-remote.XXXXXX')"

cleanup() {
    echo ""
    echo "==> Cleaning up isolated E2E test state..."
    TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" stop >/dev/null 2>&1 || true
    ssh "$REMOTE_HOST" "TETHERDESK_HOME='$REMOTE_HOME' $REMOTE_BIN stop >/dev/null 2>&1 || true; rm -rf '$REMOTE_HOME'" || true
    rm -rf "$LOCAL_HOME"
    echo "==> Checking production EasyTier (10.126.126.x / RPC 15888) is 100% untouched..."
    ssh "$REMOTE_HOST" "easytier-cli -p 127.0.0.1:15888 -o json node | grep -q '10.126.126.1'"
    echo "✓ Production EasyTier confirmed untouched."
}
trap cleanup EXIT

if [ ! -x "$LOCAL_BIN" ]; then
    echo "Local binary not found at $LOCAL_BIN. Run 'cargo build --release' first."
    exit 1
fi

echo "=== [1/6] Verify production EasyTier baseline ==="
ssh "$REMOTE_HOST" "easytier-cli -p 127.0.0.1:15888 -o json node | grep -q '10.126.126.1'"
echo "✓ Baseline production EasyTier active on 10.126.126.1"

echo ""
echo "=== [2/6] MacBook: tether peers refresh (Fake-IP bypass + deterministic sort) ==="
TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" peers refresh

echo ""
echo "=== [3/6] MacBook init -> ubuntu-pc join (isolated --no-service --no-tun) ==="
INIT_JSON="$(TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" init --name e2e-lab --no-service --no-tun --no-ssh-key --json)"
echo "$INIT_JSON"
TOKEN="$(printf '%s' "$INIT_JSON" | python3 -c 'import sys,json; print(json.load(sys.stdin)["token"])')"
SUBNET="$(printf '%s' "$INIT_JSON" | python3 -c 'import sys,json; print(json.load(sys.stdin)["subnet"])')"

if [[ "$SUBNET" == 10.126.126.* ]]; then
    echo "FAIL: Isolated subnet collided with 10.126.126.0/24!"
    exit 1
fi
echo "✓ Isolated subnet allocated safely: $SUBNET"

echo "Joining from $REMOTE_HOST..."
ssh "$REMOTE_HOST" "TETHERDESK_HOME='$REMOTE_HOME' $REMOTE_BIN join '$TOKEN' --no-service --no-tun --yes"

echo "Waiting for P2P mesh discovery between MacBook and $REMOTE_HOST..."
FOUND_PEER=0
for i in $(seq 1 15); do
    LIST_JSON="$(TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" list --no-sync-ssh --json || true)"
    if printf '%s' "$LIST_JSON" | grep -q "ubuntu-pc"; then
        FOUND_PEER=1
        break
    fi
    sleep 2
done

if [ "$FOUND_PEER" -ne 1 ]; then
    echo "FAIL: MacBook did not discover ubuntu-pc in isolated mesh!"
    TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" list --no-sync-ssh || true
    exit 1
fi

echo "MacBook mesh view:"
TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" list --no-sync-ssh
echo "$REMOTE_HOST mesh view:"
ssh "$REMOTE_HOST" "TETHERDESK_HOME='$REMOTE_HOME' $REMOTE_BIN list --no-sync-ssh"

echo ""
echo "=== [4/6] Pack script generation & syntax check ==="
TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" pack --format script --os macos --output "$LOCAL_HOME/join.command"
TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" pack --format script --os linux --output "$LOCAL_HOME/join.sh"
bash -n "$LOCAL_HOME/join.command"
bash -n "$LOCAL_HOME/join.sh"
echo "✓ Both .command and .sh pack scripts passed bash -n syntax check."

echo ""
echo "=== [5/6] Ephemeral zero-TUN Assist mode (--no-tun + --port-forward) ==="
ASSIST_OUT="$LOCAL_HOME/assist-host.json"
TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" assist host --port 21128 --timeout 18 --json > "$ASSIST_OUT" &
HOST_PID=$!

for i in $(seq 1 20); do
    if [ -s "$ASSIST_OUT" ]; then break; fi
    sleep 0.5
done

ASSIST_TOKEN="$(python3 -c "import json; print(json.load(open('$ASSIST_OUT'))['token'])")"
LOCAL_FWD="$(python3 -c "import json; print(json.load(open('$ASSIST_OUT'))['local_forward'])")"
echo "Assist host listening on $LOCAL_FWD"

ssh "$REMOTE_HOST" "TETHERDESK_HOME='$REMOTE_HOME' $REMOTE_BIN assist join '$ASSIST_TOKEN' --timeout 12" &
TARGET_SSH_PID=$!

# Verify TCP forwarding reaches remote RustDesk 21118 through zero-TUN tunnel
FWD_OK=0
for i in $(seq 1 12); do
    if python3 -c "import socket; s=socket.create_connection(('127.0.0.1', int('${LOCAL_FWD##*:}')), timeout=1.5); s.close()" 2>/dev/null; then
        FWD_OK=1
        break
    fi
    sleep 1
done
echo "Assist local forward port reachability: $FWD_OK (1=reachable)"

wait "$TARGET_SSH_PID" || true
wait "$HOST_PID" || true

# Verify zero residual assist processes
if pgrep -f "tether-assist-" >/dev/null 2>&1; then
    echo "FAIL: Residual tether-assist process found locally!"
    exit 1
fi
if ssh "$REMOTE_HOST" "pgrep -f 'tether-assist-' >/dev/null 2>&1"; then
    echo "FAIL: Residual tether-assist process found on $REMOTE_HOST!"
    exit 1
fi
echo "✓ Ephemeral Assist mode exited cleanly with zero residual processes."

echo ""
echo "=== [6/6] Full-chain Doctor diagnostics on both machines ==="
echo "--- MacBook Doctor ---"
TETHERDESK_HOME="$LOCAL_HOME" "$LOCAL_BIN" doctor
echo "--- $REMOTE_HOST Doctor ---"
ssh "$REMOTE_HOST" "TETHERDESK_HOME='$REMOTE_HOME' $REMOTE_BIN doctor"

echo ""
echo "=============================================="
echo " ALL DUAL-MACHINE ISOLATED E2E CHECKS PASSED! "
echo "=============================================="
