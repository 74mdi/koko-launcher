# Doctor and diagnostics bundle

`koko doctor` checks the data folder, disk space, GPU, display, accounts, instances, mod files, Java, network and (on Linux with Bedrock set up) the mcpelauncher requirements. Every warning or failure prints a fix. Exit code is 1 when any check fails.

`koko doctor --bundle` runs the same checks and also writes a local zip to `<data>/doctor/koko-doctor-<time>.zip` with:

- `doctor.txt` - the check results and fixes
- `system.txt` - Koko version, OS, arch, data folder
- `settings.json` - the settings with secrets removed
- `instances.txt` - instance ids, names, versions, editions and loaders

Secrets are removed before anything is written: settings keys that look like tokens, passwords, keys or client ids become `<redacted>` (an empty value stays empty), `user:password@` in the proxy URL is masked, and the home path becomes `~`, the same redaction the crash-report bundle uses. Accounts, tokens and logs are never read for the bundle. The bundle is local only: Koko sends nothing anywhere. Share it yourself if you want help debugging.

Tested: unit tests cover the JSON redaction, the proxy scrub and the zip contents (secret value absent). The command was run for real on Linux: the zip contains the four files and `doctor.txt` matches the printed output. Not tested: reading the bundle on another machine (it is a plain zip).
