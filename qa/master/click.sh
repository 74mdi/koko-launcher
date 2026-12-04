#!/bin/bash
# click.sh <x> <y> - left-click on the game window
DISPLAY=:90 xdotool mousemove "$1" "$2" click 1
