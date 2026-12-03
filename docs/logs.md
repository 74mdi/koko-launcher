# Logs

The logs tab lists an instance's `.log` files (newest first) and shows the selected one. It auto-refreshes every 2 s; a file that has not changed is not reloaded, so a text selection in progress survives the refresh. `copy` copies the shown log; while the game runs a live tail panel shows the last lines with its own `copy`.

Forge installs sometimes dump raw log4j XML events (`<log4j:Event logger="..." timestamp="1796339663208" ...>`). Koko parses those into readable lines (`[23:14:23] [ModDiscoverer/INFO] ...`, local time) and leaves every other line untouched. Tested with a fixture latest.log (Xvfb screenshot g15); the parser is unit tested in koko-core.
