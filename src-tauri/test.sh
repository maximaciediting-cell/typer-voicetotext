#!/bin/bash
cargo build
cargo run &
PID=$!
sleep 5
osascript -e 'tell application "System Events" to key code 49 using {control down, shift down}'
sleep 2
osascript -e 'tell application "System Events" to key code 49 using {control down, shift down}'
sleep 5
kill $PID
