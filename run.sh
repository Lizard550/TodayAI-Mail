#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

BIN="target/release/todaygmail-bot"

build() {
  cargo build --release 2>/dev/null
}

case "${1:-run}" in
  build)      build ;;
  run)        [[ -x "$BIN" ]] || build ; exec "$BIN" run ;;
  login|login-verify|accounts|list|refresh|remove|inbox|get|connect|disconnect|backup|restore|audit|model|probe)
              [[ -x "$BIN" ]] || build ; exec "$BIN" "$@" ;;
  tunnel)     [[ -x "$BIN" ]] || build ; exec "$BIN" tunnel start ;;
  status)     [[ -x "$BIN" ]] || build ; exec "$BIN" tunnel status ;;
  bg)         [[ -x "$BIN" ]] || build ; nohup "$BIN" run > todaygmail.log 2>&1 & echo "started in background, log todaygmail.log" ;;
  screen)     [[ -x "$BIN" ]] || build ; command -v screen >/dev/null && screen -S todaygmail "$BIN" run || echo "screen is not installed" ;;
  stop)
              if [[ "${2:-}" == "tunnel" ]]; then
                [[ -x "$BIN" ]] || build
                exec "$BIN" tunnel stop
              fi
              pkill -f "$BIN run" && echo "today gmail stopped" || echo "no today gmail process was running" ;;
  kill)
              if [[ "${2:-}" == "tunnel" ]]; then
                [[ -x "$BIN" ]] || build
                exec "$BIN" tunnel stop
              fi
              pkill -f "$BIN run" && echo "today gmail stopped" || echo "no today gmail process was running" ;;
  *)          echo "usage: ./run.sh build|run|login|login-verify|accounts|list|refresh|remove|inbox|get|connect|disconnect|backup|restore|audit|model|probe|tunnel|status|bg|screen|stop|kill [tunnel]" ;;
esac
