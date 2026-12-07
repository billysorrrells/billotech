#!/usr/bin/env bash
# Oz — one command for every Oz component.
OZ="$(cd "$(dirname "$(readlink -f "$0" 2>/dev/null || echo "$0")")" && pwd)"
V="$OZ/vendor"; E="$OZ/envs"
[ -f "$OZ/oz.keys" ] && set -a && . "$OZ/oz.keys" && set +a
cmd="${1:-help}"; shift 2>/dev/null
py(){ "$E/$1/bin/python" "${@:2}"; }
need(){ [ -n "${!1:-}" ] || { echo "Oz: set $1 in $OZ/oz.keys"; exit 1; }; }
web(){ (command -v open >/dev/null && open "$1") || (command -v xdg-open >/dev/null && xdg-open "$1") || echo "$1"; }

case "$cmd" in
  harvester)  exec "$E/harvester/bin/theHarvester" "$@" ;;
  spiderfoot) cd "$V/spiderfoot" && exec "$E/spiderfoot/bin/python" sf.py "${@:--l 127.0.0.1:5001}" ;;
  recon)      exec "$E/recon/bin/python" "$V/recon-ng/recon-ng" "$@" ;;
  metagoofil) cd "$V/metagoofil" && exec "$E/metagoofil/bin/python" metagoofil.py "$@" ;;
  onion)      exec "$E/onion/bin/onionsearch" "$@" ;;
  nmap)       exec "$V/nmap/nmap" --datadir "$V/nmap" "$@" ;;
  masscan)    exec "$V/masscan/bin/masscan" "$@" ;;
  exif)       exec perl "$V/exiftool/exiftool" "$@" ;;
  shodan)     need SHODAN_API_KEY; "$E/core/bin/shodan" init "$SHODAN_API_KEY" >/dev/null 2>&1; exec "$E/core/bin/shodan" "$@" ;;
  censys)     need CENSYS_API_ID; exec "$E/core/bin/censys" "$@" ;;
  zoomeye)    need ZOOMEYE_API_KEY; "$E/zoomeye/bin/zoomeye" init -apikey "$ZOOMEYE_API_KEY" >/dev/null 2>&1; exec "$E/zoomeye/bin/zoomeye" "$@" ;;
  planet)     need PL_API_KEY; exec "$E/core/bin/planet" "$@" ;;
  sentinel|w3w|flights|intelx|hibp|dork|ahmia)
              exec "$E/core/bin/python" "$OZ/oz_tools.py" "$cmd" "$@" ;;
  framework)  cd "$V/OSINT-Framework" && echo "Oz framework → http://localhost:8000"; exec npm start ;;
  worldview)  cd "$V/worldview" && { [ -d node_modules ] || npm ci; } && { [ -d web/build ] || npm run build; } && exec npm start ;;
  open)       case "${1:-}" in
                maltego)       web "https://www.maltego.com/downloads/" ;;
                earth)         web "https://www.google.com/earth/about/versions/#earth-pro" ;;
                fr24)          web "https://www.flightradar24.com" ;;
                marinetraffic) web "https://www.marinetraffic.com" ;;
                worldview-web) web "https://worldview.earthdata.nasa.gov" ;;
                sentinel-web)  web "https://apps.sentinel-hub.com/eo-browser/" ;;
                bellingcat)    web "https://bellingcat.gitbook.io/toolkit" ;;
                foca)          echo "Windows build: $V/FOCA (open FOCA.sln in Visual Studio, SQL Server Express required)" ;;
                *) echo "oz open maltego|earth|fr24|marinetraffic|worldview-web|sentinel-web|bellingcat|foca" ;;
              esac ;;
  check)      cat "$OZ/logs/status" 2>/dev/null | sed 's/=ok/  ✔/;s/=fail/  ✘/'
              for k in SHODAN_API_KEY CENSYS_API_ID ZOOMEYE_API_KEY PL_API_KEY SH_CLIENT_ID W3W_API_KEY INTELX_API_KEY HIBP_API_KEY; do
                [ -n "${!k:-}" ] && echo "key $k  ✔" || echo "key $k  — not set"; done ;;
  keys)       "${EDITOR:-nano}" "$OZ/oz.keys" ;;
  *) cat <<'H'
Oz
  oz check                 component + key status
  oz keys                  edit API keys
  oz harvester -d DOMAIN -b all
  oz spiderfoot            web UI on http://127.0.0.1:5001
  oz recon                 console
  oz metagoofil -d DOMAIN -t pdf,docx -o out/
  oz onion "QUERY"
  oz nmap ARGS             oz masscan ARGS
  oz exif FILE
  oz shodan ARGS           oz censys ARGS           oz zoomeye ARGS
  oz planet ARGS           oz sentinel LON LAT [DAYS]
  oz w3w WORDS|LAT,LNG     oz flights [CALLSIGN]
  oz intelx TERM           oz hibp EMAIL
  oz dork DOMAIN           oz ahmia QUERY
  oz framework             oz worldview
  oz open maltego|earth|fr24|marinetraffic|worldview-web|sentinel-web|bellingcat|foca
H
esac
