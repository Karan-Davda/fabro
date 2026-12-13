#!/bin/sh
# Write our PID so the test can verify we are killed.
if [ -n "$FABRO_PID_FILE" ]; then
    echo $$ > "$FABRO_PID_FILE"
fi
sleep 9999
