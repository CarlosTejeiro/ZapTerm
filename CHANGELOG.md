# Changelog

All notable changes to ZapTerm will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

ZapTerm continues ZAPX, which is frozen at 0.42.1; its history is in the
[ZAPX changelog](https://github.com/CarlosTejeiro/zapx/blob/main/CHANGELOG.md).

## [1.9.28] - 2026-12-22

### Fixed
- **Microsoft Store version: the taskbar icon no longer sits on a coloured
  square.** The package lacked the icon variants Windows uses on the taskbar,
  in Start and in Alt+Tab, so it shrank the icon and drew the accent colour
  behind it. The GitHub installers were not affected.

## [1.9.27] - 2026-12-22

### Fixed
- **The New / Edit Session dialog no longer scrolls sideways.** A long
  folder or vault entry name made its column wider than the dialog, so the
  form had to be scrolled left and right. Long names are now cut off inside
  their field, and the dialog is a little wider (48rem, was 42rem).

## [1.9.26] - 2026-12-21

### Added
- **Closing tabs without being asked.** The question shown when closing a
  tab with a connected SSH, Telnet or serial session now has a
  "Close, don't ask again" button, and Settings → SSH has a checkbox,
  "Ask before closing a tab with a connected session", to turn the
  question off or back on. It applies to closing one tab and to Close
  others / Close to the right.

## [1.9.25] - 2026-12-21

### Changed
- **The last tab can be closed.** Closing it leaves the window empty, with a
  New local tab button (and its shortcut, Ctrl+Shift+T by default); opening
  a session from the sidebar works too. The command lists and the status
  bar are hidden while no tab is open.

## [1.9.24] - 2026-12-21

### Added
- **Open every session in a folder at once.** A folder in the sidebar now
  has a ▶ button (shown on hover, next to its count): it opens each session
  in the folder and its subfolders in its own tab, in sidebar order.

## [1.9.23] - 2026-12-21

### Added
- **Close other tabs, or the tabs to the right.** Right-clicking a tab now
  offers Close, Close others and Close to the right, as in VS Code. If any
  of the tabs being closed has a remote session still connected, one
  question lists them before anything closes.

### Fixed
- **Escape closes a tab's right-click menu.**

## [1.9.22] - 2026-12-21

### Changed
- **The terminal font is 12px by default** (was 14px). This applies to new
  installs; an existing install keeps the size it has, which can be changed
  in Settings → Terminal → Size.

## [1.9.21] - 2026-12-20

### Fixed
- **macOS: more room between the window buttons and the ZapTerm name.** The
  red/yellow/green buttons sat almost against the logo in the title bar; the
  gap is now about 18px.

## [1.9.20] - 2026-12-20

### Fixed
- **macOS: the window buttons and rounded corners were missing after
  updating.** Earlier versions saved the frameless window setting along with
  the window's size and position, and restoring it took the native frame
  away again. The saved state now only restores the size, position and
  maximised state; the frame always comes from the app.
- **The Tools and Help menus were cut off at the right edge.** On a Mac these
  menus sit right against the window's edge, and their lists opened past it.
  A menu list that would not fit now opens aligned to the right of its name.

## [1.9.19] - 2026-12-20

### Changed
- **macOS: rounded window corners and the system's window buttons.** On a
  Mac the window now keeps its native frame, as other Mac apps do: rounded
  corners, the system shadow and resizing, and the red/yellow/green
  buttons at the top left of ZapTerm's own title bar (which replace its
  minimise/maximise/close buttons there). Windows and Linux are unchanged.

## [1.9.18] - 2026-12-20

### Fixed
- **Escape closes dialogs again.** New Session, the SFTP browser, Settings,
  Quick Connect and the other dialogs only heard Escape while the focus was
  inside them, and opening one left the focus on the button or the terminal
  behind it: Escape did nothing, and with the terminal focused it, and
  anything typed, could reach the shell. A dialog now takes the focus when it
  opens and gives it back when it closes, so after closing one you can
  keep typing in the terminal.

## [1.9.17] - 2026-12-20

### Fixed
- **The terminal colour schemes in Settings now apply.** Picking Solarized
  Light, Dracula, Nord… in Settings → Appearance, or a colour scheme in a
  session's settings, had no effect: terminals always used the app theme's
  colours. The chosen scheme now colours the terminal and the pane around
  it (header and margin), at once for Settings and when the session is
  next opened for a session's own scheme. A session's scheme wins over the
  one in Settings.
- With a colour scheme, text too faint on its background is darkened or
  lightened until it is readable (contrast of at least 4.5:1): yellow on
  Solarized Light, for example, and highlight-rule colours.

### Changed
- **New "App theme" choice, the default:** terminals keep the colours of
  the app theme, as before. Earlier picks in Settings are not carried
  over, since they never showed; pick the scheme again to use it.

## [1.9.16] - 2026-12-20

### Changed
- **Rounder corners, on one scale.** The app used more than twenty
  different corner radii (2 px to 12 px, in px and rem). They now follow
  three steps taken from the theme: 6 px for buttons, inputs and rows
  inside dialogs, 10 px for tabs, sidebar rows, cards, menus and toasts,
  and 14 px for dialogs and the terminal card. Small inline badges, key caps and code snippets keep
  their tight corners.

## [1.9.15] - 2026-12-20

### Changed
- **More room around the terminal text.** The text no longer sits almost
  against the left edge of the pane: the margin inside each terminal pane
  is 12 px at the sides (was 6 px) and 6 px at the top (was 2 px). The
  margin takes the terminal's own background colour.

## [1.9.14] - 2026-12-20

### Fixed
- **SFTP browser: a finished transfer no longer looks like an error.**
  "Downloaded 1.2 KB." showed in red, and after an upload no message
  showed at all (reading the folder again wiped it). Both now show in
  green; a cancelled transfer says so in plain text.
- **SFTP browser: icons sit beside the names**, in the file list and on
  the Download, Edit, Rename and Delete buttons, instead of on a line of
  their own above them.

## [1.9.13] - 2026-12-20

### Changed
- **What you type is no longer coloured by the highlight rules.** The echo
  of a command comes back a key or two at a time, and each piece was
  coloured on its own: the same word came out coloured one time and plain
  the next (`up` green inside `backup`, half a path in teal). Highlighting
  now applies to the output, in whole lines; the line you are typing and
  the prompt are shown as the shell sends them.

## [1.9.12] - 2026-12-20

### Changed
- **Sharper built-in highlight rules.**
  - Log levels in capitals are coloured: `ERROR` / `ERR` in red, `WARN` /
    `WARNING` in yellow (application logs, journald).
  - Interface states in capitals too: `state UP` / `state DOWN` in
    `ip addr`, `Up 2 hours` in `docker ps`.
  - An IPv4 address keeps its prefix (`10.0.0.1/24`), as IPv6 already did.
  - A full timestamp such as `2026-12-20T08:10:11.123Z` is coloured as one;
    before, only a piece of the time was.
  - Counters at zero (`0 input errors`, `0 collisions`, `errors 0`) are
    shown in grey instead of red, so the counters that aren't zero stand
    out.

  Only rules you never edited change; your own rules and the ones you
  modified stay as they are.

## [1.9.11] - 2026-12-20

### Changed
- **Ctrl+W, Ctrl+T and Ctrl+N go to the shell again.** They used to close the
  tab, open a local tab and open the new-session form, so Ctrl+W (delete the
  last word in bash and zsh) could end an SSH session in the middle of typing
  a command. The defaults are now **Ctrl+Shift+W** (close tab) and
  **Ctrl+Shift+T** (new local tab); **New session** has no shortcut (it's on
  the **+** next to Sessions, in the **Session** menu and in the Ctrl+K
  palette). A shortcut you set yourself in **Settings → Shortcuts** stays as
  it is.
- **Closing a tab with a connected SSH, Telnet or serial session asks
  first**, from the shortcut, the tab's ✕ or the palette. Local tabs close
  straight away.

## [1.9.10] - 2026-12-20

### Fixed
- **Command hints no longer show up inside full-screen programs.** In less,
  vim, htop or tmux, a key such as `n` (next match in less) brought up a grey
  hint (`nslookup`), and the right arrow then typed the rest of it into the
  program. Now hints, the Ctrl+Space list and the right arrow stay out of the
  way until the program exits, and what you type in it is not learnt as a
  command.

## [1.9.9] - 2026-12-20

### Fixed
- **A highlighted word cut short the colours of the rest of the line.** After
  a word a highlight rule colours (an error, an IP address, a date, a size),
  the background, bold, reverse video or underline that the program had set
  stopped there: a status bar or a selected row lost its background halfway,
  and the path zsh underlines lost its underline. Now the program's colours
  go on after the word, as it drew them.
- **Highlight rules no longer colour full-screen programs.** vim, less, htop,
  top, tmux and the like draw their own screen; words in it (a status line,
  a menu) are left as the program shows them. Highlighting comes back when
  the program exits.

## [1.9.8] - 2026-12-20

### Fixed
- **Recalling a command with the up arrow could leave two commands on one
  line**, and a shell that names the window after the command it runs (zsh
  with oh-my-zsh does) showed that name as text before the output:
  `2;ls -G -l …`. The highlight rules were to blame: next to a word they
  colour, such as a path, they dropped what the shell sends to move the
  cursor, erase a line or set the window title. Now they only add colour, and
  everything else reaches the terminal as the shell sent it. It affected
  every kind of session (local tabs since 1.4.0, when they started being
  highlighted).

## [1.9.7] - 2026-12-12

### Changed
- **Midnight is the default theme**, instead of Parchment. If you never
  picked a theme, ZapTerm opens in Midnight after this update; a theme you
  chose under **View** stays as it is, and Parchment is still there.
- **Copper and Dusk replace Ember and Aurora.** Both follow Midnight's
  recipe: surfaces close to neutral and one accent colour.
  - **Copper**: warm charcoal with an amber accent.
  - **Dusk**: plum grey with a rose accent.

  If you were using Ember you now get Copper, and Aurora becomes Dusk; a
  backup or a sync that carries one of the old names is read the same way.
  The **View** menu lists the dark themes first: Midnight, Obsidian,
  Graphite, Copper, Dusk, then Parchment and Porcelain.

## [1.9.6] - 2026-12-12

### Added
- **Two more dark themes**, in the manner of Midnight: surfaces close to
  neutral and one accent colour.
  - **Obsidian**: darker than Midnight. Near-black chrome, a pure black
    terminal and a violet accent.
  - **Graphite**: softer than Midnight. Slate grey with a mint accent.

  Both are under **View**, in the command palette and in the theme button's
  cycle, after Midnight. Aurora and Ember are still there.

## [1.9.5] - 2026-12-11

### Fixed
- **SSH logins with a second factor failed** on servers that accept one
  method and then ask for another (a password, then a one-time code; a key,
  then a code). ZapTerm read the server's "accepted, now this" as a refusal
  and gave up with *Authentication failed* — with the code already on its
  way. Now it carries on, showing each question as the server words it:
  - With **Password** (typed or from the vault), a **key** or the **SSH
    agent**: once that is accepted, the server's question for the code is
    shown in a dialog.
  - With **Keyboard-interactive**: if the server ends one round of questions
    and opens another (password in the first, code in the second), the
    second is asked too.
  - A saved password is given to a PAM server's "Password:" question once.
    A hidden question after it (a code) is asked to you; it used to be sent
    the password again.

### Changed
- The dialog with the server's questions says which session is asking, and
  its first field takes the keyboard, so a code can be typed straight away.
- In the session form, **Keyboard-interactive (2FA / OTP)** is now
  **Keyboard-interactive (asked every time)**, with a line under the choice
  saying what each method does about a second factor. A password plus a code
  no longer needs it: choose Password, and the code is asked for after it.

### Added
- For testing without a device: `cargo run -p core-transport --example
  two_factor_server` starts a throw-away SSH server on 127.0.0.1:2222 that
  asks for a password and then a code (and three other variants).

## [1.9.4] - 2026-12-11

### Security
- **`p521` updated to 0.14.1** (with `ecdsa` 0.17.1), for
  [RUSTSEC-2026-0662](https://rustsec.org/advisories/RUSTSEC-2026-0662): with
  the previous versions, signing a long pre-computed hash with a P-521 ECDSA
  key could reveal the key. ZapTerm uses the library to log in with
  `ecdsa-sha2-nistp521` key files. It signs the ordinary way (the message is
  hashed with SHA-512 first), which the advisory says is not affected and
  needs no new key; the update removes the fault all the same.
- **`serde_json` updated to 1.0.157**, for
  [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649),
  [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650) and
  [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659):
  specially crafted JSON could get past a validation, use up the stack (a
  crash) or produce a malformed error text. ZapTerm reads JSON from its own
  files, from files you import, from a notebook or assistant you connected
  and from GitHub's list of releases.


## [1.9.3] - 2026-11-30

### Fixed
- **More of the idle CPU on Linux (1.9.2 left two things running).**
  - Every open session sent the interface its data rate once a second, even
    with no traffic at all. It is now sent only when the rate changes, so an
    idle session sends nothing.
  - The connected time still counted seconds during the first minute, which
    is when one looks. It now reads `<1 min`, then counts minutes.

## [1.9.2] - 2026-11-30

### Fixed
- **ZapTerm used CPU while doing nothing (Linux).** With a session connected
  and nobody touching anything, the web process (`WebKitWebProcess`) stayed
  busy: 7–8 % of a core as seen on an Ubuntu desktop, far more where
  graphics are drawn by software (virtual machines, remote desktops). On Linux, every change of
  what is on screen makes the whole window be composed again, and three
  things changed without rest:
  - The **connected time** in the status bar counted every second. It now
    counts seconds during the first minute and minutes after that (`up 5
    min`, `up 1 h 05 min`).
  - The **terminal's cursor** blinked for ever. It now stops blinking after
    10 seconds without a key, output or focus, and blinks again at the next
    one, the way GTK applications rest their caret. The "Cursor blink"
    setting still decides whether it blinks at all.
  - The **text caret** of the hidden field the terminal uses to read the
    keyboard blinked too, unseen. The caret (in every text box) now rests
    after 10 seconds without keyboard or mouse activity, as in other GTK
    applications.

  The dot of a connection **waiting** for an assistant or a notebook and the
  **recording** mark of a session being logged are now steady instead of
  pulsing: both can stay on for hours.

## [1.9.1] - 2026-11-30

### Security
- **`curve25519-dalek` updated to 5.1.0**, for
  [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620): its
  AVX-512 backend could compute wrong results in some elliptic-curve
  operations. ZapTerm uses the library for SSH (through `russh`). The
  released builds never enabled that backend — in 5.0.0 it takes compiler
  flags that ZapTerm's builds don't set — so they were not affected; the
  update removes the faulty code all the same.

## [1.9.0] - 2026-11-25

The automation work, tested as the 1.8.x betas (`v1.8.0-beta` to
`v1.8.16-beta`), is now in the stable version.

### Added
- **Connect an AI assistant (MCP).** **Tools → AI assistant (MCP)…** lets an
  MCP client (Claude Desktop, Claude Code or any other) list tabs and saved
  sessions, open a session and run commands through ZapTerm, with
  `zapterm_mcp.py` (plain Python, no packages). The panel shows the
  configuration to copy, who is connected, by name, and what was sent since
  it was turned on. ZapTerm enforces the rules, not the assistant: no tool
  exposes or types passwords (ZapTerm logs in from its vault), and the client
  is told when a command was not sent.
- **What an assistant or a notebook may send: three levels.** **Read-only**
  (only display commands reach a device; anything else is refused),
  **Ask me first** (display commands go through; before any other, ZapTerm
  shows it and waits for your Yes, naming who is asking) and **No
  questions**. The assistant and the notebooks each remember their own level.
- **Automation activity: a record of everything a script, a notebook or an AI
  assistant sent.** Every command sent or attempted is written to a text
  file on your computer (`automation/activity-YYYY-MM.log` in the logs
  folder, one line per event, tab-separated): when, who (the script, the
  notebook, or the AI assistant by its own name), on which device and
  address, the command, and what became of it — sent, blocked by Read-only,
  declined by you, approved and sent, no prompt in time, or an error — with
  how long it took. Only the command line is kept: never what the device
  printed (session logging does that).
- **Tools → Automation activity…** (also in the command palette and from the
  panels) shows that record: counters and the last 14 days on top — click one
  to filter — then the list, newest day first, one card per visit (from the
  moment a client connected until it left), with filters by source and
  device and a search box. Click a line to copy its command; **Open file**
  and **Folder** take you to the text; **Enlarge** fills the window.
- **Add devices in bulk** (File menu and command palette). Paste one device
  per line (`host`, `host:port`, `name host`, `name host port`) or open a CSV
  file whose first line names the columns (name, host, port, protocol,
  username, folder, tags, notes, credential, jump_host — commas, semicolons
  or tabs). Defaults fill what the list leaves out; folders are created from
  a `DC/Madrid` path; the credential is a vault entry and the jump host a
  saved SSH session, both by name, so no password is ever in the list. A
  preview marks every row New, Exists or Error; devices already in the
  inventory are skipped and nothing is added while any row has an error.
- **Run & compare pages through `--More--` for you.** A device that stopped at
  a pager prompt (`--More--`, `---(more)---`, `<--- More --->`) left that pane
  waiting and its output was compared cut short. Now Run & compare presses
  Space in that session only, while it is capturing, until the prompt comes
  back (up to 200 pages; the time limit starts again with each page). The
  pager prompts and the way devices erase them are left out of the
  comparison. It also works for a line sent with Enter in the SEND TO ALL
  bar: each session that stops at a pager prompt gets a space, until it has
  been quiet for 10 s, or after 200 pages. What you type straight into a pane
  is left alone. On by default; **Page through --More--** in the SEND TO ALL
  bar turns it off.
- `Session.run(..., strict=True)` raises instead of returning an empty string
  when read-only keeps a command from being sent.

### Changed
- **Notebooks and the AI assistant each have their own entry and panel**:
  **Tools → Notebook connection…** (it was "Allow notebook connection") and
  **Tools → AI assistant (MCP)…**. Each lets in only its kind of client: a
  notebook is refused while the assistant's entry is on, and the other way
  round, and is told which entry to use. Only one of the two can be on at a
  time; asking for the other offers to switch. A client that doesn't say what
  it is (an older `zapterm.py` still in memory) is recorded as *Unidentified
  client*, and the panel says to restart it.
- **Passwords are masked in the activity record and in the panels.** A
  command is kept as typed with the value after a secret keyword replaced by
  `******`: `set password ******`, `secret 0 ******`, `snmp-server community
  ****** RO`, `--password=******`, `curl -u admin:******`, the password of a
  FortiOS backup over FTP… and anything typed in answer to a password prompt
  is recorded as `******` whole. The question ZapTerm asks before a change
  still shows the command as it is. Best effort: a password in a place no
  rule knows is not recognised.
- **The automation panels can be made bigger.** Drag the left edge, top edge
  or top-left corner of the AI assistant, notebook or script panel to resize
  it; the list of what was sent (or the script's log) takes the extra room.
  The size is remembered, per kind of panel; double-click an edge for the
  default size. **Enlarge** in the panel's header fills the window, leaving
  the title bar and its menus in reach; **Restore size** goes back.
- **Run & compare says what it found.** The result was a modal with "2 hosts
  identical" and a "diff" button even when there was nothing to compare. Now:
  - It is a panel under the terminals, and each pane's header shows its result:
    **=** same output everywhere, **A** / **B**… which version the pane printed
    (A is the most common, or on a tie the left-most pane's), **…** waiting,
    **–** no reply, **!** possibly incomplete.
  - The status reads "Same output on both panes", "Output differs: 2
    versions"… and the panel says what is compared (the text between the
    command and the prompt, spaces at line ends ignored).
  - The differences show side by side: the two outputs face each other, each
    with its own line numbers; removed and added lines are paired across,
    and identical runs stay folded. **Split / Unified** switches to the
    single-column view. With more than two versions, each can be compared
    with A in one click.
  - Panes with the same name are told apart ("FWF-40F (pane 2)"), and panes
    connected to the same device (same host and port) are pointed out: the
    same output is then expected.
  - It warns when an output is still stopped at a `--More--` prompt and when
    no prompt came back within 10 s.
  - A device that pauses mid-output is no longer cut short: if more output
    arrives after a quiet second, the capture carries on.
- **Multi is per tab and needs two or more sessions.** It was one global
  switch: it stayed on when you moved to another tab, so typing there could
  reach several devices unnoticed, and in a tab with a single session it did
  nothing at all. Now each tab has its own Multi; with fewer than two
  sessions the button is greyed out and explains how to get there (split the
  tab or open a group), and a tab left with one session turns it off. While
  it is on, the button reads "Multi · N", the tab shows a broadcast icon and
  every pane in it has a coloured border.
- **The "MASTER" bar is now "SEND TO ALL"**, and its tooltip says how many
  sessions of the tab (or group) receive what is typed there.
- **"live" in the bar is now "Send keys as I type"**, with a tooltip
  saying what it does: off (the default), nothing is sent until Enter; on,
  every key goes to all the sessions as you type it, for what a device
  answers before Enter (such as `?` for context help on Cisco IOS). The box's
  placeholder says which mode is on.
- **macOS: "Download and install" now installs.** It used to open the disk
  image and leave ZapTerm running, so the old copy was in the way of the new
  one. Now **Install and reopen** closes ZapTerm, puts the new version in the
  place of the old one and opens it again; sessions, vault and settings are
  not touched (they live outside the app). The old version is kept until the
  new one is in place and is put back if anything fails, and then the disk
  image opens so you can drag ZapTerm to Applications yourself. That is also
  what happens where ZapTerm can't replace itself (no permission on its
  folder). What it did is written to `update.log` in the data folder.
  ZapTerm is not signed with an Apple Developer ID yet, so the updater runs
  the `xattr -cr` step on the new version itself. A copy downloaded with a
  browser still needs that command the first time.

### Fixed
- **Run & compare with "live" on sent the command twice.** Live mode had
  already typed it on every device, and Run & compare typed it again
  (`show versionshow version`). It now only presses Enter.
- **"live" ignored Backspace.** Characters deleted in the bar stayed on the
  devices' command line; they are now erased there too.
- The `\r\r\n` fix of 1.7.19 also covers commands run by an AI assistant.

## [1.7.19] - 2026-11-24

### Fixed
- **`run()` timed out on devices that end lines with `\r\r\n`** (seen on a
  FortiGate 90G over a serial console), in scripts and notebooks. The output
  came back complete, but the trailing `\r` wiped the echoed command line, so
  `run()` never saw the echo and waited until its time limit. Lines are now
  read the way the terminal shows them: a carriage return or backspace moves
  the cursor and what follows overwrites, nothing is erased. The FortiOS 7.6
  STS prompt (`FortiGate-90G (STS)# `) was already recognised; a test now
  covers it.

## [1.7.18] - 2026-11-23

### Added
- **Drag a session from the sidebar onto an empty split pane** to open it
  there. Until now an empty pane was filled only by clicking a session while
  it was focused. The pane shows a dashed outline while a session is over it;
  the session stays where it is in the sidebar.

## [1.7.17] - 2026-11-23

### Security
- **`cookie` updated to 0.18.3**, for
  [RUSTSEC-2026-0594](https://rustsec.org/advisories/RUSTSEC-2026-0594)
  ("private cookie nonces can repeat in processes that fork"). ZapTerm gets
  `cookie` through Tauri; nothing in ZapTerm's own code changes.

## [1.7.16] - 2026-11-22

### Added
- **Help → Check for updates tells you what's new and installs it.** It used
  to open the releases page, where a beta could be listed first. Now it asks
  GitHub for the newest release *for your copy* — stable versions for a
  stable copy; a beta copy is also offered newer betas — and shows it with
  its release notes. "Download and install" fetches the installer that
  matches how ZapTerm was installed (setup EXE, MSI, portable EXE, DMG, DEB,
  RPM or AppImage, for your CPU) into your Downloads folder and checks it
  against the SHA-256 GitHub publishes for it; a file that doesn't match is
  deleted. The setup EXE and the MSI then install with one click (ZapTerm
  closes so the installer can replace it); a DMG, DEB or RPM opens in its
  installer; a portable EXE or AppImage is shown in its folder to replace
  the old one. A copy from the Microsoft Store is pointed to the Store.
- Nothing is checked in the background: GitHub is only contacted when you
  open the dialog (the privacy policy and the Q&A say so).

## [1.7.15] - 2026-11-22

### Security
- **`url` updated to 2.5.9** (and `form_urlencoded` to 1.2.3), for
  [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592): a
  stack overflow in `Url::origin()` on nested `blob:` URLs. ZapTerm gets
  `url` through Tauri; nothing in ZapTerm's own code changes.

## [1.7.14] - 2026-11-21

### Changed
- **A highlight rule's pattern can be edited.** Editing a rule used to lock the
  pattern and the "Regular expression" box; changing what a rule matches meant
  deleting it and adding another. Both are now editable. A pattern that
  another rule already has is refused. If you sync between computers, the
  other ones see a changed pattern as a new rule and keep the old one too —
  delete it there.

### Fixed
- **Built-in rules that start with `(?i)` could not be saved after editing.**
  The form checked the pattern with the browser's regex syntax, which is not
  the one the terminal uses and rejects `(?i)`: "Status: good", "Status:
  warning" and "Status: bad" showed "Invalid regex" and would not save even a
  color change. The form now asks the same engine that colors the terminal,
  so the check and the "Try it on sample output" preview match what you will
  see.
- A new rule with an invalid pattern is refused when saving, also when it
  comes from outside the form.

## [1.7.13] - 2026-11-21

### Changed
- **"enable" and "disable" are highlighted.** The built-in highlight rules
  coloured `enabled` and `disabled` but not the short forms FortiOS and others
  print — `Private Encryption: Disable`, `FIPS-CC mode: disable`,
  `set status enable`. Now `enable` / `Enable` is green like `enabled`, and
  `disable` / `Disable` yellow like `disabled`. The two rules ("Status: good"
  and "Status: warning") are updated only if you haven't edited them.
- The database moves to schema 29 for this; older ZapTerm versions cannot
  open a data folder once this one has.

## [1.7.12] - 2026-11-21

### Changed
- **A session that uses a vault entry logs in as the entry's user.** Until
  now choosing a vault entry only copied its username into the session;
  changing the username in the vault later left the sessions on the old one.
  Now the vault decides: change the user there and every session that uses
  the entry follows. An entry without a username (a password shared by
  several users) still leaves the user to each session.
  **If a session uses a vault entry but had a different username typed in,
  it now connects with the entry's.**
- **The session dialog shows what comes from the vault.** With a vault entry
  chosen, Username is greyed out showing the entry's user, and Password is
  shown locked ("taken from the vault entry") instead of hidden. To give the
  session its own password, choose "— type a password —".

## [1.7.11] - 2026-11-21

### Fixed
- **Editing a vault credential can no longer be dismissed by accident.** With
  the edit form open, a click that landed outside the dialog closed it, and
  Escape threw away what had been typed. Now a click outside does nothing
  while the form is open, and Escape is ignored once something has been
  typed: the form goes away only with Cancel, Save or Close.
- The vault dialog said passwords "stay in the OS keyring"; since 1.7.0 they
  are in the encrypted vault, and the text says so.

## [1.7.10] - 2026-11-19

### Added
- **FortiGate commands by patch, from the release notes.** The *New
  features* and *Changes in CLI* sections of every FortiOS patch (7.2.1 to
  7.2.14, 7.4.1 to 7.4.13, 7.6.1 to 7.6.8) were read for operational
  commands. New in the lists, each shown from the patch that introduced it:
  - `diagnose sys ha checksum show-nonsync` (7.2.1)
  - `diagnose sys sdwan health-check remote <name> <seq_num>` (7.2.4)
  - `diagnose switch-controller telemetry show mac-stats switch <serial_number>` (7.2.4)
  - `diagnose nodejs logs list` (7.2.4)
  - `diagnose sys tcp-auth-options` (7.4.2)

### Changed
- **The SD-WAN rules command changes at 7.4.4, not 7.4.0.** The 7.4.4 release
  notes date the split of `diagnose sys sdwan service` into `service4` and
  `service6`: a device on 7.4.0–7.4.3 now gets the old command.

## [1.7.9] - 2026-11-18

### Security
- **Configuration commands with a secret in them are no longer remembered.**
  The command history behind *Recent* and the typing hints skipped lines
  like `password: …` or `token=…`, but not a secret given as an argument,
  which is how devices take it: `set psksecret …`, `set password …`,
  `enable secret …`, `username admin password …`,
  `neighbor … password …`, `snmp-server community …`, `tacacs-server key …`,
  `key-string …`, Junos `authentication-key …` / `pre-shared-key …`,
  `--password …`, `Authorization: Bearer …`. Those are now left out.
  Commands that only read (`show run | include password`, `get …`,
  `diagnose …`, `grep …`) are still remembered.
- **Secrets already in the history are removed.** On start, ZapTerm deletes
  from the history, and from the learned command sequences, every line the
  new rule would not have stored. The history never left the computer: it is
  not part of backups, sync or exports.

## [1.7.8] - 2026-11-17

### Added
- **Command lists can follow the device's OS release.** ZapTerm now reads the
  version a FortiGate or FortiWiFi states in `get system status`
  (`Version: FortiGate-60F v7.4.3,…`), remembers it for the session, and
  shows the command lists written for that release — switching as soon as
  the command is run, and again after an upgrade. When there are no lists for
  the exact release it uses the newest ones written for an older one.
  Your own files can use it too: see "Lists for another OS release" in the
  command lists README (`"osVersion"`, `"variantOf"`).
- **The FortiGate lists now cover FortiOS 7.2, 7.4 and 7.6.** They were
  checked against Fortinet's 7.4 and 7.2 documentation (administration guide
  and CLI reference 7.4.9 and 7.2.13, and the 7.4.0 troubleshooting cheat
  sheet). 7.4 uses the same commands as 7.6. On a 7.2 device:
  `diagnose sys sdwan service` replaces `service4` / `service6`, the IKE
  debug filters with `dst-addr4` instead of `rem-addr4`, and the commands the
  7.2 documentation doesn't show in full (17 of them, mostly numbered test
  levels) are left out rather than assumed.
- **Commands can depend on the exact release.** Inside a list, a command or
  recipe can state the first or last release that has it (`"since": "7.6.5"`,
  `"until": "7.6.4"`): a device on 7.6.4 sees the old form and one on 7.6.8
  the new one. Before the version is known the newest form is shown, with
  the release it needs in its description.
- **A FortiGate first taken for Linux corrects itself.** That same status
  line proves what the device is: a session whose platform was a guess
  (none, generic or Linux) becomes FortiGate. A platform you chose yourself
  is never changed.

### Changed
- The database gains a column for the version (schema 28). Older ZapTerm
  versions cannot open a data folder once this one has.

## [1.7.7] - 2026-11-17

### Added
- **Junos is detected without its login banner.** The role line Junos
  prints above the prompt (`{master:0}`, `{backup:1}`, `{master}`,
  `{primary:node0}`…) now identifies a Juniper device, so an EX/QFX virtual
  chassis, a dual routing-engine MX or an SRX cluster shows the Junos
  command lists even when the banner has scrolled away. A device that
  prints neither is detected after `show version`, as before.

## [1.7.6] - 2026-11-17

Fixes from a review of the app.

### Security
- **SFTP "Edit" no longer runs the file.** The remote file was opened with
  its default application, which on Windows *runs* a `.bat`, `.vbs`, `.js`
  or `.py` instead of showing it, and the file name went through `cmd`,
  where a `&` in it could start another command. Now nothing goes through a
  shell: macOS opens the default text editor, Windows opens Notepad for
  anything that would run (the default application for the rest), and the
  local copy's name is cleaned of characters a shell acts on.
- The temporary copy of a file being edited is readable only by you
  (Linux and macOS).

### Fixed
- **The unlock screen really locks the keyboard.** With the vault locked,
  shortcuts (Ctrl+K, new tab, macros…) still reached the app behind the
  unlock screen. They no longer do.
- **The unlock screen can be moved, minimised and closed.** It covered the
  title bar, so with the vault locked the window had no controls.
- **Deleting a session removes its typed password.** A password typed in a
  pane and kept for the session stayed in the vault (encrypted) after the
  session was deleted. Same when a session is switched to a vault entry,
  a key or the agent, and when a vault entry is deleted.
- **Opening the vault no longer asks the system keyring once per saved
  session.** It looked there for passwords of older versions under names
  the keyring never held.

## [1.7.5] - 2026-11-17

### Removed
- **Seven platforms that had no command list**: MikroTik, Check Point Gaia,
  Brocade Fabric OS, Palo Alto, F5 BIG-IP, Aruba and HPE Comware. They only
  had prompt detection, command hints and a few example macros, and are gone
  from the *Platform* choice. The platforms left are the ones with a command
  list: Cisco IOS, Cisco IOS XR, Arista EOS, Juniper Junos, FortiGate,
  FortiManager, FortiAnalyzer, Linux, macOS and Windows. A session that had
  one of the removed platforms saved uses the default platform; those
  devices are no longer detected, and are not taken for another platform.

## [1.7.4] - 2026-11-17

### Fixed
- **Restoring a backup or syncing no longer replaces this computer's vault.**
  Since 1.7.0 a backup (and the synced copy) also carried the settings that
  describe the vault of the computer it was made on: its id and its key
  wrapped under the master password. Restoring it on another computer, or
  syncing two computers, overwrote those on the receiving side, so after the
  next start the saved passwords there could no longer be decrypted.
  Restoring on the same computer could bring back an older master password.
  Those settings now stay out of backups and are ignored when a backup made
  by 1.7.0–1.7.3 is restored. The saved passwords themselves always
  travelled, and still travel, inside the backup under its passphrase.

## [1.7.3] - 2026-11-17

### Fixed
- **FortiWiFi and FortiGate are recognised from their prompt.** A device
  that still has its model as hostname (`FWF40F # `, `FGT60F (root) # `) is
  now detected as FortiGate on its own, without waiting for a banner that
  FortiOS doesn't print. "FortiWiFi" in the output also counts.
- **A Fortinet prompt is no longer taken for Linux.** If a word such as
  "kernel" appeared in the output, a prompt like `branch-fw # ` was detected
  as Linux and the Linux command lists were shown. A session already saved
  as Linux keeps that platform: change it to FortiGate in the session's
  settings.

## [1.7.2] - 2026-11-17

### Security
- **Removed the unused update plugin.** In-app updates were never switched on
  (ZapTerm doesn't contact an update server; *Check for updates* opens the
  releases page), but the plugin was still built in and brought a ZIP library
  with two newly published advisories (RUSTSEC-2026-0545, RUSTSEC-2026-0548).
  Removing it removes that library from the app.
- The four earlier exceptions for that ZIP library in the dependency audit
  are gone with it.

## [1.7.1] - 2026-11-16

### Fixed
- **Switching tabs puts the keyboard in the terminal.** After clicking a tab
  (or switching with the keyboard shortcut, or closing the tab you were in),
  you had to click inside the terminal before typing; the tab button kept the
  focus.

## [1.7.0] - 2026-11-16

**Make an encrypted backup before updating.** This version upgrades the
database; an older ZapTerm can no longer open it afterwards.

**On macOS**, the first start after updating may ask for your keychain password
several times — once for each saved password while it is read and removed
from the keychain. Choose *Always Allow*. It doesn't happen again afterwards.

### Added
- **Encrypted vault with a master password.** Every saved password is now
  encrypted (AES-256-GCM) under a random vault key that only your master
  password opens (Argon2id). ZapTerm asks you to create it the first time it
  starts: at least 14 characters, no recovery if you forget it.
- **Remember on this computer** (installed copies): the vault key is kept in
  the OS keyring so ZapTerm opens without asking. The keyring holds that one
  key and no passwords.
- **Settings → Vault**: remember on/off, lock now, change the master password
  (no password is re-encrypted).

### Changed
- **Passwords are no longer stored in the OS keyring** nor in the database
  under `vault.key`. What older versions stored is moved into the vault the
  first time it opens — written, read back, then removed from where it was —
  and `vault.key` is deleted once nothing depends on it.
- **Portable copies** ask for the master password at every start and store
  nothing in the keyring of the computer they run on; what an older portable
  copy left there is removed. A copy of the `data/` folder is useless without
  the master password.
- **New backup passphrases need 14 characters** (was 8). Existing backups and
  a sync folder another device already set up keep their passphrase.

### Security
- Copying a portable `data/` folder no longer gives access to the saved
  passwords.
- The predictable key older versions fell back to when `vault.key` could not
  be created is no longer used to encrypt anything.
- A stored secret is bound to its own name: copied onto another entry, it does
  not decrypt.

## [1.5.9] - 2026-11-15

### Added
- **The ★ Custom list and your command list copies are in the backup and in
  sync.** They are files, and neither the encrypted backup nor sync carried
  them, so moving to another computer lost them. Restoring writes the lists
  this computer doesn't have and keeps any of yours that differ (the notice
  says how many were kept); sync also brings edits made on another device,
  under the same rule as everything else. Backups made before this version
  restore as before. The plain sessions export still leaves them out.

## [1.5.8] - 2026-11-15

### Fixed
- **Export, import, backup and sync say "macros", and count them.** Their
  messages still said "snippets", retired in 1.5.0, and counted leftover
  plain rows with them. The export confirmation now lists what the file
  really holds (sessions with their port forwards and triggers, folders,
  groups, macros, highlight rules) and what it doesn't (passwords, the
  ★ Custom list and your copies of the command lists, which are files).
- The backup description no longer says "everything": the ★ Custom list and
  your command list copies are not part of a backup.
- A macro shortcut can use Ctrl+Shift+1…9 again: it was refused as "already
  fires the first nine bar buttons", which stopped being true in 1.5.0.
- User guide: the bottom bar section describes command lists, ★ Custom and
  Recent instead of snippets, and the shortcut table drops the two snippet
  shortcuts that no longer exist.

## [1.5.7] - 2026-11-14

### Fixed
- **Gaps inside words in a tab opened in the background** ("C isco I O S
  X E"). The terminal now redraws its screen when a hidden tab is shown and
  once the terminal font has loaded, so text drawn with stale letter
  spacing is corrected instead of staying until it scrolls away.

## [1.5.6] - 2026-11-14

### Fixed
- **The last Spanish texts are now in English**, like the rest of the app:
  the "Connected" notice when a session connects, the "Theme · …" entries
  and "No results for …" in the command palette, the notice after opening the
  hint catalogs folder, the messages when moving the data folder (Settings →
  Data), and the error for an export file made by a newer ZapTerm.

## [1.5.5] - 2026-11-14

### Fixed
- **An Arista switch is no longer taken for Linux.** EOS is Linux-based and
  logs in with "Last login: …" before a bare `switch#` prompt; that was
  enough to detect Linux, and the detection never changed afterwards, so the
  tab got the Linux command lists and suggestions. "Last login:" now only
  counts together with a shell-style prompt (`user@host:~$`,
  `[root@host ~]#`); a bare `host#` waits for a real clue such as
  `show version`. A Linux host with a bare `host#` prompt and no distribution
  name in its banner is detected a little later too, on the first output that
  names it.
- **Scripts see the platform saved on the session.** `session.platform` gave
  the live detection priority over the platform already stored for a saved
  session; the stored one now wins.

## [1.5.4] - 2026-11-14

### Added
- **FortiManager and FortiAnalyzer command lists.** FortiManager: System,
  Network, Devices (ADOMs, managed devices, DVM database and locks, FGFM
  tunnel), FortiGuard (FDS servers, scheduled updates, bandwidth), HA and a
  bounded packet capture. FortiAnalyzer: System, Network, Logging (fortilogd
  rates and volumes, device log usage), SQL & reports and the same capture.
  Read-only commands only, each checked against the 7.6.0 CLI reference;
  commands that repair, reset, delete or reboot (such as `diagnose dvm task
  repair`) and `diagnose dvm check-integrity`, which offers to change the
  device database, are left out.
- **FortiAnalyzer detection and suggestions.** A session whose banner or
  output names FortiAnalyzer is detected as FortiAnalyzer (not FortiGate)
  and gets its own command suggestions.

## [1.5.3] - 2026-11-14

### Changed
- **Safer debugs and captures.** Commands that can load a device now show a
  ⚠ badge and ask before sending, with the vendor's own warning: every
  FortiGate real-time debug and the packet sniffer, the Cisco crypto and BGP
  debugs and the Cisco packet capture, and Junos `monitor traffic`. Typing a
  command without Enter doesn't ask (you press Enter yourself).
- **Captures stop by themselves.** The Cisco packet capture now has a time
  limit (60 s by default) and stops at 1000 packets, Junos `monitor traffic`
  at 100 packets, and saving a tcpdump capture to a file (Linux, macOS) at
  10,000 packets, so a forgotten capture can't fill the disk.
- **Suggestions no longer offer commands that can't be undone or that need
  someone on site**: factory reset, formatting a disk or flash, deleting
  all logs, halting or shutting down the system, clearing every BGP session
  or route, `rm -rf`, and the unfiltered IPS debug. Suggested FortiGate
  sniffers now stop after 100 packets. Reboots are still suggested.
- **Debugs stop by themselves too.** Every FortiGate real-time debug recipe
  sets how long it runs (5 minutes by default, 30 at most), and number
  fields such as packet counts or seconds only accept a whole number in
  range (1–1000 packets, 1–300 seconds), so a 0 that would mean "no limit"
  can't be sent.
- Your own command lists can mark commands with `"caution": "why"` to get
  the same warning, and give number fields a `"min"` and `"max"`.

## [1.5.2] - 2026-11-14

### Fixed
- **Importing from MobaXterm**, checked against the published description
  of its session format:
  - files with accents or € in names (MobaXterm writes Windows-1252, not
    UTF-8) no longer fail the whole import;
  - sessions with "Display reconnection message" unchecked are no longer
    lost;
  - `<default>` is no longer imported as the user name;
  - the session type decides the protocol (an RDP session with the SSH icon
    is skipped, not imported as SSH);
  - SSH gateways become jump hosts (several hops chain), and a private key
    is used when the file exists on this computer.
- **Importing from SecureCRT**, checked against VanDyke's own scripts:
  - serial sessions are imported (the port is `Com Port`, not
    `Serial Port`);
  - the port is the protocol's own (`[SSH2] Port`, `[SSH1] Port` or
    `Port`), not whichever key ends in "Port";
  - `Firewall Name = Session:…` becomes the jump host;
  - files with a BOM and multi-line values are read correctly;
  - sessions without a usable key use password (prompted on connect)
    instead of the agent.
- PuTTY `.reg` exports in UTF-16 (as Windows can save them) are read.
- Import warnings are in English, like the rest of the app.

## [1.5.1] - 2026-11-14

### Changed
- **More room for the command lists.** ★ Custom and Recent now sit one
  above the other at the right of the bar, so the lists get the rest of
  the width: they stay on one line when they fit and only wrap to a second
  line when they don't.

## [1.5.0] - 2026-11-14

### Removed
- **Snippets.** The Snippets dialog (Tools menu, command palette,
  `Ctrl+Shift+S`), the `Ctrl+Shift+1..9` quick-fire keys, the snippets
  ZapTerm created by itself for each platform and the snippet suggestions in
  the hints popup are gone: the command lists and ★ Custom do that job.
  **Macros are not affected** (sidebar, shortcuts, run on connect, export).

### Changed
- **Your snippets move to ★ Custom**, once, the first time 1.5.0 starts
  (only the ones you wrote, not the ones ZapTerm created). A one-line
  snippet becomes a command; one without a trailing Enter keeps waiting for
  you to finish it; one with several lines or `{{variables}}` becomes a
  recipe whose form asks for the variables. If `custom.json` has an error,
  nothing is overwritten and the move waits for the next start. The old
  rows stay in the database, so backups and sync with older versions keep
  working.

## [1.4.0] - 2026-11-14

### Added
- **Richer highlight rules out of the box.** Eleven new built-in rules:
  usage percentages in four colours (green below 70 %, yellow 70–89 %, red
  90–97 %, bold red 98–100 %), sizes (`15Gi`, `4.0K`, `1.2 MB`, `10Gbps`,
  `1000Mb/s`), dates, times, URLs, Unix paths and status words (bad:
  errors, failed, denied, timeout, unreachable…; warning: deprecated,
  disabled, retry…; good: ok, established, connected, running, full…).
  `df -h`, `ping`, `show interfaces` and logs now come out coloured. They
  are adapted from two open-source colourisers, grc (GPL-2.0-or-later) and
  ChromaTerm (MIT). Existing installs get them after their own rules,
  never twice, and like every rule they can be edited, disabled or deleted.

### Fixed
- **Local tabs are highlighted too.** Highlight rules only applied to SSH,
  Telnet and serial sessions; the local shell (and saved local/WSL
  sessions) showed plain output.
- The IPv6 rule coloured times such as `12:05:11`. It now needs `::` or all
  eight groups (only where you hadn't edited the rule).

## [1.3.0] - 2026-11-13

### Added
- **macOS command lists.** Local tabs on a Mac (zsh, the default shell, or
  bash) now get their own lists instead of the Linux ones: System (host,
  memory, disks, logins), Processes (ps, top, launchd jobs), Network
  (interfaces, ARP/NDP, DNS resolvers, listening ports), Routing, Diagnostics
  (ping, traceroute, reachability, DNS-SD, curl), Power (pmset, caffeinate)
  and Capture (tcpdump, including Apple's all-interface capture with packet
  metadata). 60 commands, each checked against the man page in Apple's
  open-source releases. Like every list it is a JSON file you can copy and
  edit in Settings → Command Lists.

## [1.2.0] - 2026-11-13

### Added
- **★ Custom: your own commands on every platform.** A new button next to
  Recent in the command bar opens a list that is the same for every session,
  whatever the platform (FortiGate, Cisco, Linux, local shell…). Add a command
  with "+ Add command", edit it (✎) or remove it (✕, asks first); click runs
  it, Type writes it without Enter, and `<name>` parts are left for you to
  fill in, like the built-in lists. Hover a Recent entry and press ☆ to keep
  it in Custom. It is saved as `custom.json` in the command lists folder and
  updates never change it. If you edit that file by hand and it has a
  mistake, ZapTerm shows the error and does not overwrite it.

## [1.1.0] - 2026-11-13

### Added
- **Command lists you can edit.** The lists under the terminal are now JSON
  files (one per platform, with their metadata: label, lists, icons,
  colours, sections, commands and recipes). Settings → Command Lists →
  "Make my copy" writes your own copy to `<data folder>/cmdlists/`; edit it
  with any text editor and press "Reload". **Your copy is used instead of the
  built-in list and updates never change it**; "Use built-in" deletes it to
  go back. A file with an error is ignored (the built-in list is used) and
  Settings says exactly what is wrong. The folder has a README with the
  format.

### Changed
- Juniper Debug and Linux Capture lists: removed the "Ctrl+C" entries (just
  press Ctrl+C).

### Fixed
- A list with two identical commands or section titles no longer fails to
  open.

## [1.0.3] - 2026-11-13

### Fixed
- **Highlight rules work on serial consoles.** Output was highlighted piece by
  piece as it arrived, and a serial console delivers a few bytes at a time, so
  an IP address split across two reads was never matched and stayed white.
  ZapTerm now highlights whole lines; an unfinished line (a prompt, the keys
  you type) is shown after 25 ms if nothing else arrives.

### Changed
- FortiGate Debug list: removed the "Ctrl+C" entry (just press Ctrl+C).

## [1.0.2] - 2026-11-13

### Fixed
- **The Linux .deb installs next to ZAPX.** The executable was still called
  `app` (the internal crate name), so ZapTerm's package tried to overwrite
  ZAPX's files with the same names (`app.png` icons…) and `apt` refused to
  install it. The executable is now `zapterm`.

## [1.0.1] - 2026-11-13

### Fixed
- **No connection to an external font service on start.** The app's page
  still pointed at fonts.bunny.net (a preconnect plus a stylesheet the app's
  content security policy already blocked). The fonts were always bundled with
  the app, so nothing changes visually; ZapTerm just no longer reaches out.

## [1.0.0] - 2026-11-13

### Changed
- **ZAPX is now ZapTerm.** Same features as ZAPX 0.42.1, under the new name
  and app identifier (`app.zapterm.client`), so ZapTerm keeps its own data
  folder and can be installed next to ZAPX.

### Added
- **ZAPX data is imported on the first start**: when ZapTerm has no data yet
  and ZAPX's data folder is found (its default folder, or the one set in
  ZAPX's "Data folder" setting), ZapTerm copies ZAPX's sessions database,
  `vault.key` and catalog overrides. ZAPX's files are only read. Session logs
  stay in ZAPX's folder.
- **Saved passwords come along**: a credential ZapTerm doesn't find in its own
  OS keyring entry is read from ZAPX's and copied over (ZAPX's entry stays, so
  ZAPX keeps working).
- **ZAPX scripts keep working**: `import zapx` is an alias of the new
  `zapterm` scripting module.

### Compatibility
- Backups (`.zapxb`), session and macro exports and highlight-rule files keep
  their formats, so files move freely between ZAPX and ZapTerm.
- Environment variables are now `ZAPTERM_*` (e.g. `ZAPTERM_DATA_DIR`), and the
  folder-sync file is `zapterm-sync.zapxb`, so ZapTerm and ZAPX don't
  overwrite each other in a shared sync folder.
