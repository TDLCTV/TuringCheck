# Changelog

## 0.11.4 — 2026-12-23

- **Discussions**: a new kind of checklist whose lines are subjects to talk about. You and the AI answer each other in the notes, nothing is validated, and you close a subject when it is over.
- **Categories**: checklists can be put in categories that fold, from their menu, from a selection or by dropping them on a title.
- **Git checks in their own panel**: the simple checklists an AI makes in a git project leave the main list for a compact side panel, by branch and by commit. It stays closed until you open it, and is neither counted nor announced. Settings: off, counted, width.
- **Markdown in the notes**: titles, bold, italic, lists, boxes, tables, quotations, code and web links are laid out in the notes, the journal and the embedded `.md` files. Links open in the browser; pictures of the web are never loaded. It can be turned off in the settings.
- **Typing is no longer interrupted**: when an AI changed the project, the screen was redrawn under the keys, together with the notification. It now waits for a pause of the user. The search field of the journal keeps the keyboard too.
- **Fragile zones judged by the AI**: the count of problems per zone is replaced by the opinion of the AI: which parts are fragile, to watch or solid, why, and what to check when they change (new tool `turingcheck_zones`). The AI is asked to look again when new problems are reported.
- **Selection with the mouse**: press on an empty place (margin, space between two checklists) and drag to draw a box, as on the Windows desktop. Ctrl or Shift adds to the selection, Esc gives back the one before, and the list scrolls when the mouse reaches its edge. It works in the checklists, the archive, the journal and the list of projects. A click on an empty place forgets the selection.
- **New kinds of checklist**: *Bugs* (the AI fixes, you confirm or answer "Still there"), *Questions* (the AI asks, you answer in a note, then "Answered" gives it back), *Before a release* (checks to run again each time: the validated lines stay, ticked) and *My tasks* (for you only: the AI is not asked for them unless one is blocked). The kinds are now in one "Kind" entry of the menus.
- **Closing an idea on request**: when the user asks for it in the conversation, the AI can close an idea or a question without waiting for "To do".
- **Notification**: TuringCheck's own notification no longer stays on the screen when two arrive at the same moment.
- **Filters**: each project finds its own filters again after a restart, whatever project was open when the window closed. The filters of the Archive and Journal screens are kept too.
- **To another project**: lines and checklists move to another project, with their notes and files, from the right-click menu or by dropping them on a project of the left column (Ctrl: copy). One undo takes both sides back.
- **Copy, cut and paste** lines and checklists, with Ctrl+C, Ctrl+X, Ctrl+V or the menus, inside a project or between two.
- **Whole project**: a right click on a project, on the Checklists or Journal tab, or on the empty part of these screens marks everything as seen, validated, problem, ignored, abandoned, read or no longer valid. The menu of a checklist also has "problem" and "seen".
- **"Checklists"** is the new name of the "Tests" tab.
- **Notes on a line to confirm** (double validation) are given to the AI until it answers.
- **Busy computer**: a second click no longer adds the same note twice, a note shows at once while it is saved, and the background checks no longer pile up in front of the actions of the user.
- **Speed**: the Help screen measures the disk, the drawing and the images per second, to find what makes the interface slow.
- **Security**: an archive or a checklist coming from someone else can no longer name a folder outside of its own data; links are never followed; the folder an assistant may use is limited.
- **New, renamed and copied projects**: the left column looks for them by itself and has a refresh button. A renamed project keeps its labels, choices and embedded files; a copy gets its own.
- **AI instruction files of new projects**: an option, off by default, creates them for the projects of the workspaces without opening them.
- **Light interface** for small computers (no blur, no animation, fewer checks), chosen by itself on an ARM Linux computer.
- **Rules of the labels**: a label can carry a rule written by the user, which can be turned off. The AI finds the active rules in its guide and, in `AI_TODO.md`, beside the lines concerned. A label on a checklist counts for all its lines and comes first. A rule can also give the element to the AI until it has answered. The built-in labels never carry a rule. A new label, "Details wanted", comes with its rule.
- **Whole checklists**: the right-click menu of a checklist, or of several, validates, ignores, abandons or resets all their lines, with one undo. It replaces "Archive every line".
- **Workspaces** fold and unfold in the left column; once folded, their name shows the total of the lines waiting.
- **Faster projects**: a project already seen shows at once, then is drawn again only if its files changed; the files that did not change are no longer read again, which matters most on a network drive. The place in a long list of projects is kept.
- **Built-in labels**: they start with a capital letter (for example "In progress"), and their spelling can be changed in the label manager.
- **Labels**: long names and commas are kept; "New label" no longer replaces the labels already there; double-click edits a label, right-click makes it global.
- **Nightly**: its warning can be made small and grey; the version then shows in the window title.
- **Translation**: the cross of the notification window, the "clipboard unavailable" message and the note asking to restart the assistant are now in English and in French.
- **AI guide**: `AI_INSTRUCTIONS.md` no longer holds the path of the attached files on this PC, so it can be shared between PCs.
- **Lists of ideas**: a third kind of checklist, for ideas, options or decisions. Each line has two buttons, "To do" and "No thanks". An approved idea stays in the checklist and is given to the AI in `AI_TODO.md` and `turingcheck_todo` as an idea to build; the AI builds it, adds the lines that test it, then closes it. A declined idea is archived as abandoned. An idea without answer waits, and the AI cannot close it.
- **Converting a checklist**: the menu of a checklist, the selection bar and the new tool `turingcheck_convert` turn a checklist into a list of ideas (or back). The lines the user had already validated come back from the archive as approved ideas, so the AI finally sees them.
- **Counter "waiting for the AI"**: it also counts the approved ideas.

## 0.11.3 — 2026-12-23

- **Search**: a cross in the search field (tests and archive) empties it in one click, and the text typed is no longer grey.
- **Long lists**: lines far from the screen are no longer drawn, and only the first lines are animated.
- **Changed settings**: a category of the settings shows only what differs from the normal value.
- **Updates** have their own category in the settings, with a button that opens the page of the versions; they are no longer presented as a module. Modules are sorted by group.
- **No more flicker**: the update window changes in place during a download, the left column no longer plays its animations at each refresh, the mark of the current tab no longer slides at each redraw of the settings, hiding the left column does not draw the window again, the quick test card and the quote of pasted files only enter once, and a refresh during the entrance of a screen no longer cuts it. What is under the mouse no longer plays its hover effect at each refresh.
- **Left column**: the name of a project stays readable when it carries labels.
- **Rule of the journal for the AI**: also in the short block that is always read, and more precise in the light guide.
- **Modules** are shown as tiles that fold and unfold.
- **Mention of a journal entry**: its `#` is copied with a button, or written in the note of the open line from its menu. It becomes a link in the notes, and the AI can read what it points at.
- **Problem without a note**: in the quick tests and the pinned window, "Without a note" sends a line back as it is. A question asks first; it can be turned off in the settings.
- **Order of the labels**: drag a label to change its place, on a line, a checklist, a section, a note, a file, a journal entry, an archived line or a project, and in the list of the settings.
- **Complete list for the AI**: `AI_TODO.md` now gives the steps, the expected result, the last answer of the AI, what the `#` mentions point at, the context and the full text of the ideas. The AI no longer has to open the checklists.
- **Versions of that list**: each project can go back to an older one ("AI instruction" screen), with a general setting. A window compares them: what they hold, the version, branch and commit that brought them, and the estimated tokens for Claude.
- **Custom list**: each instruction, each content and each limit of that list is on or off, for one project or as the general list. Each choice shows its estimated cost in Claude tokens, and the text the AI will read is shown at once. What is hidden is counted, so the AI never thinks everything is done.
- **Nightlies**: a test version looks for the next test versions and for the final ones. A final version is never offered a test version. A test version says so in red, and gives way to a newer final version.
- **Mention of an archived line**: its `#` is copied with a button or a right click. When the AI adds a line that follows another one, the `#` of that line is written in it.
- **Cross of the labels**: it takes the place of the dot, and no longer covers the name.

## 0.11.1 — 2026-12-23

- **Menu of labels**: it stays open and still while labels are chosen, and closes with a click outside it, also in the pinned window, or with Esc.
- **Smoother**: the background and the cards no longer compute a blur at each frame, long lists appear at once, and the details of a line are only drawn when it opens.
- **Labels at hand**: a small "+" beside the labels of a line, a checklist or a section; a cross on the label under the mouse removes it.
- **Mentions**: one or several selected lines dropped in a text field write their `#` mentions there. Mentions also show in the text of a line.
- **Adding a line**: the field stays at the bottom of the window while its checklist is on the screen (setting). Pictures and files can be pasted or dropped in it: they join the first note of the line.
- **Mentions of archived lines**: they show the text of the line and open it in the archive, instead of a bare identifier.
- **Pinch**: two fingers on a touchpad or a touch screen change the size of the lists (settings: on or off, speed).
- **Light guide for the AI**: a short guide read only when it is needed, with the details in a second file, to save tokens. Chosen for each project ("AI instruction" screen), with a general setting; the full guide stays the default.
- **Clearer rule for the AI**: any change the user can see, hear or install requires a checklist, even a small one, and a screenshot made by the AI does not replace it (full and light guides).
- **Updates**: after an update of a copy installed for all users, TuringCheck opens again with normal rights, no longer as an administrator.
- **Settings in a file**: the settings, labels and models can be exported to a file, and imported, without any project.

## 0.11.0 — 2026-12-23

- **Several elements at once**: lines, checklists, archived lines, journal entries and projects can be selected together (the button beside the zoom, Ctrl + click, Shift + click, Ctrl+A), then validated, moved, labelled, archived or deleted in one action that Ctrl+Z takes back. Selected lines are dragged together.
- **Labels everywhere**: bug, critical, to test, in progress, done, cosmetic, question, and your own, with colours. They go on lines, checklists, sections, notes, files, archive, journal, projects and workspaces. A filter shows only one label, and Settings › Labels renames, colours or deletes them everywhere. The assistant can read, set and use them to reorganise a checklist.
- **Edit in place**: a double click on a line, its steps, its expected result, a checklist title or its context, or your own journal entry, edits it on the spot, as notes already did.
- **Size of the lists**: the checklists and their lines have their own zoom (buttons, or Ctrl + mouse wheel); the bars on top keep their size.
- **Areas**: the left column, the right column of "AI instruction" and the top bars are resized with the mouse. The left column hides with a button or Ctrl+B.
- **Hidden projects**: a project can be hidden in its workspace. Right-click the workspace to show everything, take projects out of the mask, then filter again.
- **Updates** (optional module, off until you agree): looks for a new version on the GitHub page of TuringCheck, verifies the downloaded file, and installs it only after your click. Nothing about you is sent. The `.deb` package is only told that a version exists.
- The menu of a project or a workspace (right click) also copies its path; removing one from the list can be undone.

## 0.10.0 — 2026-12-23

- TuringCheck runs on **Linux** (x86_64): a `.deb` package for Debian and Ubuntu, and a portable `.tar.gz`. `build.sh` and `tools/package.sh` build them.
- On Linux, two folders whose names differ only by the case are two projects, the settings go to `~/.config/TuringCheck` when the folder of the program cannot be written, and "Show the file" selects it in the file manager when the desktop allows it.
- The settings no longer speak of Windows on other systems, and hide the background effects that only exist there.
- Once installed, TuringCheck keeps its data (settings, files of the notes) in the folder of the user account, no longer in the folder of the program; data already there is moved at the first start. The portable version does not change.
- The uninstaller closes TuringCheck and its AI tool, leaves no folder behind, and asks whether to delete the data (no by default).
- A pinned section, or a pinned checklist, stays on the screen when it is empty, also with the filter "To test". A new section is shown at once, with the caret in the field that adds its first line.
- The page scrolls when a line, a section or a checklist is held near its top or its bottom. The speed is a setting.
- "To do now" tints one line out of two, like the checklists.
- Help: how to remove a tool from the assistant.

## 0.9.0 — 2026-12-22

- Checkdeck is now called **TuringCheck**: program (`TuringCheck.exe`, `turingcheck-mcp.exe`), interface, data folders and AI tools (`turingcheck_*`).
- Nothing to do by hand for your data: the `checkdeck/` folder of a project, the `CheckdeckData/` folder, the pointers in the AI files and the settings are taken over at the first opening. The former tool names and exports are still accepted.

## 0.8.0 — 2026-12-22

- Undo and redo: Ctrl+Z, Ctrl+Y (or Ctrl+Shift+Z) and two buttons beside the tabs. Every action on checklists, lines, notes, files, archive and journal can be taken back until Checkdeck closes; deleted files are only put aside until then. What an AI wrote in the meantime stays. The number of actions kept is a setting (0 turns it off).
- Sections can be put in order with the mouse, or moved to another checklist with their lines. The menu of a section also pins it: a pinned section stays when it is empty. "New section" in the menu of a checklist.
- Drag and drop: something dropped on what follows it now lands after it (before, nothing moved).
- "To do now": a filter by project, and the lines shown under their project, checklist and section.
- Projects no longer mix: the branch and version filter could list those of the project shown before, folded sections and lines being typed were shared between checklists of the same name, and a late answer could replace the project just opened.
- The data of Checkdeck can leave the folder of the program: Windows account or any folder (Settings › Data and files).
- Export and import in one .zip file: one project or all of them, with or without the files and the settings. An import only adds what is missing.

## 0.7.4 — 2026-12-22

- Drag and drop works in the real window: the window no longer keeps the drags for itself (lines, checklists). Files dropped from the file explorer are still attached, now read by the page.
- Each screen (Tests, Archive, Journal…) keeps its scroll position and the field being typed in when you come back to it. "I have read" in the Journal no longer moves the page.
- A new checklist appears on top with the caret in its first line, whatever the filters (which are no longer reset); it becomes an ordinary checklist after five minutes without a new line.
- The section of a new line is chosen beside the field, "no section" by default, and remembered for each checklist. Lines without a section are drawn before the sections.
- A double click on one of your notes edits it in place, the caret where you clicked (Ctrl+Enter or a click outside saves, Esc cancels).
- Answering a journal entry marks it as read. The "To do now" button no longer disappears, and the screen says how it is ordered: lines the AI marked as important, its other messages not read, then the oldest lines.

## 0.7.3 — 2026-12-22

- The AI tool no longer depends on a restart of the assistant: the program kept by a conversation is now a relay that, for each request, starts the newest `checkdeck-mcp` on the disk to do the work. An update of Checkdeck is used at once by the conversations already open (those started with 0.7.3 or later). Only a brand-new tool still needs a restart to be listed.
- When a conversation cannot see a tool of the installed version, Checkdeck writes one critical entry in the journal asking to restart the assistant, and tells the assistant too.
- A critical journal entry that is not read is announced once by a notification.

## 0.7.2 — 2026-12-22

- A checklist, a line, a note, an archived line or a journal entry keeps the fields it does not know: a program older than the file (for example the AI tool of a conversation opened before an update) no longer erases what a newer version wrote.

## 0.7.1 — 2026-12-22

- The number on the taskbar icon (and in the window title) counts the open project only; a setting brings back the total of every known project.

## 0.7.0 — 2026-12-22

- Fragile zones: each line has a zone, the part of the product it tests in one or two words. The AI sets it on the lines it creates and reuses the zones that exist (they are listed at the end of `AI_TODO.md`); the user can change it from the menu of a line.
- Checkdeck counts the problems reported per zone, archived lines included, and shows them as bars at the top of the Archive screen: the zone that breaks most comes first.

## 0.6.0 — 2026-12-22

- Journal (new tab): the notes of the AI — advice, warnings, limits, things it could not verify — and the ideas, each kept with the version, the branch and the commit of the moment, and with "when this matters". Stored in `checkdeck/journal/journal.jsonl`, with a readable copy `checkdeck/JOURNAL.md`.
  - "I have read it" and "I do not understand": the second sends the note back to the AI, which must explain it again.
  - Importance: information, important, critical (red until read). Filters, search by word, version or commit.
  - Idea box: the user and the AI write ideas; an idea kept becomes a checklist line.
  - AI tools `checkdeck_journal` and `checkdeck_journal_reply`; the instructions ask the AI to write there what it would only say in the conversation.
- "To do now" (left column): the lines waiting for the user in every known project, most serious first, then oldest.
- Pinned checklists stay on top. Checklists can be put in the order you want by dragging their title.
- Lines can be dragged with the mouse: before another line, into a section, or into another checklist.

## 0.5.0 — 2026-12-22

- Optional modules (Settings › Optional modules): a feature that relies on a tool outside Checkdeck is a module that can be turned off completely.
- Git module, read only (the files of `.git` are read; nothing is written and git is never run):
  - each validation or problem keeps the commit and the branch of the moment;
  - a line validated on a commit that is no longer the current one is marked "Older commit";
  - the Tests screen can show one branch or one version, kept per project.
  - Off: no origin on new checklists, no commit on the lines, nothing read from `.git`.
- A line can be moved, with its notes and files, to another checklist or to a new one (line menu).
- Settings screen: search over every setting, one big button per category, a plain explanation under each setting, "On / Off" beside each switch, and a button back to the normal value.

## 0.4.5 — 2026-12-22

- The dot beside a project tells whether the AI instructions are in place: green when an instruction file points to Checkdeck, orange when none does, grey for a folder that is not a project yet.

## 0.4.4 — 2026-12-22

- Each project keeps its own filters and search: coming back to a project restores them, also after a restart.

## 0.4.3 — 2026-12-22

- Highlight of the AI: the message stays on the line after "I have read it"; the button then shows "Read" with a check and a second click takes the confirmation back. The message is also shown on archived lines.
- Filters of the Tests screen: several can be chosen at once; "All" replaces the others.
- The filter "All" loads the archived lines as soon as the project opens or the Tests screen comes back.
- No notification for an action of the user (for example "Put back to confirm").
- A late answer of the background refresh no longer brings back the state from before a click.

## 0.4.2 — 2026-12-22

- The AI can highlight a line with a message (`checkdeck_highlight`, or the `highlight` field): the line stays highlighted until the user clicks "I have read it"; the confirmation comes back to the AI as a note. An important highlight is drawn in light red.
- Lines added by the AI carry a "New" mark until the user opens them or acts on them.
- New category "Abandoned" (line menu), with its filter in Tests and in the Archive.
- The filter "All" shows everything: lines to do and the archived ones (validated, ignored, abandoned).
- Notifications: Checkdeck has its own small notification window, shown even when Windows is on "do not disturb" (setting: Windows, Checkdeck or both; duration).
- Pinned widget: plain transparency is the default; the blurs need the Windows "Transparency effects" and the settings say so.
- Self-test `CHECKDECK_WIDGET_TEST=<folder>`: saves a picture of the widget with each background and of the notification window.

## 0.4.1 — 2026-12-22

- Filters "Validated" and "Ignored" of the Tests screen draw the archived lines inside their checklist, like normal lines (green: validated, accent colour: closed by the AI, grey: ignored). New filter "To confirm". The Archive screen gets its own filters and a search.
- The note being written is saved before an action that moves the line (validate, problem, rework, ignore; buttons and keys).
- Keys on the line under the mouse need Shift by default.
- A line of a double-validation checklist can be put back "to confirm" from its menu.
- Pinned widget: the background effect is a choice (plain transparency, light blur, frosted glass, system glass), applied at once on the open widget.
- Screen capture asked from the pinned widget opens its editor in the main window.
- Notifications: the program declares its name to Windows at start, as an uninstalled program must do to show them.
- A `checkdeck` folder that comes from a git clone (no empty `checklists` folder) is recognised; a leftover `.checkdeck` is merged into it.
- The AI instructions ask for a `section` on every line of a long checklist.

## 0.4.0 — 2026-12-22

- Checklists: right-click menu (fold, rename, convert between simple and double validation, pin, show the file, copy its path, archive every line, delete). A pinned checklist stays when it is empty.
- Sections: a line can belong to a named section (`section` in the JSON, "Section…" in the menu of a line); sections fold and show their progress. One line out of two is tinted (setting).
- The toolbar of the Tests and Archive screens (counters, filters, search, buttons) stays visible while scrolling.
- Filters "Validated" and "Ignored" list the archived lines under the checklists.
- Mentions: typing `#` or `@` in a note, then clicking a line or a note, writes `#line` or `#line.note`; a mention is a link to that line.
- Keys V, P, I, N act on the line under the mouse (setting: key alone, with Shift, Alt or Ctrl, or off).
- Archived files: new default "keep until Checkdeck closes", and an age limit in hours or days.
- The window reopens where it was left (screen, open lines, scroll, notes being written); closing waits for this to be saved.
- Screen capture takes every screen, laid out like the desktop, before cropping.
- Pinned widget: glass effect that stays see-through on an inactive window (Windows accent policy instead of the system backdrop).
- `checkdeck_todo` says which project folder it read and lists the other known projects with lines waiting.

## 0.3.2 — 2026-12-22
- Notifications now come from every known project, not only the one on screen.
- Fixed: no notification while the window was minimized.

## 0.3.1 — 2026-12-22
- The pinned window is now a widget: no frame, see-through with a glass effect, more opaque while it has the keyboard.
- Its height follows its content and never exceeds the screen (the content scrolls instead); it stays inside the screen.
- New settings: opacity, blur and width of the widget.
- Fixed: the widget was opaque whenever another program was active (the system backdrop turns solid on an inactive window).
- ChatGPT Codex: named in the settings, MCP command in the help screen and in docs/MCP.md.
- Assistants in a web chat (ChatGPT in the browser): copy the request, paste the answer.

## 0.3.0 — 2026-12-22
Prepared for public use.
- Licence: GNU GPL version 3 or later.
- A project that already has its own `checkdeck` file or folder is never written: Checkdeck uses `.checkdeck/` there.
- A folder that holds several projects, opened as a project, is offered as a workspace.
- Fixed: a project named `checkdeck` hid the other projects of its workspace.
- Settings and embedded files fall back to the user's application-data folder when the folder of the executable cannot be written.
- Pointers for Gemini CLI (`GEMINI.md`), GitHub Copilot (`.github/copilot-instructions.md`) and Cursor (`.cursor/rules/checkdeck.mdc`), each with its setting.
- Help screen: first steps, keys, MCP command ready to copy, data location.
- English README, portable package script (`tools/package.ps1`).
- Removed the unused "pinned window opacity" setting.

## 0.2.0 — 2026-12-22
- Visible `checkdeck/` folder; embedded files stored outside the project.
- Question before adding pointers to `CLAUDE.md` / `AGENTS.md`.
- Double validation, re-test option, severity, labels, git origin, models, acceptance report.
- Quick test mode, pinned window, global shortcuts, screen capture, picture editor, line marker.
- Counters, taskbar badge, notifications, MCP server.

## 0.1.0 — 2026-12-22
- First prototype: checklists, notes with embedded files, AI instruction, archive and cleaning.
