# Background tasks bar

A launch (which downloads the game, libraries, assets and Java) runs off the UI thread and shows a bar at the top of every page: files done and total, pause or resume, cancel. After a failure or cancel the bar offers retry and dismiss.

How it works: `koko_download::PauseGate` and the cancel token are shared with the download engine. Pause takes effect before the next file and between chunks. A connection idle for long may be dropped by the server; the engine then resumes from the partial file on retry. Cancel works while paused.

Tested: two engine unit tests (pause holds until resumed, cancel works while paused), and a real GUI run under Xvfb: a launch of a vanilla 1.20.4 instance with an empty cache. Paused at 815/3844 files and the count stayed at 815 for 5 seconds, resume went on to 2442, cancel stopped it and showed the retry bar. Not tested: clicking retry, a task list for several tasks at once (the bar shows the launch only), pause/cancel for modpack import and other downloads (they are CLI or have no bar yet), a CLI twin (a CLI run is its own process; Ctrl+C cancels it).

## Modpack installs

Installing a modpack from browse or the new-instance view runs through the same task bar as launches: title, file progress, pause/resume and cancel. Tested end to end with the Adrenaline pack (installed, instance created and selected); the bar itself is the one verified on launches. The progress bar mid-install was not captured visually (the test pack finished in seconds).
