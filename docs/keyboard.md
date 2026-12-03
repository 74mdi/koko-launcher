# Keyboard, search and accessibility

- Ctrl+K opens the command palette. It now also searches settings: type "memory", "java", "discord", "curseforge", "bedrock" and so on, press Enter, and Koko opens the page or tab where that setting lives.
- Up/Down, Enter, Esc, Ctrl+1/2/3 (pages), Ctrl+N (new instance), Ctrl+Enter (launch).

Tested: a real GUI run under Xvfb (palette filtered "memory", Enter opened the options tab).

Not done, honestly:
- Screen reader support. The GUI toolkit (iced 0.14) does not expose an accessibility tree, so there are no screen reader labels. This is a toolkit limit, not a setting.
- A full keyboard-only walk through every page and a check of Tab order.
- Settings search jumps to the page; it does not highlight the field or filter the page itself.
