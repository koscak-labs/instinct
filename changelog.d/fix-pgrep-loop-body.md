### Fixed
- The `pgrep -A` fix now also fires in loops that count: a `$((n+1))` arithmetic counter no longer stops the command splitter, so `pgrep -f` / `pkill -0 -f` in the loop body (`... && break`, inside an `if`, after `cmd;`) gets `-A`. A one-off `pgrep -f` outside a loop is still left alone.
