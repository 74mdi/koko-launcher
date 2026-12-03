# First run

On a fresh data folder the GUI opens a welcome page: add an offline profile or sign in with Microsoft, a note about Java (found on the computer or downloaded when a game needs it), and an import button for each Prism or MultiMC folder found. Finish (or any later start with instances present) skips it.

CLI twin: `koko setup [--offline-name NAME] [--import-all] [--done] [--json]`. Without flags it only reports state.

Tested: unit test for detection; a real CLI run (offline profile, import from a Prism-style folder with a fixture mmc-pack.json, done flag); a real GUI screenshot under Xvfb. Not tested: real Prism/MultiMC folders from those programs, Windows and macOS folder paths, a language step (English only by design).
