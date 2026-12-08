#!/bin/bash
# usage: update.sh <nom> <disable:0|1> <secondes>  — observe une mise à jour d'une vieille copie
SPIKE="$HOME/Library/Application Support/claude-profile-spike"; N=$1; D="$SPIKE/$N"
APP="$SPIKE/apps.noindex/Claude $N.app"
mkdir -p "$D" "$D-3p" "$SPIKE/config"; chmod 700 "$D-3p"
cp -cR /Applications/Claude-Gateway.noindex/Claude-Gateway.app "$APP"
spike/out/seticon "$APP/Contents/Resources/electron.icns" "$APP" "$PWD/spike/out/i.png"
bash spike/gateway.sh "$D-3p"
if [ "$2" = 1 ]; then python3 -I -c "
import json,glob,sys
for f in glob.glob(glob.escape(sys.argv[1])+'/configLibrary/*-*.json'):
    d=json.load(open(f)); d['disableAutoUpdates']=True; json.dump(d,open(f,'w'))" "$D-3p"; fi
open -n --env CLAUDE_CONFIG_DIR="$SPIKE/config" "$APP" --args --user-data-dir="$D"
last=""
for ((i=0;i<$3;i++)); do
  s="$(plutil -extract CFBundleShortVersionString raw "$APP/Contents/Info.plist" 2>&1 | head -1) icone=$(ls "$APP" 2>/dev/null | grep -c Icon) | $(ps -axww -o pid=,command= | grep -F "Claude $N.app/Contents/MacOS/Claude" | grep -v -e grep | sed "s|$HOME|~|g" | cut -c1-230)"
  [ "$s" = "$last" ] || { echo "t=$i $s"; last="$s"; }
  for p in $(pgrep -f "Claude $N.app/Contents/MacOS/Claude\$"); do echo "t=$i ÉGARÉE $p -> fermeture $(spike/out/quit "$p")"; done
  sleep 1
done
