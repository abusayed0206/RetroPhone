#!/bin/sh
# usage: boot.sh <model> <packdir> <mcu> <ppm> <eeprom-or-empty> [steps]
cd ~/dct3/nokia-dct3-emulator
P="/mnt/d/RetroPhone/resources/firmware/DCT3/$2"
OUT=${OUT:-/tmp}
EE=(); [ -n "$5" ] && EE=("EEPROM=$P/$5")
timeout 600 ./run "$1" boot ${6:-} "FW=$P/$3" "PPM=$P/$4" "${EE[@]}" "MODEL=${MODEL:-$1}" "LCDOUT=$OUT/$1.pgm" > "$OUT/$1.log" 2>&1
echo "exit $?"
grep -n -iE 'LCD framebuffer|saved|halt|fault|error|idle|model' "$OUT/$1.log" | head -20
sed -n '/=== LCD framebuffer/,/saved/p' "$OUT/$1.log" | head -60
