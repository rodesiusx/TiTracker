#!/bin/bash
# Writes small copies of the pictures in the log, for when only the log can be read.
cd "$RUNNER_TEMP/shots" || exit 0
command -v magick > /dev/null || command -v convert > /dev/null || { sudo apt-get update -qq; sudo apt-get install -y -qq imagemagick > /dev/null; }
command -v magick > /dev/null && tool="magick" || tool="convert"
for f in */*.png; do
  echo "PICTURE $f $($tool "$f" -resize '900x1100>' -quality 70 jpg:- | base64 | tr -d '\r\n')"
done
