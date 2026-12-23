/* TuringCheck — second part of the interface: quick test mode, annotation of pictures and text files,
   badges, notifications, checklist models, report, and the question about the AI pointers. */
'use strict';

const X = {
  projView: {},
  userAct: new Map(),
  badges: { projects: {}, total: 0 }, quick: { id: '', i: 0, note: false, pin: '' },
  overlay: !!window.__OVERLAY__, returnFocus: false, tick: 0, editor: null, pick: null, hover: '', archTab: 'all', archUsed: new Set(), sessTimer: 0, sessionReady: false,
  watch: { seen: null, since: Date.now() - 2000, last: 0, busy: false },
};

Object.assign(ICON, {
  bolt: P('<path d="M13 3L5 13.5h6L10 21l8-10.5h-6z"/>'), pin: P('<path d="M9 4h6l-1 6 3 3H7l3-3z"/><path d="M12 13v7"/>'),
  camera: P('<path d="M4 8h3l1.5-2.5h7L17 8h3v11H4z"/><circle cx="12" cy="13" r="3.2"/>'),
  pen: P('<path d="M4 20c2-6 5-3 7-7s3-7 6-8 3 3 0 5-6 3-8 6"/>'), tag: P('<path d="M4 4h7l9 9-7 7-9-9z"/><circle cx="8.3" cy="8.3" r="1.2"/>'),
  skip: P('<path d="M5 6l8 6-8 6zM16 6v12"/>'), branch: P('<circle cx="7" cy="5.5" r="2"/><circle cx="7" cy="18.5" r="2"/><circle cx="17" cy="8.5" r="2"/><path d="M7 7.5v9M17 10.5c0 4-10 2-10 6"/>'),
  arrow: P('<path d="M5 19L19 5M10 5h9v9"/>'), circle: P('<ellipse cx="12" cy="12" rx="8.5" ry="6.5"/>'), square: P('<rect x="4.5" y="6" width="15" height="12" rx="1.5"/>'),
  type: P('<path d="M5 6h14M12 6v13M9 19h6"/>'), crop: P('<path d="M7 3v14h14M3 7h14v14"/>'), report: P('<path d="M6 3.5h9l4 4V20.5H6z"/><path d="M9 12h7M9 15.5h7M9 8.5h3"/>'),
  bell: P('<path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15z"/><path d="M10 20a2 2 0 0 0 4 0"/>'),
});

Object.assign(window.I18N.en, {
  f_abandoned: 'Abandoned', af_abandoned: 'Abandoned', reason_abandoned: 'Abandoned', abandon: 'Abandon (will not be done)', abandoned_toast: 'Line abandoned and archived',
  new_line: 'New', new_hint: 'Added by the AI and not opened yet. Click to mark as seen', hl_title: 'The AI asks you to read this', hl_important: 'Important — the AI needs you here', hl_ack: 'I have read it', hl_done: 'The AI will see that you read it',
  notify_style: 'Where notifications appear', ns_both: 'Windows and TuringCheck', ns_windows: 'Windows only', ns_both_unix: 'System and TuringCheck', ns_windows_unix: 'System only', ns_turingcheck: 'TuringCheck only (shown even in "do not disturb")', notify_seconds: 'Time the TuringCheck notification stays', we_hint2: 'The blurs need "Transparency effects" turned on in Windows (Settings › Personalisation › Colours); without it they are plain and opaque',
  hl_read: 'Read', hl_unread: 'Not read', hl_undo: 'Click to mark as not read', hl_undone: 'Marked as not read', filter_hint: 'Several filters can be chosen at once',
  dot_linked: 'AI instructions in place', dot_unlinked: 'TuringCheck project, but no AI instruction file points to it (see the AI instructions tab)', dot_none: 'Not a TuringCheck project yet',
  s_modules: 'Optional modules', modules_hint: 'A module adds features that rely on a tool outside TuringCheck. Each one can be turned off completely; TuringCheck then works exactly as without it.',
  module_git: 'Git module', module_git_hint: 'Reads the branch and the commit of the project (files of .git, read only: nothing is ever written and git is never run). Off: no origin on new checklists, no commit on the lines.',
  git_stamp: 'Keep the commit and the branch of each validation or problem', git_stale: 'Mark the lines validated on a commit that is no longer the current one',
  git_tested: 'Verdict given on commit {c} (branch {b})', git_stale_badge: 'Older commit', git_stale_hint: 'The project is now on commit {c}: the code changed since this validation',
  origin_filter: 'Show one branch or one version', origin_all: 'All branches and versions', origin_current: 'Current branch ({b})',
  move_line: 'Move to another checklist…', move_new: 'New checklist…', moved: 'Line moved',
  badge_scope: 'What the number on the icon counts', bs_project: 'The open project only', bs_all: 'Every known project',
  f_done: 'Validated', f_ignored: 'Ignored', f_review: 'To confirm', af_all: 'All', af_ok: 'Validated', af_ai: 'Closed by the AI', af_ignored: 'Ignored', back_review: 'Put back to confirm', archived_tag: 'archived',
  widget_effect: 'Pinned widget: what is behind it', we_none: 'Plain transparency', we_blur: 'Light blur', we_acrylic: 'Frosted glass', we_system: 'System glass (solid when not active)', we_hint: 'applied at once on the open widget', cl_open: 'Unfold', cl_close: 'Fold', to_double: 'Convert to double validation', to_simple: 'Convert to a simple checklist', pin_cl: 'Pin (kept even when empty)', unpin_cl: 'Unpin', pinned: 'Pinned: kept even when empty',
  show_file: 'Show the file', copy_path: 'Copy the path of the file', archive_cl: 'Archive every line', archive_cl_q: 'Archive the {n} line(s) of this checklist as "ignored"?', archived_n: '{n} line(s) archived',
  section_edit: 'Section…', section: 'Section', section_hint: 'Lines with the same section are grouped under its title. Empty: no section.', section_known: 'Existing: {list}', copy_mention: 'Copy its mention (#id)',
  pick_hint: 'Click a line or a note to mention it (Esc: cancel)', hover_keys: 'Keys V, P, I, N on the line under the mouse', hk_off: 'Off', hk_plain: 'Key alone', hk_shift: 'With Shift held', hk_alt: 'With Alt held', hk_ctrl: 'With Ctrl held', hk_hover: 'Line under the mouse: validate, problem, ignore, note',
  restore_session: 'Reopen where I left: screen, open lines and notes being written', zebra: 'Tint one line out of two', policy_keep_session: 'Keep them until TuringCheck closes', until_close: 'deleted when TuringCheck closes',
  archive_expire: 'Delete kept files after', archive_expire_d: '0: never.', unit_hours: 'hours', unit_days: 'days',
  help: 'Help', welcome_which: 'One project: "Open a project". A folder that holds several projects: "Open a workspace", its projects are then listed on the left.',
  instruction_gemini_md: 'Add a pointer in GEMINI.md (Gemini CLI)', instruction_copilot: 'Add a pointer in .github/copilot-instructions.md (GitHub Copilot)', instruction_cursor: 'Write the rule .cursor/rules/turingcheck.mdc (Cursor)',
  help_start: 'First steps', help_keys: 'Keyboard', help_rm: 'Remove a tool from the assistant', help_rm_d: 'To take TuringCheck away, or an old tool that is still listed (for example "checkdeck", its former name). Your checklists are not touched.', help_rm_1: '1. See the tools and their names', help_rm_2: '2. Remove one: replace the name if needed', help_rm_3: '3. Close the assistant completely (also its icon near the clock), then open it again. If the command says that the tool is in another scope, use --scope local or --scope project instead of --scope user.', help_mcp: 'Tool for AI assistants (MCP)', help_data: 'Your data',
  help_s1_t: 'Open a project', help_s1_d: 'TuringCheck creates a "turingcheck" folder in it (".turingcheck" if that name is already used) and asks whether it may tell your AI assistants (Claude Code, ChatGPT Codex, Gemini, Copilot, Cursor).',
  help_s2_t: 'Let the AI write the checklists', help_s2_d: 'After an update, the assistant adds the checks only a human can do. You can also write lines yourself.',
  help_s3_t: 'Test', help_s3_d: 'Validate a line, or report a problem with a note, a screenshot (Ctrl+V), a quotation or a file. Right-click for more.',
  help_s4_t: 'The AI reads and answers', help_s4_d: 'It reads AI_TODO.md, fixes, then closes the line: archived, or sent back to you for a re-test (your choice in the settings).',
  help_s5_t: 'Keep the history', help_s5_d: 'Closed lines go to the archive with their notes. Export an acceptance report from the Archive tab.',
  hk_paste: 'Paste a screenshot or a file in the open line', hk_send: 'Send the note', hk_quick: 'Quick test: validate, problem, skip, back, ignore, note, capture', hk_sev: 'Quick test: severity of the problem', hk_global: 'Pinned window: validate, problem, skip, ignore, note',
  help_mcp_d: 'Optional. Run the command of your assistant once in a terminal: it then gets ready-made commands instead of editing the files. It is a local program: nothing is published or sent.', help_mcp_chatgpt: 'ChatGPT works through Codex (terminal, editor extension or desktop app), which reads AGENTS.md. For the ChatGPT chat on the web, use copy and paste: "AI instruction" tab of a project.', help_mcp_none: 'turingcheck-mcp is not next to the program. Put it in the same folder to use it.',
  help_data_d: 'Settings, models and embedded files are kept here. The checklists stay in each project.', help_private: 'TuringCheck works offline: no account, no telemetry, nothing sent.', help_license: 'Free software under the GNU General Public License, version 3 or later. No warranty. The LICENSE file comes with the program.',
  overlay_blur: 'Pinned widget: blur what is behind it (glass effect)', widget_opacity: 'Pinned widget: opacity while you work elsewhere', overlay_hint: 'it becomes opaque when it has the keyboard; reopen it to apply', overlay_width: 'Pinned widget: width in pixels (the height follows the content)',
  chat_title: 'Assistant in a chat (ChatGPT in the browser…)', chat_intro: 'A chat on the web cannot read your files. Copy the request, paste it in the chat, then paste its answer here: notes, closed lines and new checklists are applied.', chat_copy: 'Copy the request for the chat', chat_paste: 'Paste the answer of the chat', chat_paste_d: 'Paste the whole answer: TuringCheck only reads the JSON block at the end.', chat_answer: 'Answer of the assistant', chat_apply: 'Apply', chat_copied: 'Request copied: paste it in the chat', chat_done: 'Applied: {closed} line(s) closed, {notes} note(s), {lists} checklist(s), {lines} line(s) added', chat_errors: 'Not applied:', chat_no_json: 'No TuringCheck block found in this text. Ask the assistant to end with the JSON block.',
  ws_offer_t: 'This folder contains several projects', ws_offer_d: 'It looks like a workspace, not a project. As a workspace, its projects are listed on the left and TuringCheck only creates its files in the project you open.', ws_offer_only: 'One of its projects is named "turingcheck", so this folder can only be opened as a workspace: its projects are listed on the left.', ws_offer_no: 'A single project', ws_offer_ws: 'A workspace (recommended)', ws_offer_as: 'Open this folder as', open: 'Open', ws_added: 'Workspace added: choose a project on the left',
  ptr_title: 'Tell the AI assistants of this project?', ptr_yes: 'Add the pointers', ptr_no: 'Not in this project',
  ptr_text: 'TuringCheck can add a short block to the files your assistants read in this project (CLAUDE.md, AGENTS.md and those chosen in the settings), pointing to its instruction file. Without it, an AI does not know it must prepare the checklists and read your notes. Nothing else in these files is changed.\n\nYou can change this later in the "AI instruction" tab, or choose "always" in the settings.',
  ptr_add: 'Add the pointers', ptr_remove: 'Remove the pointers', pointer_mode: 'Pointers in the assistants\' files', pm_ask: 'Ask at the first opening of a project', pm_auto: 'Always add them', pm_never: 'Never',
  files_location: 'Where embedded files are stored', fl_app: 'With the TuringCheck data', fl_appdata: 'In AppData', fl_appdata_unix: 'In my user account', fl_temp: 'In the temporary folder', fl_project: 'Inside the project (turingcheck folder)', files_now: 'Now:',
  resolved_action: 'When the AI closes a line', ra_archive: 'Archive it at once', ra_retest: 'Send it back to me to test again', group_by: 'Separators between checklists', gb_none: 'None', gb_version: 'By version', gb_branch: 'By branch', gb_version_branch: 'By version and branch',
  retest: 'To test again', severity: 'Severity', sev_blocking: 'Blocking', sev_annoying: 'Annoying', sev_cosmetic: 'Cosmetic', tags: 'Labels', tags_edit: 'Labels', tags_hint: 'Separated by commas',
  no_origin: 'Unknown origin', version: 'Version', branch: 'Branch', ignore: 'Ignore (not applicable)', ignored_toast: 'Line ignored and archived', reason_ignored: 'Ignored',
  template: 'Model', tpl_none: 'None — empty checklist', save_template: 'Save as a model', tpl_saved: 'Model saved', tpl_name: 'Name of the model', s_templates: 'Checklist models', tpl_empty: 'No model yet. Save a checklist as a model from its menu.', tpl_lines: '{n} lines',
  export_report: 'Export the report', report_done: 'Report written: {file}', open_folder: 'Open',
  s_notify: 'Notifications', notify_enabled: 'Notify when the AI adds a checklist or answers a line', notify_sound: 'Play a sound', notify_volume: 'Sound volume', taskbar_badge: 'Show the number of lines to test on the taskbar icon', notify_test: 'Test',
  n_title: 'TuringCheck — {name}', n_new: 'New checklist: {t}', n_review: 'To confirm: {t}', n_retest: 'To test again: {t}', n_closed: 'Closed by the AI: {t}', n_answer: 'The AI answered: {t}', n_test: 'This is what a notification looks like.',
  s_shortcuts: 'Quick test and shortcuts', global_shortcuts: 'Shortcuts that work while another program is in front', sc_hint: 'Format: Ctrl+Alt+V (Ctrl, Alt, Shift, Super + one key). Empty: off. Validate, problem, skip, ignore and note only work while the pinned window is open.',
  shortcut_validate: 'Validate the line', shortcut_fail: 'Report a problem', shortcut_skip: 'Skip to the next line', shortcut_ignore: 'Ignore the line', shortcut_note: 'Write a note (then back to your program)', shortcut_capture: 'Capture the screen', shortcut_overlay: 'Show or hide the pinned window', shortcut_invalid: 'Unknown shortcut: the previous value is kept',
  quick: 'Quick test', pin: 'Pin on top', quick_exit: 'Leave', quick_done_t: 'Everything is tested', quick_done_d: 'No line is waiting for you in this project.', k_validate: 'Validate', k_fail: 'Problem', k_skip: 'Skip', k_back: 'Back', k_ignore: 'Ignore', k_note: 'Note', k_capture: 'Capture', quick_of: '{i} of {n}', last_ai: 'Answer of the AI',
  capture: 'Capture the screen', annotate: 'Annotate', annotate_text: 'Point at lines', ed_crop: 'Crop', ed_arrow: 'Arrow', ed_circle: 'Circle', ed_rect: 'Frame', ed_pen: 'Draw', ed_text: 'Text', ed_undo: 'Undo', ed_save: 'Embed', ed_hint: 'Drag on the picture. Enter: embed · Esc: cancel · Ctrl+Z: undo', ed_hint_crop: 'Drag to choose the area to keep, or go straight to the drawing tools.',
  mk_title: 'Point at the important lines of {name}', mk_hint: 'Click a line to mark it; Shift+click marks a range.', mk_comment: 'Comment (optional)', mk_none: 'Mark at least one line', mk_head: 'Annotated extract of {name} — lines marked >> are the ones to look at', no_annot: 'This kind of file cannot be annotated',
});
Object.assign(window.I18N.fr, {
  f_abandoned: 'Abandonnées', af_abandoned: 'Abandonnées', reason_abandoned: 'Abandonné', abandon: 'Abandonner (ne sera pas fait)', abandoned_toast: 'Ligne abandonnée et archivée',
  new_line: 'Nouveau', new_hint: 'Ajoutée par l\'IA et pas encore ouverte. Cliquer pour marquer comme vue', hl_title: 'L\'IA vous demande de lire ceci', hl_important: 'Important — l\'IA a besoin de vous ici', hl_ack: 'J\'ai lu', hl_done: 'L\'IA verra que vous avez lu',
  notify_style: 'Où apparaissent les notifications', ns_both: 'Windows et TuringCheck', ns_windows: 'Windows seulement', ns_both_unix: 'Système et TuringCheck', ns_windows_unix: 'Système seulement', ns_turingcheck: 'TuringCheck seulement (visible même en « Ne pas déranger »)', notify_seconds: 'Durée de la notification TuringCheck', we_hint2: 'Les flous demandent les « Effets de transparence » de Windows (Paramètres › Personnalisation › Couleurs) ; sans eux le fond est uni et opaque',
  hl_read: 'Lu', hl_unread: 'Non lu', hl_undo: 'Cliquer pour remettre en non lu', hl_undone: 'Remis en non lu', filter_hint: 'Plusieurs filtres peuvent être choisis en même temps',
  dot_linked: 'Instructions IA en place', dot_unlinked: 'Projet TuringCheck, mais aucun fichier d\'instructions IA ne pointe vers lui (voir l\'onglet Instruction IA)', dot_none: 'Pas encore un projet TuringCheck',
  s_modules: 'Modules optionnels', modules_hint: 'Un module ajoute des fonctions qui s\'appuient sur un outil extérieur à TuringCheck. Chacun peut être coupé complètement ; TuringCheck fonctionne alors exactement comme sans lui.',
  module_git: 'Module git', module_git_hint: 'Lit la branche et le commit du projet (fichiers de .git, en lecture seule : rien n\'est jamais écrit et git n\'est jamais lancé). Coupé : pas d\'origine sur les nouvelles checklists, pas de commit sur les lignes.',
  git_stamp: 'Garder le commit et la branche de chaque validation ou problème', git_stale: 'Signaler les lignes validées sur un commit qui n\'est plus le commit actuel',
  git_tested: 'Verdict donné sur le commit {c} (branche {b})', git_stale_badge: 'Ancien commit', git_stale_hint: 'Le projet est maintenant sur le commit {c} : le code a changé depuis cette validation',
  origin_filter: 'Afficher une seule branche ou version', origin_all: 'Toutes les branches et versions', origin_current: 'Branche en cours ({b})',
  move_line: 'Déplacer vers une autre checklist…', move_new: 'Nouvelle checklist…', moved: 'Ligne déplacée',
  badge_scope: 'Ce que compte le nombre sur l\'icône', bs_project: 'Le projet ouvert seulement', bs_all: 'Tous les projets connus',
  f_done: 'Validées', f_ignored: 'Ignorées', f_review: 'À confirmer', af_all: 'Tout', af_ok: 'Validées', af_ai: 'Closes par l\'IA', af_ignored: 'Ignorées', back_review: 'Remettre « à confirmer »', archived_tag: 'archivée',
  widget_effect: 'Widget épinglé : ce qui est derrière', we_none: 'Transparence simple', we_blur: 'Flou léger', we_acrylic: 'Verre dépoli', we_system: 'Verre du système (uni quand il n\'est pas actif)', we_hint: 'appliqué tout de suite sur le widget ouvert', cl_open: 'Déplier', cl_close: 'Replier', to_double: 'Convertir en double validation', to_simple: 'Convertir en checklist classique', pin_cl: 'Épingler (gardée même vide)', unpin_cl: 'Désépingler', pinned: 'Épinglée : gardée même vide',
  show_file: 'Voir le fichier', copy_path: 'Copier le chemin du fichier', archive_cl: 'Archiver toutes les lignes', archive_cl_q: 'Archiver les {n} ligne(s) de cette checklist comme « ignorées » ?', archived_n: '{n} ligne(s) archivée(s)',
  section_edit: 'Section…', section: 'Section', section_hint: 'Les lignes de même section sont regroupées sous son titre. Vide : aucune section.', section_known: 'Existantes : {list}', copy_mention: 'Copier sa mention (#id)',
  pick_hint: 'Cliquez une ligne ou une note pour la mentionner (Échap : annuler)', hover_keys: 'Touches V, P, I, N sur la ligne sous la souris', hk_off: 'Désactivées', hk_plain: 'Touche seule', hk_shift: 'Avec Maj enfoncée', hk_alt: 'Avec Alt enfoncée', hk_ctrl: 'Avec Ctrl enfoncée', hk_hover: 'Ligne sous la souris : valider, problème, ignorer, note',
  restore_session: 'Rouvrir là où je me suis arrêté : écran, lignes ouvertes et notes en cours d\'écriture', zebra: 'Teinter une ligne sur deux', policy_keep_session: 'Les garder jusqu\'à la fermeture de TuringCheck', until_close: 'supprimés à la fermeture de TuringCheck',
  archive_expire: 'Supprimer les fichiers gardés après', archive_expire_d: '0 : jamais.', unit_hours: 'heures', unit_days: 'jours',
  help: 'Aide', welcome_which: 'Un seul projet : « Ouvrir un projet ». Un dossier qui contient plusieurs projets : « Ouvrir un environnement », ses projets sont alors listés à gauche.',
  instruction_gemini_md: 'Ajouter un renvoi dans GEMINI.md (Gemini CLI)', instruction_copilot: 'Ajouter un renvoi dans .github/copilot-instructions.md (GitHub Copilot)', instruction_cursor: 'Écrire la règle .cursor/rules/turingcheck.mdc (Cursor)',
  help_start: 'Premiers pas', help_keys: 'Clavier', help_rm: 'Retirer un outil de l\'assistant', help_rm_d: 'Pour enlever TuringCheck, ou un ancien outil encore affiché (par exemple « checkdeck », son ancien nom). Vos checklists ne sont pas touchées.', help_rm_1: '1. Voir les outils et leur nom', help_rm_2: '2. En retirer un : changez le nom si besoin', help_rm_3: '3. Fermez complètement l\'assistant (aussi son icône près de l\'horloge), puis rouvrez-le. Si la commande dit que l\'outil est dans une autre portée, mettez --scope local ou --scope project à la place de --scope user.', help_mcp: 'Outil pour les assistants IA (MCP)', help_data: 'Vos données',
  help_s1_t: 'Ouvrez un projet', help_s1_d: 'TuringCheck y crée un dossier « turingcheck » (« .turingcheck » si ce nom est déjà pris) et demande s\'il peut prévenir vos assistants IA (Claude Code, ChatGPT Codex, Gemini, Copilot, Cursor).',
  help_s2_t: 'Laissez l\'IA écrire les checklists', help_s2_d: 'Après une mise à jour, l\'assistant ajoute les vérifications que seul un humain peut faire. Vous pouvez aussi écrire des lignes.',
  help_s3_t: 'Testez', help_s3_d: 'Validez une ligne, ou signalez un problème avec une note, une capture (Ctrl+V), une citation ou un fichier. Le clic droit propose le reste.',
  help_s4_t: 'L\'IA lit et répond', help_s4_d: 'Elle lit AI_TODO.md, corrige, puis clôt la ligne : archivée, ou renvoyée chez vous pour un nouveau test (au choix dans les paramètres).',
  help_s5_t: 'Gardez l\'historique', help_s5_d: 'Les lignes closes vont dans l\'archive avec leurs notes. L\'onglet Archive exporte un rapport de recette.',
  hk_paste: 'Coller une capture ou un fichier dans la ligne ouverte', hk_send: 'Envoyer la note', hk_quick: 'Test rapide : valider, problème, passer, retour, ignorer, note, capture', hk_sev: 'Test rapide : gravité du problème', hk_global: 'Fenêtre épinglée : valider, problème, passer, ignorer, note',
  help_mcp_d: 'Facultatif. Lancez une fois la commande de votre assistant dans un terminal : il reçoit alors des commandes prêtes à l\'emploi au lieu de modifier les fichiers. C\'est un programme local : rien n\'est publié ni envoyé.', help_mcp_chatgpt: 'ChatGPT passe par Codex (terminal, extension d\'éditeur ou application de bureau), qui lit AGENTS.md. Pour la discussion ChatGPT sur le web, passez par le copier-coller : onglet « Instruction IA » d\'un projet.', help_mcp_none: 'turingcheck-mcp n\'est pas à côté du programme. Placez-le dans le même dossier pour l\'utiliser.',
  help_data_d: 'Les paramètres, les modèles et les fichiers embarqués sont gardés ici. Les checklists restent dans chaque projet.', help_private: 'TuringCheck fonctionne hors ligne : pas de compte, pas de télémétrie, rien n\'est envoyé.', help_license: 'Logiciel libre sous licence publique générale GNU (GPL), version 3 ou ultérieure. Sans garantie. Le fichier LICENSE accompagne le programme.',
  overlay_blur: 'Widget épinglé : flouter ce qui est derrière (effet verre)', widget_opacity: 'Widget épinglé : opacité quand vous travaillez ailleurs', overlay_hint: 'il devient opaque quand il a le clavier ; rouvrez-le pour appliquer', overlay_width: 'Widget épinglé : largeur en pixels (la hauteur suit le contenu)',
  chat_title: 'Assistant en discussion (ChatGPT dans le navigateur…)', chat_intro: 'Une discussion sur le web ne peut pas lire vos fichiers. Copiez la demande, collez-la dans la discussion, puis collez sa réponse ici : notes, lignes closes et nouvelles checklists sont appliquées.', chat_copy: 'Copier la demande pour la discussion', chat_paste: 'Coller la réponse de la discussion', chat_paste_d: 'Collez toute la réponse : TuringCheck ne lit que le bloc JSON à la fin.', chat_answer: 'Réponse de l\'assistant', chat_apply: 'Appliquer', chat_copied: 'Demande copiée : collez-la dans la discussion', chat_done: 'Appliqué : {closed} ligne(s) close(s), {notes} note(s), {lists} checklist(s), {lines} ligne(s) ajoutée(s)', chat_errors: 'Non appliqué :', chat_no_json: 'Aucun bloc TuringCheck trouvé dans ce texte. Demandez à l\'assistant de finir par le bloc JSON.',
  ws_offer_t: 'Ce dossier contient plusieurs projets', ws_offer_d: 'Il ressemble à un environnement, pas à un projet. En environnement, ses projets sont listés à gauche et TuringCheck ne crée ses fichiers que dans le projet que vous ouvrez.', ws_offer_only: 'Un de ses projets s\'appelle « turingcheck » : ce dossier ne peut être ouvert que comme environnement, ses projets sont listés à gauche.', ws_offer_no: 'Un seul projet', ws_offer_ws: 'Un environnement (conseillé)', ws_offer_as: 'Ouvrir ce dossier comme', open: 'Ouvrir', ws_added: 'Environnement ajouté : choisissez un projet à gauche',
  ptr_title: 'Prévenir les assistants IA de ce projet ?', ptr_yes: 'Ajouter les renvois', ptr_no: 'Pas dans ce projet',
  ptr_text: 'TuringCheck peut ajouter un court bloc dans les fichiers que lisent vos assistants (CLAUDE.md, AGENTS.md et ceux choisis dans les paramètres), qui renvoie vers son fichier d\'instruction. Sans lui, une IA ne sait pas qu\'elle doit préparer les checklists et lire vos notes. Rien d\'autre n\'est modifié dans ces fichiers.\n\nVous pourrez changer d\'avis dans l\'onglet « Instruction IA », ou choisir « toujours » dans les paramètres.',
  ptr_add: 'Ajouter les renvois', ptr_remove: 'Retirer les renvois', pointer_mode: 'Renvois dans les fichiers des assistants', pm_ask: 'Demander à la première ouverture d\'un projet', pm_auto: 'Toujours les ajouter', pm_never: 'Jamais',
  files_location: 'Emplacement des fichiers embarqués', fl_app: 'Avec les données de TuringCheck', fl_appdata: 'Dans AppData', fl_appdata_unix: 'Dans mon compte utilisateur', fl_temp: 'Dans le dossier temporaire', fl_project: 'Dans le projet (dossier turingcheck)', files_now: 'Actuellement :',
  resolved_action: 'Quand l\'IA clôt une ligne', ra_archive: 'L\'archiver directement', ra_retest: 'Me la renvoyer à retester', group_by: 'Séparateurs entre les checklists', gb_none: 'Aucun', gb_version: 'Par version', gb_branch: 'Par branche', gb_version_branch: 'Par version et branche',
  retest: 'À retester', severity: 'Gravité', sev_blocking: 'Bloquant', sev_annoying: 'Gênant', sev_cosmetic: 'Cosmétique', tags: 'Étiquettes', tags_edit: 'Étiquettes', tags_hint: 'Séparées par des virgules',
  no_origin: 'Origine inconnue', version: 'Version', branch: 'Branche', ignore: 'Ignorer (non applicable)', ignored_toast: 'Ligne ignorée et archivée', reason_ignored: 'Ignoré',
  template: 'Modèle', tpl_none: 'Aucun — checklist vide', save_template: 'Enregistrer comme modèle', tpl_saved: 'Modèle enregistré', tpl_name: 'Nom du modèle', s_templates: 'Modèles de checklist', tpl_empty: 'Aucun modèle. Enregistrez une checklist comme modèle depuis son menu.', tpl_lines: '{n} lignes',
  export_report: 'Exporter le rapport', report_done: 'Rapport écrit : {file}', open_folder: 'Ouvrir',
  s_notify: 'Notifications', notify_enabled: 'Prévenir quand l\'IA ajoute une checklist ou répond à une ligne', notify_sound: 'Jouer un son', notify_volume: 'Volume du son', taskbar_badge: 'Afficher le nombre de lignes à tester sur l\'icône de la barre des tâches', notify_test: 'Essayer',
  n_title: 'TuringCheck — {name}', n_new: 'Nouvelle checklist : {t}', n_review: 'À confirmer : {t}', n_retest: 'À retester : {t}', n_closed: 'Clos par l\'IA : {t}', n_answer: 'L\'IA a répondu : {t}', n_test: 'Voici à quoi ressemble une notification.',
  s_shortcuts: 'Test rapide et raccourcis', global_shortcuts: 'Raccourcis actifs même quand un autre programme est devant', sc_hint: 'Format : Ctrl+Alt+V (Ctrl, Alt, Shift, Super + une touche). Vide : désactivé. Valider, problème, passer, ignorer et note ne fonctionnent que si la fenêtre épinglée est ouverte.',
  shortcut_validate: 'Valider la ligne', shortcut_fail: 'Signaler un problème', shortcut_skip: 'Passer à la ligne suivante', shortcut_ignore: 'Ignorer la ligne', shortcut_note: 'Écrire une note (puis retour à votre programme)', shortcut_capture: 'Capturer l\'écran', shortcut_overlay: 'Afficher ou masquer la fenêtre épinglée', shortcut_invalid: 'Raccourci inconnu : l\'ancienne valeur est gardée',
  quick: 'Test rapide', pin: 'Épingler au premier plan', quick_exit: 'Quitter', quick_done_t: 'Tout est testé', quick_done_d: 'Aucune ligne ne vous attend dans ce projet.', k_validate: 'Valider', k_fail: 'Problème', k_skip: 'Passer', k_back: 'Précédent', k_ignore: 'Ignorer', k_note: 'Note', k_capture: 'Capture', quick_of: '{i} sur {n}', last_ai: 'Réponse de l\'IA',
  capture: 'Capturer l\'écran', annotate: 'Annoter', annotate_text: 'Pointer des lignes', ed_crop: 'Recadrer', ed_arrow: 'Flèche', ed_circle: 'Entourer', ed_rect: 'Cadre', ed_pen: 'Dessiner', ed_text: 'Texte', ed_undo: 'Défaire', ed_save: 'Embarquer', ed_hint: 'Glissez sur l\'image. Entrée : embarquer · Échap : annuler · Ctrl+Z : défaire', ed_hint_crop: 'Glissez pour choisir la zone à garder, ou passez directement aux outils de dessin.',
  mk_title: 'Pointer les lignes importantes de {name}', mk_hint: 'Cliquez une ligne pour la marquer ; Maj+clic marque une plage.', mk_comment: 'Commentaire (facultatif)', mk_none: 'Marquez au moins une ligne', mk_head: 'Extrait annoté de {name} — les lignes marquées >> sont celles à regarder', no_annot: 'Ce type de fichier ne peut pas être annoté',
});

/* ---------- Pointers, origin, severity, labels ---------- */

/** Asks, once per project, whether the pointers may be added to CLAUDE.md and AGENTS.md. */
async function askPointers() {
  const out = await modal({ title: t('ptr_title'), text: t('ptr_text'), ok: t('ptr_yes'), cancel: t('ptr_no') });
  await act('set_pointer_choice', { allow: !!out });
  S.ai = null;
}

/** A folder full of projects was opened as a project: offers to add it as a workspace instead. */
async function offerWorkspace(path) {
  const out = await modal({ title: t('ws_offer_t'), text: t('ws_offer_d'), ok: t('open'), fields: [{ key: 'as', label: t('ws_offer_as'), value: 'workspace', options: [['workspace', t('ws_offer_ws')], ['project', t('ws_offer_no')]] }] });
  if (!out) return;
  if (out.as === 'project') return openProject(path, true);
  try { S.config = await api('add_workspace', { path }); render(); refreshBadges(); toast(t('ws_added'), { type: 'info' }); } catch (e) { toast(errText(e), { type: 'bad' }); }
}

/** Returns the label of the group a checklist belongs to, following the "separators" setting. */
function originKey(c) {
  const g = S.config.settings.group_by;
  const parts = [];
  if (g.includes('version') && c.version) parts.push(`v${c.version}`);
  if (g.includes('branch') && c.branch) parts.push(c.branch);
  return g === 'none' ? '' : (parts.join(' · ') || t('no_origin'));
}

/** Returns the checklists in display order, each with the separator to draw before it (or an empty text). */
function groupedLists(lists) {
  if (S.config.settings.group_by === 'none') return lists.map((c) => ({ c, sep: '' }));
  const keys = [...new Set(lists.map(originKey))];
  const out = [];
  for (const key of keys) lists.filter((c) => originKey(c) === key).forEach((c, i) => out.push({ c, sep: i === 0 ? key : '' }));
  return out;
}

/** Returns the small origin marks of a checklist: version, branch and commit. */
function originHtml(c) {
  return `${c.version ? `<span class="chip origin" title="${esc(t('version'))}">v${esc(c.version)}</span>` : ''}${c.branch ? `<span class="chip origin" title="${esc(t('branch'))}${c.commit ? ` @ ${esc(c.commit)}` : ''}">${ICON.branch}${esc(c.branch)}${c.commit ? `<small>@${esc(c.commit)}</small>` : ''}</span>` : ''}`;
}

/** Git module: returns the commit a verdict was given on, and a warning when the project has moved to another commit since. */
function gitHtml(item) {
  const s = S.config.settings;
  if (!s.module_git || !item.tested_commit) return '';
  const now = S.project && S.project.git ? S.project.git.commit : '';
  const stale = s.git_stale && now && now !== item.tested_commit && item.status !== 'failed' && item.status !== 'todo';
  return `<span class="chip origin" title="${esc(t('git_tested', { c: item.tested_commit, b: item.tested_branch || '—' }))}">${ICON.branch}${esc(item.tested_commit)}</span>${stale ? `<span class="badge warn" title="${esc(t('git_stale_hint', { c: now }))}">${esc(t('git_stale_badge'))}</span>` : ''}`;
}

/** Returns the choices of the origin filter: every branch and version found in the checklists and the archive of the project. */
function originChoices() {
  const branches = new Set(), versions = new Set();
  const add = (x) => { if (x.branch) branches.add(x.branch); if (x.version) versions.add(x.version); };
  S.project.checklists.forEach(add);
  (S.archive || []).forEach(add);
  const cur = S.config.settings.module_git && S.project.git ? S.project.git.branch : '';
  return [...(cur ? [[`b:${cur}`, t('origin_current', { b: cur })]] : []), ...[...branches].filter((b) => b !== cur).sort().map((b) => [`b:${b}`, b]), ...[...versions].sort().reverse().map((v) => [`v:${v}`, `v${v}`])];
}

/** Returns true when a checklist or an archived line belongs to the branch or version chosen in the origin filter. */
function originMatch(x) {
  const o = S.origin || '';
  if (!o) return true;
  return o.startsWith('b:') ? x.branch === o.slice(2) : x.version === o.slice(2);
}

/** Returns the marks shown under the text of a line: to test again, severity and labels. */
function metaHtml(item) {
  return `${gitHtml(item)}${item.retest && item.status === 'todo' ? `<span class="badge warn">${esc(t('retest'))}</span>` : ''}${item.severity ? `<span class="badge sevb ${item.severity}">${esc(t(`sev_${item.severity}`))}</span>` : ''}${(item.tags || []).map((x) => `<span class="tag">#${esc(x)}</span>`).join('')}`;
}

/** Returns the row that sets the severity and the labels of a line. */
function severityHtml(item) {
  return `<div class="sev-row"><span class="label">${esc(t('severity'))}</span>${['blocking', 'annoying', 'cosmetic'].map((s) => `<button class="sev ${s} ${item.severity === s ? 'on' : ''}" data-act="sev" data-sev="${s}">${esc(t(`sev_${s}`))}</button>`).join('')}
    <button class="tag add" data-act="tags">${ICON.tag}${esc(t('tags_edit'))}</button></div>`;
}

/** Opens the dialog that edits the labels of a line. */
async function editTags(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  if (!item) return;
  const out = await modal({ title: t('tags'), fields: [{ key: 'tags', label: t('tags_hint'), value: (item.tags || []).join(', ') }] });
  if (out && (await act('set_tags', { checklist: ctx.checklist, item: ctx.item, tags: out.tags.split(',') }))) render();
}

/** Archives a line as "not applicable", with a way back. */
async function ignoreItem(ctx) {
  await flushNote(ctx);
  const out = await act('ignore_item', { checklist: ctx.checklist, item: ctx.item });
  if (!out) return;
  S.open.delete(ctx.item);
  render();
  const entry = out.result.archived;
  toast(t('ignored_toast'), { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { S.seen.delete(ctx.item); render(); } } } });
}

/* ---------- Sections, mentions, archived lines in the list, keys on the hovered line, session ---------- */

/** Returns true when the Tests screen also lists archived lines (filters "validated" and "ignored"). */
function archFilter() {
  return S.view === 'tests' && ['all', 'done', 'ignored', 'abandoned'].some(hasFilter);
}

/** Names of the filters of the Tests screen. */
const FILTERS = ['all', 'todo', 'review', 'failed', 'done', 'ignored', 'abandoned'];

/** Returns true when a filter of the Tests screen is chosen (several can be chosen at once). */
function hasFilter(name) {
  return S.filter.split(',').includes(name);
}

/** Returns a saved choice of filters when it is valid, "all" otherwise. */
function validFilter(value) {
  return typeof value === 'string' && value.split(',').every((f) => FILTERS.includes(f)) ? value : 'all';
}

document.addEventListener('change', (e) => {
  // Origin filter of the Tests screen: one branch or one version.
  if (!e.target.matches || !e.target.matches('[data-origin]')) return;
  S.origin = e.target.value;
  sessionSoon();
  render();
});

/** Returns the menu that moves a line: one entry per other checklist, and one that makes a new checklist for it. */
function moveMenu(ctx) {
  const go = async (args) => { await flushNote(ctx); if (await act('move_item', { checklist: ctx.checklist, item: ctx.item, ...args })) { toast(t('moved')); render(); } };
  const others = S.project.checklists.filter((c) => c.id !== ctx.checklist).map((c) => ({ label: c.title, icon: 'list', fn: () => go({ to: c.id }) }));
  return [...others, ...(others.length ? ['-'] : []), { label: t('move_new'), icon: 'plus', fn: async () => {
    const out = await modal({ title: t('move_new'), fields: [{ key: 'title', label: t('title'), value: '' }] });
    if (out && out.title.trim()) go({ new_title: out.title });
  } }];
}

/** Adds or removes one filter; "all" replaces the others, and no choice at all means "all". */
function toggleFilter(name) {
  let chosen = S.filter.split(',').filter((f) => FILTERS.includes(f) && f !== 'all');
  if (name === 'all') chosen = [];
  else if (chosen.includes(name)) chosen = chosen.filter((f) => f !== name);
  else chosen.push(name);
  S.filter = chosen.length ? FILTERS.filter((f) => chosen.includes(f)).join(',') : 'all';
}

/** Returns the message the AI highlighted on a line, with the button that shows and changes its "read" state (no button in the archive). */
function hlBarHtml(item, live) {
  if (!item.highlight) return '';
  const read = !!item.highlight_read;
  const imp = !!item.highlight_important;
  const state = live ? `<button class="btn small hl-btn ${read ? 'on' : imp ? 'danger solid' : 'primary'}" data-act="ack-hl" title="${esc(t(read ? 'hl_undo' : 'hl_ack'))}">${ICON.check}${esc(t(read ? 'hl_read' : 'hl_ack'))}</button>`
    : `<span class="badge ${read ? 'ok' : imp ? 'bad' : 'ai'}">${read ? ICON.check : ''}${esc(t(read ? 'hl_read' : 'hl_unread'))}</span>`;
  return `<div class="hl-bar ${read ? 'read' : ''} ${imp ? 'imp' : ''}"><span class="hl-ic">${ICON.bot}</span><div class="hl-txt"><b>${esc(t(imp ? 'hl_important' : 'hl_title'))}</b><span>${rich(item.highlight)}</span></div>${state}</div>`;
}

/** Returns the kind of an archived line: `ign`, `abn`, `ai` or `ok`. */
function archKind(e) {
  return e.reason === 'ignored' ? 'ign' : e.reason === 'abandoned' ? 'abn' : e.reason === 'ai_resolved' ? 'ai' : 'ok';
}

/** Archives a line as "abandoned" (it will not be done), with a way back. */
async function abandonItem(ctx) {
  await flushNote(ctx);
  const out = await act('abandon_item', { checklist: ctx.checklist, item: ctx.item });
  if (!out) return;
  S.open.delete(ctx.item);
  if (archFilter()) await loadArchive();
  render();
  const entry = out.result.archived;
  toast(t('abandoned_toast'), { action: { label: t('undo'), fn: async () => { if (await act('restore_entry', { entry: entry.id })) { S.seen.delete(ctx.item); if (archFilter()) await loadArchive(); render(); } } } });
}

/** Reloads the archive and redraws the screen that shows it. */
async function reloadArchive() {
  await loadArchive();
  render();
}

/** Returns true when a checklist asks for a double validation. */
function isDouble(id) {
  const c = S.project.checklists.find((x) => x.id === id);
  return !!c && c.mode === 'double';
}

/** Saves the note being written on a line before an action moves that line, so the text is never lost. */
async function flushNote(ctx) {
  const key = `note:${ctx.item}`;
  const text = (S.drafts[key] || '').trim();
  if (!text) return;
  const pend = pendingNote(ctx.checklist, ctx.item);
  const args = { checklist: ctx.checklist, item: ctx.item, text };
  if (!(pend ? await act('update_note', { ...args, note: pend.id }) : await act('add_note', args))) return;
  S.drafts[key] = '';
  delete S.pending[ctx.item];
}

/** Returns the archived lines the Tests screen must show for the filters "validated" and "ignored". */
function archEntries() {
  if (!archFilter()) return [];
  const q = S.search.trim().toLowerCase();
  const want = hasFilter('all') ? null : [...(hasFilter('done') ? ['ok', 'ai'] : []), ...(hasFilter('ignored') ? ['ign'] : []), ...(hasFilter('abandoned') ? ['abn'] : [])];
  return S.archive.filter((e) => !want || want.includes(archKind(e))).filter(originMatch).filter((e) => !q || [e.item.text, e.checklist_title, ...e.item.notes.map((n) => n.text)].join('\n').toLowerCase().includes(q));
}

/** Returns true when an archived line matches the filter and the search of the Archive screen. */
function archTabMatch(e) {
  const kind = { ign: 'ignored', abn: 'abandoned', ai: 'ai', ok: 'ok' }[archKind(e)];
  if (X.archTab !== 'all' && X.archTab !== kind) return false;
  const q = S.search.trim().toLowerCase();
  return !q || [e.item.text, e.checklist_title, ...e.item.notes.map((n) => n.text)].join('\n').toLowerCase().includes(q);
}

/** Returns an archived line drawn like a line of a checklist: green when validated, accent colour when closed by the AI, grey when ignored. */
function archRowHtml(e) {
  const kind = archKind(e);
  const it = e.item;
  return `<div class="item arch a-${kind} ${S.openEntries.has(e.id) ? 'open' : ''}" data-entry="${esc(e.id)}">
    <div class="item-row" data-act="entry-toggle"><span class="check">${kind === 'ign' ? ICON.skip : kind === 'abn' ? ICON.x : ICON.check}</span>
      <div class="item-main"><div class="item-text">${esc(it.text)}</div>
        <div class="item-sub"><span class="badge ${kind === 'ai' ? 'ai' : kind === 'ok' ? 'ok' : ''}">${esc(t(`reason_${e.reason}`))}</span>${metaHtml({ ...it, retest: 0 })}${it.notes.length ? `<span class="chip">${ICON.note}${it.notes.length}</span>` : ''}<span class="chip">${ICON.archive}${esc(when(e.archived_at))}</span></div></div>
      <div class="item-tools"><button class="icon-btn" data-act="restore" title="${esc(t('restore'))}">${ICON.undo}</button><button class="icon-btn" data-act="delete-entry" title="${esc(t('delete'))}">${ICON.trash}</button></div></div>
    ${hlBarHtml(it, false)}
    <div class="fold"><div><div class="item-body">
      ${it.steps || it.expected ? `<div class="kv">${it.steps ? `<div><div class="label">${esc(t('steps'))}</div><div class="pre">${esc(it.steps)}</div></div>` : ''}${it.expected ? `<div><div class="label">${esc(t('expected'))}</div><div class="pre">${esc(it.expected)}</div></div>` : ''}</div>` : ''}
      <div class="notes">${it.notes.map((n) => noteHtml(n, true)).join('') || `<span class="hint">${esc(t('no_notes'))}</span>`}</div>
    </div></div></div></div>`;
}

/** Returns the archived lines of one checklist, to draw inside its card. */
function archRowsFor(id) {
  const rows = archEntries().filter((e) => e.checklist_id === id);
  rows.forEach((e) => X.archUsed.add(e.id));
  return rows.map(archRowHtml).join('');
}

/** Returns one card per checklist that no longer exists, holding its archived lines. */
function archRestCards() {
  const rest = archEntries().filter((e) => !X.archUsed.has(e.id)).slice(0, 400);
  const ids = [...new Set(rest.map((e) => e.checklist_id))];
  return ids.map((id) => {
    const rows = rest.filter((e) => e.checklist_id === id);
    return `<section class="card cl"><header class="cl-head" style="cursor:default"><div class="grow"><h3>${esc(rows[0].checklist_title || id)}</h3></div>
      ${rows[0].version ? `<span class="chip origin">v${esc(rows[0].version)}</span>` : ''}<span class="chip">${ICON.archive}${rows.length} ${esc(t('archived_tag'))}</span></header>
      <div class="fold"><div>${rows.map(archRowHtml).join('')}</div></div></section>`;
  }).join('');
}

/** Returns the lines of a checklist, grouped under the title of their section when they have one. */
function sectionsHtml(c, items, draw) {
  // Lines without a section come first, so they never look like the end of the section above them.
  // An empty section is only drawn when it is pinned, whatever the filter; a search only shows what it finds.
  const names = ['', ...sectionNames(c).filter((n) => items.some((i) => i.section === n) || (sectionPinned(c, n) && (!S.search.trim() || isNewSection(c, n))))];
  return names.map((name) => {
    const rows = items.filter((i) => (i.section || '') === name);
    if (!name) return rows.map(draw).join('');
    const closed = S.closedSecs.has(`${c.id}|${name}`);
    const left = rows.filter((i) => i.status === 'todo' || i.status === 'review').length;
    return `<div class="sec ${closed ? 'closed' : ''}" data-sec="${esc(name)}"><div class="sec-head" data-act="toggle-sec"><span class="chev">${ICON.chev}</span><b>${esc(name)}</b>${sectionPinned(c, name) ? `<span class="chip pinned" title="${esc(t('sec_pinned'))}">${ICON.pin}</span>` : ''}<span class="chip">${left} / ${rows.length}</span>
      <span class="spacer"></span><button class="icon-btn" data-act="sec-menu" title="${esc(t('sec_menu'))}">${ICON.dots}</button><button class="icon-btn" data-act="sec-add" title="${esc(t('add_line'))}">${ICON.plus}</button></div>${closed ? '' : rows.map(draw).join('')}</div>`;
  }).join('');
}

/** Opens the dialog that puts a line in a section. */
async function editSection(ctx) {
  const item = findItem(ctx.checklist, ctx.item);
  const c = S.project.checklists.find((x) => x.id === ctx.checklist);
  if (!item || !c) return;
  const known = sectionNames(c);
  const out = await modal({ title: t('section'), text: `${t('section_hint')}${known.length ? `\n${t('section_known', { list: known.join(', ') })}` : ''}`, fields: [{ key: 'section', label: t('section'), value: item.section || known[known.length - 1] || '' }] });
  if (out && (await act('set_section', { checklist: ctx.checklist, item: ctx.item, section: out.section }))) render();
}

/** Copies a text to the clipboard and says so. */
async function copyText(text) {
  try { await navigator.clipboard.writeText(text); toast(t('copied')); } catch { toast('Clipboard unavailable', { type: 'bad' }); }
}

/** Finds a line of the open project by its identifier alone. */
function lineById(id) {
  if (!S.project) return null;
  for (const c of S.project.checklists) {
    const item = c.items.find((i) => i.id === id);
    if (item) return { c, item };
  }
  return null;
}

/** Makes a note safe for HTML and turns `#line` and `#line.note` into links to that line or note. */
function rich(text) {
  return esc(text).replace(/(^|[\s(])#([a-z0-9]{6,24})(?:\.([a-z0-9]{6,24}))?/g, (all, pre, id, nid) => {
    const hit = lineById(id);
    if (!hit) return all;
    const label = hit.item.text.length > 48 ? `${hit.item.text.slice(0, 48)}…` : hit.item.text;
    return `${pre}<a class="mention" data-act="goto" data-goto="${id}" data-gnote="${nid || ''}" title="#${id}${nid ? `.${nid}` : ''}">${nid ? ICON.note : ''}#${esc(label)}</a>`;
  });
}

/** Shows a mentioned line (and the mentioned note), unfolding what hides it. */
function gotoLine(id, nid) {
  const hit = lineById(id);
  if (!hit || X.overlay) return;
  S.view = 'tests'; S.filter = 'all'; S.search = '';
  S.closed.delete(hit.c.id);
  S.closedSecs.delete(`${hit.c.id}|${hit.item.section}`);
  S.open.add(id);
  S.active = { checklist: hit.c.id, item: id };
  render();
  const line = $$('[data-item]').find((x) => x.dataset.item === id);
  const target = (nid && line && $$('[data-note]', line).find((x) => x.dataset.note === nid)) || line;
  if (!target) return;
  target.scrollIntoView({ block: 'center', behavior: S.config.settings.animations ? 'smooth' : 'auto' });
  target.classList.add('flash');
  setTimeout(() => target.classList.remove('flash'), 1600);
}

/** After each keystroke in a note: a `#` or `@` just typed starts the choice of a line with the mouse. */
function pickWatch(el) {
  const key = el.dataset.draft || '';
  const at = el.selectionStart - 1;
  const ch = el.value[at], before = at > 0 ? el.value[at - 1] : ' ';
  if (!key.startsWith('note:') || el.selectionStart !== el.selectionEnd || (ch !== '#' && ch !== '@') || !/\s/.test(before)) return endPick();
  X.pick = { key, at };
  document.body.classList.add('picking');
  toast(t('pick_hint'), { type: 'info', id: 'pick' });
}

/** Leaves the choice of a line to mention. */
function endPick() {
  X.pick = null;
  document.body.classList.remove('picking');
}

/** While a mention is being chosen, a click on a line or a note writes its identifier in the note; returns true when the click was used. */
function pickClick(e) {
  if (!X.pick || e.target.closest('textarea, input, .composer, .veil')) return false;
  const ctx = contextOf(e.target);
  const { key, at } = X.pick;
  endPick();
  if (!ctx || !ctx.item) return false;
  const token = `#${ctx.item}${ctx.note ? `.${ctx.note}` : ''} `;
  const text = S.drafts[key] || '';
  S.drafts[key] = text.slice(0, at) + token + text.slice(at + 1);
  render();
  const field = $$('[data-draft]').find((x) => x.dataset.draft === key);
  if (field) { field.focus(); field.setSelectionRange(at + token.length, at + token.length); }
  sessionSoon();
  return true;
}

/** Runs V, P, I or N on the line under the mouse, when the setting allows it; returns true when the key was used. */
function hoverKey(e) {
  const mode = S.config.settings.hover_keys;
  const want = { plain: [false, false, false], shift: [true, false, false], alt: [false, true, false], ctrl: [false, false, true] }[mode];
  if (!want || S.view !== 'tests' || $('.veil') || !$('#menu').hidden || (e.target.closest && e.target.closest('input, textarea, select'))) return false;
  if (e.shiftKey !== want[0] || e.altKey !== want[1] || (e.ctrlKey || e.metaKey) !== want[2]) return false;
  const name = { KeyV: 'pass', KeyP: 'fail', KeyI: 'ignore', KeyN: 'note' }[e.code];
  const el = name && X.hover ? $$('.item[data-item]').find((x) => x.dataset.item === X.hover) : null;
  if (!el) return false;
  e.preventDefault();
  const ctx = contextOf(el);
  S.active = { checklist: ctx.checklist, item: ctx.item };
  if (name === 'pass') passItem(ctx); else if (name === 'fail') failItem(ctx); else if (name === 'ignore') ignoreItem(ctx); else openItem(ctx);
  return true;
}

/** Returns what must be found again at the next launch: screen, filters, open lines, scroll and the notes being written. */
function sessionData() {
  const view = $('.view'), field = document.activeElement;
  const key = field && field.dataset ? field.dataset.draft || '' : '';
  return {
    path: S.project ? S.project.path : '', view: S.view, filter: S.filter, search: S.search, origin: S.origin || '', projView: X.projView, open: [...S.open], closed: [...S.closed], closedSecs: [...S.closedSecs], openEntries: [...S.openEntries],
    drafts: S.drafts, pending: S.pending, active: S.active, scroll: view ? view.scrollTop : 0, focus: key, caret: key ? [field.selectionStart, field.selectionEnd] : null,
    quick: { id: X.quick.id, note: X.quick.note, pin: X.quick.pin },
  };
}

/** Writes the session now. */
async function saveSession() {
  clearTimeout(X.sessTimer);
  if (X.overlay || !X.sessionReady || !S.config.settings.restore_session) return;
  try { await api('set_session', { session: sessionData() }); } catch { /* tried again at the next change */ }
}

/** Writes the session shortly after a change, so a sudden stop loses nothing. */
function sessionSoon() {
  if (X.overlay || !X.sessionReady) return;
  clearTimeout(X.sessTimer);
  X.sessTimer = setTimeout(saveSession, 300);
}

/** Puts the window back where it was when it closed; every value read is checked. */
async function restoreSession() {
  const ready = () => { X.sessionReady = true; };
  if (X.overlay || !S.project || !S.config.settings.restore_session) return ready();
  let s = null;
  try { s = await api('get_session'); } catch { /* no session */ }
  if (!s || typeof s.path !== 'string' || s.path.toLowerCase() !== S.project.path.toLowerCase()) return ready();
  const list = (v) => new Set(Array.isArray(v) ? v.filter((x) => typeof x === 'string') : []);
  const texts = (v) => Object.fromEntries(Object.entries(v && typeof v === 'object' ? v : {}).filter(([, x]) => typeof x === 'string'));
  S.filter = validFilter(s.filter);
  if (s.projView && typeof s.projView === 'object') Object.entries(s.projView).slice(0, 200).forEach(([path, v]) => { if (v && typeof v === 'object') X.projView[path] = { filter: validFilter(v.filter), search: typeof v.search === 'string' ? v.search.slice(0, 200) : '', origin: typeof v.origin === 'string' ? v.origin.slice(0, 200) : '', closed: [...list(v.closed)], closedSecs: [...list(v.closedSecs)], lines: texts(v.lines) }; });
  S.origin = typeof s.origin === 'string' ? s.origin.slice(0, 200) : '';
  S.search = typeof s.search === 'string' ? s.search : '';
  S.open = list(s.open); S.closed = list(s.closed); S.closedSecs = list(s.closedSecs); S.openEntries = list(s.openEntries);
  S.drafts = texts(s.drafts); S.pending = texts(s.pending);
  if (s.active && typeof s.active.item === 'string' && typeof s.active.checklist === 'string') S.active = { checklist: s.active.checklist, item: s.active.item };
  if (s.quick && typeof s.quick.id === 'string') X.quick = { ...X.quick, id: s.quick.id, note: !!s.quick.note, pin: typeof s.quick.pin === 'string' ? s.quick.pin : '' };
  S.view = ['tests', 'archive', 'ai', 'journal', 'settings', 'help', 'quick'].includes(s.view) ? s.view : 'tests';
  if (archFilter()) await loadArchive();
  await showView(S.view);
  const view = $('.view');
  if (view && Number.isFinite(s.scroll)) view.scrollTop = s.scroll;
  const field = typeof s.focus === 'string' && s.focus ? $$('[data-draft]').find((x) => x.dataset.draft === s.focus) : null;
  if (field) { field.focus(); try { field.setSelectionRange(s.caret[0], s.caret[1]); } catch { /* no caret saved */ } }
  ready();
}

/* ---------- Models and report ---------- */

/** Opens the "new checklist" dialog, with the choice of a model. */
async function newChecklist() {
  const models = S.config.templates || [];
  const fields = [{ key: 'title', label: t('title') }, { key: 'context', label: t('context'), area: true, rows: 2 }, modeField('simple')];
  if (models.length) fields.push({ key: 'template', label: t('template'), value: '', options: [['', t('tpl_none')], ...models.map((m) => [m.id, `${m.title} — ${t('tpl_lines', { n: m.lines })}`])] });
  const out = await modal({ title: t('new_checklist'), ok: t('create'), fields });
  if (!out) return;
  const done = out.template ? await act('create_from_template', { template: out.template, title: out.title }) : await act('create_checklist', out);
  if (!done) return;
  // The filters stay as they are: the new checklist is shown on top, whatever they hide, until it is used.
  if (typeof done.result === 'string') markFresh(done.result);
  render();
  const first = $$('[data-draft]').find((x) => x.dataset.draft === `line:${done.result}`);
  if (first) { $('#main .view').scrollTop = 0; first.focus(); }
}

/** Saves a checklist as a reusable model; saving under the same name updates the model. */
async function saveTemplate(c) {
  const out = await modal({ title: t('save_template'), fields: [{ key: 'title', label: t('tpl_name'), value: c.title }] });
  if (!out) return;
  const done = await act('save_template', { checklist: c.id, title: out.title });
  if (done) { S.config.templates = done.result.templates; toast(t('tpl_saved')); }
}

/** Writes the Markdown test report of the project and says where it is. */
async function exportReport() {
  const out = await act('export_report', { version: '', lang: S.lang });
  if (!out) return;
  toast(t('report_done', { file: out.result.file }), T ? { action: { label: t('open_folder'), fn: () => T.core.invoke('reveal_path', { file: out.result.file }) } } : {});
}

/* ---------- Badges and notifications ---------- */

/** Returns the counter shown next to a project in the left column. */
function badgeHtml(path) {
  const b = X.badges.projects[path] || X.badges.projects[Object.keys(X.badges.projects).find((k) => k.toLowerCase() === path.toLowerCase())];
  if (!b || (!b.waiting && !b.failed)) return '';
  return `<span class="pb">${b.waiting ? `<b title="${esc(t('stat_todo'))}">${b.waiting}</b>` : ''}${b.failed ? `<b class="f" title="${esc(t('stat_failed'))}">${b.failed}</b>` : ''}</span>`;
}

/** Counts the lines to test in every project, then updates the left column, the title and the taskbar icon. */
async function refreshBadges() {
  try { X.badges = await api('get_counts'); } catch { return; }
  if (X.overlay) return;
  renderSidebar();
  // The number counts the open project only, unless the settings ask for every project.
  let total = X.badges.total;
  if (S.config.settings.badge_scope !== 'all') {
    const path = S.project ? S.project.path : '';
    const b = X.badges.projects[path] || X.badges.projects[Object.keys(X.badges.projects).find((k) => k.toLowerCase() === path.toLowerCase())];
    total = b ? (b.waiting || 0) + (b.failed || 0) : 0;
  }
  document.title = total ? `(${total}) TuringCheck` : 'TuringCheck';
  if (T) T.core.invoke('set_badge', { count: S.config.settings.taskbar_badge ? total : 0 }).catch(() => {});
}

/** Plays a short two-note sound at the chosen volume. */
function beep() {
  try {
    const ac = new (window.AudioContext || window.webkitAudioContext)();
    const gain = ac.createGain();
    gain.gain.value = Math.max(0, Math.min(1, S.config.settings.notify_volume)) * 0.25;
    gain.connect(ac.destination);
    [[660, 0], [880, 0.13]].forEach(([freq, at]) => {
      const osc = ac.createOscillator();
      osc.type = 'sine';
      osc.frequency.value = freq;
      osc.connect(gain);
      osc.start(ac.currentTime + at);
      osc.stop(ac.currentTime + at + 0.12);
    });
    setTimeout(() => ac.close(), 600);
  } catch { /* no sound device */ }
}

/** Shows a system notification (and plays the sound) when the settings allow it. */
function notify(title, body) {
  const s = S.config.settings;
  if (!s.notify_enabled || X.overlay) return;
  toast(body.split('\n')[0], { type: 'info', id: 'notif' });
  if (T) T.core.invoke('notify', { title, body }).catch(() => {});
  else if (window.Notification && Notification.permission === 'granted') new Notification(title, { body });
  if (s.notify_sound) beep();
}

/** Returns the messages about what the AI did in one project since the previous look. */
function aiChanges(prev, next) {
  const msgs = [];
  const before = new Map();
  (prev ? prev.checklists : []).forEach((c) => c.items.forEach((i) => before.set(i.id, i)));
  const lists = new Set((prev ? prev.checklists : []).map((c) => c.id));
  for (const c of next.checklists) {
    if (!lists.has(c.id)) {
      // A project seen for the first time only announces the checklists made after the window opened.
      if (c.source === 'ai' && (prev || Date.parse(c.created) >= X.watch.since)) msgs.push(t('n_new', { t: `${c.title} (${c.items.length})` }));
      continue;
    }
    for (const i of c.items) {
      const old = before.get(i.id);
      if (!old) continue;
      const ai = (x) => x.notes.filter((n) => n.author === 'ai').length;
      if (i.status === 'resolved' && old.status !== 'resolved') msgs.push(t('n_closed', { t: i.text }));
      else if (i.status === 'review' && old.status !== 'review') msgs.push(t('n_review', { t: i.text }));
      else if (i.retest > (old.retest || 0)) msgs.push(t('n_retest', { t: i.text }));
      else if (ai(i) > ai(old)) msgs.push(t('n_answer', { t: i.text }));
    }
  }
  if (prev) {
    const known = new Set(prev.closed.map((x) => x.id));
    next.closed.forEach((x) => {
      const old = before.get(x.id);
      if (!known.has(x.id) && !(old && old.status === 'resolved')) msgs.push(t('n_closed', { t: x.text }));
    });
  }
  return msgs;
}

/** Looks at every known project, even with the window minimized, and announces what the AI did. */
async function watchProjects() {
  const w = X.watch;
  if (w.busy || Date.now() - w.last < S.config.settings.refresh_seconds * 1000 - 500) return;
  w.busy = true;
  w.last = Date.now();
  try {
    const { projects } = await api('watch');
    const next = new Map();
    for (const p of projects) {
      next.set(p.path, p);
      if (!w.seen) continue;
      // What the user just did in this window is not news.
      if (Date.now() - (X.userAct.get(p.path) || 0) < S.config.settings.refresh_seconds * 2000 + 1500) continue;
      const msgs = aiChanges(w.seen.get(p.path), p);
      if (msgs.length) notify(t('n_title', { name: p.name }), msgs.slice(0, 4).join('\n'));
    }
    // A folder that is unavailable for a moment keeps its previous picture.
    if (w.seen) w.seen.forEach((p, path) => { if (!next.has(path)) next.set(path, p); });
    w.seen = next;
  } catch { /* tried again at the next tick */ }
  w.busy = false;
}

/* ---------- Quick test mode (also the content of the pinned window) ---------- */

/** Returns the lines waiting for the user, in display order; the line being annotated stays in the list. */
function quickQueue() {
  const out = [];
  for (const { c } of groupedLists(S.project.checklists)) {
    for (const item of c.items) {
      const waits = (item.status === 'todo' && c.mode !== 'double') || (item.status === 'review' && !item.human_ok);
      if (waits || item.id === X.quick.pin) out.push({ c, item });
    }
  }
  return out;
}

/** Returns the line shown in quick mode, keeping the same line when the list changes around it. */
function quickCurrent() {
  const queue = quickQueue();
  if (!queue.length) return { queue, cur: null };
  let i = queue.findIndex((q) => q.item.id === X.quick.id);
  if (i < 0) i = Math.min(X.quick.i, queue.length - 1);
  X.quick.i = i;
  X.quick.id = queue[i].item.id;
  return { queue, cur: queue[i] };
}

/** Returns the line the keyboard and capture actions apply to. */
function currentLine() {
  if (S.view === 'quick') {
    const { cur } = quickCurrent();
    return cur ? { checklist: cur.c.id, item: cur.item.id, note: '' } : null;
  }
  return S.active ? { ...S.active, note: '' } : null;
}

/** Returns the HTML of the quick test screen: one line at a time, with its keys. */
function viewQuick() {
  const { queue, cur } = quickCurrent();
  const key = (k, label, act, cls = '') => `<button class="qk ${cls}" data-act="quick" data-q="${act}"><kbd>${k}</kbd>${esc(t(label))}</button>`;
  const exit = `<button class="btn small ghost" data-act="quick" data-q="exit">${ICON.x}${esc(t('quick_exit'))}</button>`;
  if (!cur) return `<div class="quick"><div class="empty"><div class="orb">${ICON.check}</div><h2>${esc(t('quick_done_t'))}</h2><p>${esc(t('quick_done_d'))}</p>${exit}</div></div>`;
  const { c, item } = cur;
  const lastAi = [...item.notes].reverse().find((n) => n.author === 'ai');
  const mine = item.notes.filter((n) => n.author !== 'ai');
  const pend = pendingNote(c.id, item.id);
  const noting = X.quick.note || item.id === X.quick.pin || !!pend;
  return `<div class="quick"><div class="quick-top"><span class="badge">${esc(t('quick_of', { i: X.quick.i + 1, n: queue.length }))}</span><span class="from">${esc(c.title)}</span>${originHtml(c)}<span class="spacer"></span>${exit}</div>
    <div class="card quick-card s-${item.status}" data-cl="${esc(c.id)}" data-item="${esc(item.id)}">
      <div class="item-sub">${item.status === 'review' ? `<span class="badge warn">${esc(t('to_confirm'))}</span>` : ''}${item.status === 'failed' ? `<span class="badge bad">${esc(t('waiting_ai'))}</span>` : ''}${metaHtml(item)}</div>
      <h2>${esc(item.text)}</h2>
      ${item.steps || item.expected ? `<div class="kv">${item.steps ? `<div><div class="label">${esc(t('steps'))}</div><div class="pre">${esc(item.steps)}</div></div>` : ''}${item.expected ? `<div><div class="label">${esc(t('expected'))}</div><div class="pre">${esc(item.expected)}</div></div>` : ''}</div>` : ''}
      ${lastAi ? `<div><div class="label">${esc(t('last_ai'))}</div>${noteHtml(lastAi, true)}</div>` : ''}
      ${noting ? `${mine.length ? `<div class="notes">${mine.map((n) => noteHtml(n, false, pend && pend.id === n.id)).join('')}</div>` : ''}${item.status === 'failed' ? severityHtml(item) : ''}
        <div class="composer"><textarea class="field" rows="2" data-draft="note:${esc(item.id)}" data-enter="add-note" placeholder="${esc(t('note_placeholder'))}"></textarea>
        <div class="row"><button class="btn small primary" data-act="add-note">${ICON.note}${esc(t('add_note'))}</button><button class="btn small" data-act="paste">${ICON.paste}${esc(t('paste_file'))}</button>
        ${pend ? `<span class="cite">${ICON.paste}${esc(citation(pend))}</span>` : ''}</div></div>` : (mine.length ? `<span class="chip">${ICON.note}${mine.length}</span>` : '')}
    </div>
    <div class="quick-keys">${key('V', item.status === 'review' ? 'confirm' : 'k_validate', 'validate', 'ok')}${key('P', c.mode === 'double' ? 'rework' : 'k_fail', 'fail', 'bad')}${key('S', 'k_skip', 'skip')}${key('B', 'k_back', 'back')}${key('I', 'k_ignore', 'ignore')}${key('N', 'k_note', 'note')}${T ? key('C', 'k_capture', 'capture') : ''}</div></div>`;
}

/** Puts the cursor in the note field of the quick screen. */
function focusQuickNote() {
  setTimeout(() => { const f = $('.quick-card textarea'); if (f) f.focus(); }, 60);
}

/** Gives the keyboard back to the program the user came from, after a note or a capture started by a global shortcut. */
function giveFocusBack() {
  if (X.returnFocus && T) T.core.invoke('restore_focus').catch(() => {});
  X.returnFocus = false;
}

/** Closes the note of the quick screen and moves on. */
function quickAfterNote() {
  X.quick.note = false;
  X.quick.pin = '';
  render();
  giveFocusBack();
}

/** Runs one action of the quick screen; `silent` is true for a global shortcut pressed from another program. */
async function quickDo(name, silent = false) {
  if (name === 'exit') {
    if (X.overlay && T) return T.core.invoke('toggle_overlay');
    X.quick.note = false; X.quick.pin = '';
    return showView('tests');
  }
  const { queue, cur } = quickCurrent();
  if (!cur) return;
  const ctx = { checklist: cur.c.id, item: cur.item.id, note: '', el: null };
  const step = (d) => { X.quick.note = false; X.quick.pin = ''; X.quick.i = (X.quick.i + d + queue.length) % queue.length; X.quick.id = queue[X.quick.i].item.id; render(); };
  if (name === 'skip') return step(1);
  if (name === 'back') return step(-1);
  if (name === 'validate') { X.quick.note = false; X.quick.pin = ''; const card = $('.quick-card'); if (card) card.classList.add('done'); await sleep(S.config.settings.animations ? 220 : 0); return passItem(ctx); }
  if (name === 'ignore') { X.quick.pin = ''; return ignoreItem(ctx); }
  if (name === 'capture') return startCapture(silent);
  if (name === 'fail') {
    await flushNote(ctx);
    if (!(await act('set_status', { checklist: ctx.checklist, item: ctx.item, status: 'failed' }))) return;
    if (silent) return render();
    X.quick.pin = ctx.item;
    name = 'note';
  }
  if (name === 'note') { X.quick.note = true; render(); focusQuickNote(); }
}

/** Handles the keys of the quick screen and of the annotation tools; returns true when the key was used. */
function extraKey(e) {
  if (X.editor) return X.editor.key(e);
  if (hoverKey(e)) return true;
  if ($('.veil') || S.view !== 'quick' || e.ctrlKey || e.altKey || e.metaKey) return false;
  const typing = e.target.closest && e.target.closest('input, textarea, select');
  if (typing) {
    if (e.key === 'Escape') { e.target.blur(); X.quick.note = false; if (!X.quick.pin) render(); giveFocusBack(); return true; }
    return false;
  }
  const map = { v: 'validate', p: 'fail', s: 'skip', arrowright: 'skip', b: 'back', arrowleft: 'back', i: 'ignore', n: 'note', c: 'capture', escape: 'exit' };
  const k = e.key.toLowerCase();
  const { cur } = quickCurrent();
  if (cur && cur.item.status === 'failed' && ['1', '2', '3'].includes(k)) {
    act('set_severity', { checklist: cur.c.id, item: cur.item.id, severity: ['blocking', 'annoying', 'cosmetic'][k - 1] }).then(() => render());
    return true;
  }
  if (!map[k] || (map[k] === 'capture' && !T)) return false;
  e.preventDefault();
  quickDo(map[k]);
  return true;
}

/** Reacts to a global shortcut sent by the window (pressed while another program is in front). */
function onShortcut(name) {
  if (name === 'capture') return startCapture(true);
  if (S.view !== 'quick' || !S.project) return;
  if (name === 'note') X.returnFocus = true;
  quickDo(name, name !== 'note');
}

/* ---------- Screen capture and annotation ---------- */

/** Captures the screen, lets the user crop and draw on it, then embeds the picture in the current line. */
async function startCapture(fromShortcut, line = null) {
  if (!T) return;
  const ctx = line || currentLine();
  if (!ctx || !S.project) { toast(t('open_line_first'), { type: 'info', id: 'hint' }); return; }
  // The pinned widget is too small for the editor: the main window does it for the same line.
  if (X.overlay) return T.core.invoke('forward_capture', { line: { path: S.project.path, checklist: ctx.checklist, item: ctx.item, back: !!fromShortcut } }).catch(() => {});
  X.returnFocus = !!fromShortcut;
  let shot;
  try { shot = await T.core.invoke('capture_screen'); } catch (e) { giveFocusBack(); return toast(errText(e), { type: 'bad' }); }
  openEditor({ src: shot, crop: true, onClose: giveFocusBack, onSave: (png) => embedPicture(ctx, png) });
}

/** Embeds an annotated picture in a line, in the note being written or in the given note. */
async function embedPicture(ctx, png) {
  const out = await act('attach_png', { checklist: ctx.checklist, item: ctx.item, note: noteTarget(ctx), data: png });
  if (!out) return;
  if (S.view === 'quick') X.quick.note = true;
  finishAttach(ctx, out.result);
}

/** Opens the annotation tool for an embedded file: drawing for a picture, line marking for a text. */
async function annotateFile(ctx) {
  let data = S.files.get(ctx.file);
  if (!data) { try { data = await api('read_attachment', { path: S.project.path, file: ctx.file }); } catch { data = null; } }
  const name = ctx.file.split('/').pop();
  if (data && data.kind === 'image') return openEditor({ src: data.data_url, crop: false, onSave: (png) => embedPicture(ctx, png) });
  if (data && data.kind === 'text') return openMarker(name, data.text, async (text) => {
    const out = await act('attach_quote', { checklist: ctx.checklist, item: ctx.item, note: ctx.note, text });
    if (out) finishAttach(ctx, out.result);
  });
  toast(t('no_annot'), { type: 'info' });
}

/** Opens the picture editor: crop, arrow, circle, frame, free drawing and text; `onSave` receives a PNG data URL. */
function openEditor({ src, crop, onSave, onClose = () => {} }) {
  const COLORS = ['#ff3b5c', '#ffb454', '#37d99a', '#4aa8ff', '#ffffff'];
  const TOOLS = [['crop', 'crop', 'ed_crop', 'c'], ['arrow', 'arrow', 'ed_arrow', 'a'], ['circle', 'circle', 'ed_circle', 'e'], ['rect', 'square', 'ed_rect', 'r'], ['pen', 'pen', 'ed_pen', 'd'], ['text', 'type', 'ed_text', 't']];
  const veil = document.createElement('div');
  veil.className = 'veil editor';
  veil.innerHTML = `<div class="ed-bar">${TOOLS.map(([id, icon, label, k]) => `<button class="ed-tool" data-tool="${id}" title="${esc(t(label))} (${k.toUpperCase()})">${ICON[icon]}<span>${esc(t(label))}</span></button>`).join('')}
      <span class="ed-colors">${COLORS.map((c) => `<button class="ed-color" data-color="${c}" style="--c:${c}"></button>`).join('')}</span><span class="spacer"></span>
      <button class="btn small" data-ed="undo">${ICON.undo}${esc(t('ed_undo'))}</button><button class="btn small ghost" data-ed="cancel">${esc(t('cancel'))}</button><button class="btn small primary" data-ed="save">${ICON.check}${esc(t('ed_save'))}</button></div>
    <div class="ed-stage"><canvas></canvas></div><div class="ed-hint"></div>`;
  $('#modal-root').appendChild(veil);
  const canvas = $('canvas', veil), g = canvas.getContext('2d'), stage = $('.ed-stage', veil);
  const st = { img: null, view: null, scale: 1, tool: crop ? 'crop' : 'arrow', color: COLORS[0], ops: [], draft: null, input: null };

  /** Sizes the canvas so the visible part of the picture fits the window. */
  const fit = () => {
    const w = stage.clientWidth - 24, h = stage.clientHeight - 24;
    st.scale = Math.min(w / st.view.w, h / st.view.h, 3);
    canvas.width = Math.max(1, Math.round(st.view.w * st.scale));
    canvas.height = Math.max(1, Math.round(st.view.h * st.scale));
  };
  /** Draws one shape; coordinates are in picture pixels. */
  const shape = (c, o) => {
    c.strokeStyle = o.color; c.fillStyle = o.color; c.lineWidth = o.lw; c.lineCap = 'round'; c.lineJoin = 'round';
    const { a, b } = o;
    if (o.type === 'rect') c.strokeRect(Math.min(a.x, b.x), Math.min(a.y, b.y), Math.abs(b.x - a.x), Math.abs(b.y - a.y));
    if (o.type === 'circle') { c.beginPath(); c.ellipse((a.x + b.x) / 2, (a.y + b.y) / 2, Math.abs(b.x - a.x) / 2, Math.abs(b.y - a.y) / 2, 0, 0, Math.PI * 2); c.stroke(); }
    if (o.type === 'pen') { c.beginPath(); o.pts.forEach((p, i) => (i ? c.lineTo(p.x, p.y) : c.moveTo(p.x, p.y))); c.stroke(); }
    if (o.type === 'arrow') {
      const ang = Math.atan2(b.y - a.y, b.x - a.x), head = o.lw * 4.5;
      c.beginPath(); c.moveTo(a.x, a.y); c.lineTo(b.x - Math.cos(ang) * head * 0.7, b.y - Math.sin(ang) * head * 0.7); c.stroke();
      c.beginPath(); c.moveTo(b.x, b.y); c.lineTo(b.x - Math.cos(ang - 0.45) * head, b.y - Math.sin(ang - 0.45) * head); c.lineTo(b.x - Math.cos(ang + 0.45) * head, b.y - Math.sin(ang + 0.45) * head); c.closePath(); c.fill();
    }
    if (o.type === 'text') {
      c.font = `700 ${o.lw * 5}px "Segoe UI", sans-serif`; c.textBaseline = 'top';
      c.lineWidth = o.lw * 1.2; c.strokeStyle = 'rgba(0,0,0,.75)'; c.strokeText(o.text, a.x, a.y); c.fillText(o.text, a.x, a.y);
    }
  };
  /** Paints the picture and every shape into a canvas showing the area `view` at the given scale. */
  const paint = (c, view, scale) => {
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.clearRect(0, 0, c.canvas.width, c.canvas.height);
    c.setTransform(scale, 0, 0, scale, -view.x * scale, -view.y * scale);
    c.drawImage(st.img, 0, 0);
    st.ops.filter((o) => o.type !== 'crop').forEach((o) => shape(c, o));
  };
  const draw = () => {
    paint(g, st.view, st.scale);
    if (!st.draft) return;
    if (st.draft.type === 'crop') {
      const { a, b } = st.draft;
      g.save(); g.fillStyle = 'rgba(4,5,10,.55)'; g.beginPath(); g.rect(st.view.x, st.view.y, st.view.w, st.view.h);
      g.rect(Math.min(a.x, b.x), Math.min(a.y, b.y), Math.abs(b.x - a.x), Math.abs(b.y - a.y)); g.fill('evenodd');
      g.strokeStyle = '#fff'; g.lineWidth = 1.5 / st.scale; g.setLineDash([6 / st.scale, 4 / st.scale]); g.strokeRect(Math.min(a.x, b.x), Math.min(a.y, b.y), Math.abs(b.x - a.x), Math.abs(b.y - a.y)); g.restore();
    } else shape(g, st.draft);
  };
  const sync = () => {
    $$('.ed-tool', veil).forEach((b) => b.classList.toggle('on', b.dataset.tool === st.tool));
    $$('.ed-color', veil).forEach((b) => b.classList.toggle('on', b.dataset.color === st.color));
    $('.ed-hint', veil).textContent = t(st.tool === 'crop' ? 'ed_hint_crop' : 'ed_hint');
    canvas.style.cursor = st.tool === 'text' ? 'text' : 'crosshair';
  };
  const point = (e) => {
    const r = canvas.getBoundingClientRect();
    const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
    return { x: clamp(st.view.x + (e.clientX - r.left) / st.scale, st.view.x, st.view.x + st.view.w), y: clamp(st.view.y + (e.clientY - r.top) / st.scale, st.view.y, st.view.y + st.view.h) };
  };
  const close = (saved) => {
    X.editor = null;
    removeEventListener('resize', onResize);
    veil.classList.add('out');
    setTimeout(() => veil.remove(), 180);
    if (!saved) onClose();
  };
  const save = async () => {
    commitText();
    const out = document.createElement('canvas');
    out.width = Math.round(st.view.w); out.height = Math.round(st.view.h);
    paint(out.getContext('2d'), st.view, 1);
    close(true);
    await onSave(out.toDataURL('image/png'));
    onClose();
  };
  const undo = () => {
    const op = st.ops.pop();
    if (op && op.type === 'crop') { st.view = op.prev; fit(); }
    draw();
  };
  /** Turns the text typed on the picture into a shape. */
  const commitText = () => {
    if (!st.input) return;
    const { el, at, lw } = st.input;
    st.input = null;
    const text = el.value.trim();
    el.remove();
    if (text) st.ops.push({ type: 'text', color: st.color, lw, a: at, text });
    draw();
  };
  const onResize = () => { if (st.img) { fit(); draw(); } };

  canvas.addEventListener('pointerdown', (e) => {
    if (!st.img || e.button !== 0) return;
    commitText();
    const p = point(e), lw = Math.max(2, 4 / st.scale);
    if (st.tool === 'text') {
      const el = document.createElement('input');
      el.className = 'ed-input';
      el.style.left = `${e.clientX - stage.getBoundingClientRect().left}px`; el.style.top = `${e.clientY - stage.getBoundingClientRect().top}px`; el.style.color = st.color;
      stage.appendChild(el);
      st.input = { el, at: p, lw };
      setTimeout(() => el.focus(), 0);
      return;
    }
    canvas.setPointerCapture(e.pointerId);
    st.draft = st.tool === 'pen' ? { type: 'pen', color: st.color, lw, pts: [p] } : { type: st.tool, color: st.color, lw, a: p, b: p };
  });
  canvas.addEventListener('pointermove', (e) => {
    if (!st.draft) return;
    const p = point(e);
    if (st.draft.type === 'pen') st.draft.pts.push(p); else st.draft.b = p;
    draw();
  });
  canvas.addEventListener('pointerup', () => {
    const d = st.draft;
    st.draft = null;
    if (!d) return;
    const big = d.type === 'pen' ? d.pts.length > 2 : Math.hypot(d.b.x - d.a.x, d.b.y - d.a.y) * st.scale > 6;
    if (d.type === 'crop') {
      const w = Math.abs(d.b.x - d.a.x), h = Math.abs(d.b.y - d.a.y);
      if (w * st.scale > 12 && h * st.scale > 12) { st.ops.push({ type: 'crop', prev: st.view }); st.view = { x: Math.min(d.a.x, d.b.x), y: Math.min(d.a.y, d.b.y), w, h }; fit(); st.tool = 'arrow'; sync(); }
    } else if (big) st.ops.push(d);
    draw();
  });
  veil.addEventListener('click', (e) => {
    const tool = e.target.closest('.ed-tool'), color = e.target.closest('.ed-color'), cmd = e.target.closest('[data-ed]');
    if (tool) { commitText(); st.tool = tool.dataset.tool; sync(); }
    if (color) { st.color = color.dataset.color; sync(); }
    if (cmd) ({ undo, save, cancel: () => close(false) })[cmd.dataset.ed]();
  });
  X.editor = {
    /** Keyboard of the editor: Enter embeds, Escape cancels, Ctrl+Z undoes, letters choose a tool. */
    key(e) {
      if (st.input) {
        if (e.key === 'Enter') { e.preventDefault(); commitText(); }
        if (e.key === 'Escape') { e.preventDefault(); st.input.el.value = ''; commitText(); }
        return true;
      }
      const k = e.key.toLowerCase();
      if (e.key === 'Enter') { e.preventDefault(); save(); } else if (e.key === 'Escape') close(false);
      else if (e.ctrlKey && k === 'z') { e.preventDefault(); undo(); }
      else { const tool = TOOLS.find((x) => x[3] === k); if (tool && !e.ctrlKey) { st.tool = tool[0]; sync(); } }
      return true;
    },
    state: st,
  };
  addEventListener('resize', onResize);
  const img = new Image();
  img.onload = () => { st.img = img; st.view = { x: 0, y: 0, w: img.naturalWidth, h: img.naturalHeight }; fit(); sync(); draw(); };
  img.src = src;
  sync();
}

/** Opens the line marker of a text file; `onSave` receives the annotated extract as text. */
function openMarker(name, text, onSave) {
  const lines = text.replace(/\r/g, '').split('\n').slice(0, 2000);
  const marked = new Set();
  let last = -1;
  const veil = document.createElement('div');
  veil.className = 'veil';
  veil.innerHTML = `<div class="modal marker"><h3>${esc(t('mk_title', { name }))}</h3><div class="hint">${esc(t('mk_hint'))}</div>
    <div class="mk-lines">${lines.map((l, i) => `<div class="ln" data-i="${i}"><i>${i + 1}</i><span>${esc(l) || ' '}</span></div>`).join('')}</div>
    <label>${esc(t('mk_comment'))}<input class="field" name="comment" autocomplete="off"></label>
    <div class="actions"><button type="button" class="btn ghost" data-x>${esc(t('cancel'))}</button><button type="button" class="btn primary" data-ok>${ICON.check}${esc(t('ed_save'))}</button></div></div>`;
  $('#modal-root').appendChild(veil);
  const done = () => { veil.classList.add('out'); setTimeout(() => veil.remove(), 180); };
  veil.addEventListener('mousedown', (e) => { if (e.target === veil) done(); });
  veil.addEventListener('keydown', (e) => { if (e.key === 'Escape') done(); });
  $('.mk-lines', veil).addEventListener('click', (e) => {
    const row = e.target.closest('.ln');
    if (!row) return;
    const i = Number(row.dataset.i);
    const on = !marked.has(i);
    const range = e.shiftKey && last >= 0 ? [Math.min(last, i), Math.max(last, i)] : [i, i];
    for (let n = range[0]; n <= range[1]; n++) { on ? marked.add(n) : marked.delete(n); $(`.ln[data-i="${n}"]`, veil).classList.toggle('on', on); }
    last = i;
  });
  $('[data-x]', veil).addEventListener('click', done);
  $('[data-ok]', veil).addEventListener('click', async () => {
    if (!marked.size) return toast(t('mk_none'), { type: 'info', id: 'hint' });
    // Keep the marked lines with three lines of context around them.
    const keep = new Set();
    marked.forEach((i) => { for (let n = Math.max(0, i - 3); n <= Math.min(lines.length - 1, i + 3); n++) keep.add(n); });
    const pad = String(lines.length).length;
    const out = [t('mk_head', { name })];
    const comment = $('[name=comment]', veil).value.trim();
    if (comment) out.push(comment);
    out.push('');
    let prev = -1;
    [...keep].sort((a, b) => a - b).forEach((i) => {
      if (prev >= 0 && i > prev + 1) out.push('   …');
      out.push(`${marked.has(i) ? '>>' : '  '} ${String(i + 1).padStart(pad)} | ${lines[i]}`);
      prev = i;
    });
    done();
    await onSave(out.join('\n'));
  });
  $('.mk-lines', veil).focus();
}

/* ---------- Hooks called by the first part of the interface ---------- */

/** Returns the settings cards of the features of this file. */
function extraSettings(sw, sel) {
  const s = S.config.settings;
  const key = (k) => `<div class="set"><div class="txt">${esc(t(k))}</div><input class="field num" style="width:170px;text-align:left" data-set="${k}" data-type="shortcut" value="${esc(s[k])}" spellcheck="false" autocomplete="off"></div>`;
  const models = S.config.templates || [];
  return `<div class="card" data-cat="notify"><h2>${esc(t('s_notify'))}</h2>${sw('notify_enabled')}${sel('notify_style', [['both', t('ns_both')], ['windows', t('ns_windows')], ['turingcheck', t('ns_turingcheck')]])}
      <div class="set"><div class="txt">${esc(t('notify_seconds'))}<small>${Math.round(s.notify_seconds)} s</small></div><input type="range" data-set="notify_seconds" data-type="num" min="1" max="120" step="1" value="${s.notify_seconds}"></div>${sw('notify_sound')}
      <div class="set"><div class="txt">${esc(t('notify_volume'))}<small>${Math.round(s.notify_volume * 100)} %</small></div><input type="range" data-set="notify_volume" data-type="num" min="0" max="1" step="0.05" value="${s.notify_volume}">
        <button class="btn small" data-act="notify-test">${ICON.bell}${esc(t('notify_test'))}</button></div>${sw('taskbar_badge')}${sel('badge_scope', [['project', t('bs_project')], ['all', t('bs_all')]])}</div>
    <div class="card" data-cat="shortcuts"><h2>${esc(t('s_shortcuts'))}</h2>${sel('hover_keys', [['plain', t('hk_plain')], ['shift', t('hk_shift')], ['alt', t('hk_alt')], ['ctrl', t('hk_ctrl')], ['off', t('hk_off')]])}${sw('global_shortcuts')}${onWindows() ? `${sel('widget_effect', [['none', t('we_none')], ['blur', t('we_blur')], ['acrylic', t('we_acrylic')], ['system', t('we_system')]])}<div class="hint" style="margin:-4px 0 10px">${esc(t('we_hint2'))}</div>` : ''}
      <div class="set"><div class="txt">${esc(t('widget_opacity'))}<small>${Math.round(s.widget_opacity * 100)} % · ${esc(t('overlay_hint'))}</small></div><input type="range" data-set="widget_opacity" data-type="num" min="0.15" max="1" step="0.05" value="${s.widget_opacity}"></div>
      <div class="set"><div class="txt">${esc(t('overlay_width'))}<small>260 – 1200</small></div><input class="field num" data-set="overlay_width" data-type="num" value="${s.overlay_width}" inputmode="numeric"></div>
      <div class="set"><div class="txt"><small>${esc(t('sc_hint'))}</small></div></div>
      ${['shortcut_overlay', 'shortcut_capture', 'shortcut_validate', 'shortcut_fail', 'shortcut_skip', 'shortcut_ignore', 'shortcut_note'].map(key).join('')}</div>
    <div class="card" data-cat="templates"><h2>${esc(t('s_templates'))}</h2>${models.map((m) => `<div class="set" data-template="${esc(m.id)}"><div class="txt">${esc(m.title)}<small>${esc(t('tpl_lines', { n: m.lines }))}${m.mode === 'double' ? ` · ${esc(t('double_badge'))}` : ''}</small></div>
      <button class="icon-btn" data-act="del-template" title="${esc(t('delete'))}">${ICON.trash}</button></div>`).join('') || `<div class="set"><div class="txt"><small>${esc(t('tpl_empty'))}</small></div></div>`}</div>`;
}

/** Returns the HTML of the help screen: first steps, keys, the MCP tool and where the data lives. */
function viewHelp() {
  const c = S.config, s = c.settings;
  const steps = [1, 2, 3, 4, 5].map((n) => `<div class="set"><div class="txt"><b>${n}. ${esc(t(`help_s${n}_t`))}</b><small>${esc(t(`help_s${n}_d`))}</small></div></div>`).join('');
  const key = (k, label) => `<div class="set"><div class="txt">${esc(t(label))}</div><span class="kbd">${esc(k)}</span></div>`;
  const cmd = c.mcp_path ? `claude mcp add --scope user turingcheck -- "${c.mcp_path}"` : '';
  const codex = c.mcp_path ? `codex mcp add turingcheck -- "${c.mcp_path}"` : '';
  const line = (label, text) => `<div class="label">${esc(label)}</div><div class="mono" style="user-select:all;word-break:break-all">${esc(text)}</div><div><button class="btn small" data-act="copy-text" data-text="${esc(text)}">${ICON.copy}${esc(t('copy'))}</button></div>`;
  return `<div class="settings">
    <div class="card"><h2>${esc(t('help_start'))}</h2>${steps}</div>
    <div class="card"><h2>${esc(t('help_keys'))}</h2>${key('Ctrl+V', 'hk_paste')}${key('Ctrl+Enter', 'hk_send')}${s.hover_keys === 'off' ? '' : key(`${{ plain: '', shift: 'Shift + ', alt: 'Alt + ', ctrl: 'Ctrl + ' }[s.hover_keys]}V  P  I  N`, 'hk_hover')}${key('#  @', 'pick_hint')}${key('V  P  S  B  I  N  C', 'hk_quick')}${key('1  2  3', 'hk_sev')}
      ${T ? key(s.shortcut_overlay, 'shortcut_overlay') + key(s.shortcut_capture, 'shortcut_capture') + key([s.shortcut_validate, s.shortcut_fail, s.shortcut_skip, s.shortcut_ignore, s.shortcut_note].join('  '), 'hk_global') : ''}</div>
    <div class="card"><h2>${esc(t('help_mcp'))}</h2><div class="set col"><div class="txt"><small>${esc(t(cmd ? 'help_mcp_d' : 'help_mcp_none'))}</small></div>
      ${cmd ? `${line('Claude Code', cmd)}${line('ChatGPT Codex', codex)}<div class="txt"><small>${esc(t('help_mcp_chatgpt'))}</small></div>` : ''}</div></div>
    <div class="card"><h2>${esc(t('help_rm'))}</h2><div class="set col"><div class="txt"><small>${esc(t('help_rm_d'))}</small></div>
      <div class="txt"><small>${esc(t('help_rm_1'))}</small></div>${line('Claude Code', 'claude mcp list')}${line('ChatGPT Codex', 'codex mcp list')}
      <div class="txt"><small>${esc(t('help_rm_2'))}</small></div>${line('Claude Code', 'claude mcp remove --scope user turingcheck')}${line('ChatGPT Codex', 'codex mcp remove turingcheck')}
      <div class="txt"><small>${esc(t('help_rm_3'))}</small></div></div></div>
    <div class="card"><h2>${esc(t('help_data'))}</h2><div class="set col"><div class="txt"><small>${esc(t('help_data_d'))}</small></div><div class="mono" style="word-break:break-all">${esc(c.data_dir || '')}</div>
      ${T ? `<div><button class="btn small" data-act="open-path" data-text="${esc(c.data_dir || '')}">${ICON.folder}${esc(t('open_data_folder'))}</button></div>` : ''}</div>
      <div class="set"><div class="txt">TuringCheck ${esc(c.version)}<small>${esc(t('help_private'))}</small><small>${esc(t('help_license'))}</small></div></div></div></div>`;
}

/** Runs the actions of this file; returns true when the action was handled. */
async function extraAction(name, el, ctx) {
  switch (name) {
    case 'quick': quickDo(el.dataset.q); break;
    case 'quick-start': X.quick.note = false; X.quick.pin = ''; if (S.active) X.quick.id = S.active.item; showView('quick'); break;
    case 'overlay': if (T) T.core.invoke('toggle_overlay'); break;
    case 'sev': { const item = findItem(ctx.checklist, ctx.item); if (item && (await act('set_severity', { checklist: ctx.checklist, item: ctx.item, severity: item.severity === el.dataset.sev ? '' : el.dataset.sev }))) render(); break; }
    case 'tags': editTags(ctx); break;
    case 'toggle-sec': { const key = `${ctx.checklist}|${el.closest('[data-sec]').dataset.sec}`; S.closedSecs.has(key) ? S.closedSecs.delete(key) : S.closedSecs.add(key); render(); break; }
    case 'sec-add': {
      const out = await modal({ title: t('add_line'), ok: t('create'), fields: [{ key: 'text', label: t('line_text'), area: true, rows: 2 }] });
      if (!out || !out.text.trim()) break;
      if (await act('add_item', { checklist: ctx.checklist, text: out.text, section: el.closest('[data-sec]').dataset.sec })) render();
      break;
    }
    case 'goto': gotoLine(el.dataset.goto, el.dataset.gnote); break;
    case 'arch-tab': X.archTab = el.dataset.f; render(); break;
    case 'capture': S.active = { checklist: ctx.checklist, item: ctx.item }; startCapture(false); break;
    case 'export-report': exportReport(); break;
    case 'notify-test': { const was = S.config.settings.notify_enabled; S.config.settings.notify_enabled = true; notify('TuringCheck', t('n_test')); S.config.settings.notify_enabled = was; break; }
    case 'del-template': S.config = await api('delete_template', { template: el.closest('[data-template]').dataset.template }); render(); break;
    case 'chat-copy':
      try {
        const text = await api('chat_export', { path: S.project.path, lang: S.lang });
        await navigator.clipboard.writeText(text);
        toast(t('chat_copied'), { type: 'info' });
      } catch (e) { toast(errText(e), { type: 'bad' }); }
      break;
    case 'chat-paste': {
      const out = await modal({ title: t('chat_paste'), text: t('chat_paste_d'), ok: t('chat_apply'), fields: [{ key: 'text', label: t('chat_answer'), area: true, rows: 9, placeholder: '{ "turingcheck": 1, … }' }] });
      if (!out || !out.text.trim()) break;
      try {
        const r = await api('chat_import', { path: S.project.path, text: out.text });
        toast(t('chat_done', { closed: r.closed, notes: r.notes, lists: r.checklists, lines: r.lines }), { type: 'info' });
        if (r.errors.length) toast(`${t('chat_errors')} ${r.errors.join(' · ')}`, { type: 'bad' });
        await poll();
      } catch (e) { toast(String(e).startsWith('chat_no_json') ? t('chat_no_json') : errText(e), { type: 'bad' }); }
      break;
    }
    case 'copy-text':
      try { await navigator.clipboard.writeText(el.dataset.text); toast(t('copied')); } catch { toast('Clipboard unavailable', { type: 'bad' }); }
      break;
    case 'open-path': if (T) T.core.invoke('reveal_path', { file: el.dataset.text }); break;
    case 'pointers': if (await act('set_pointer_choice', { allow: el.dataset.allow === '1' })) showView('ai'); break;
    default: return dataAction(name, el, ctx);
  }
  return true;
}

/** Gives the pinned widget the height of its content; the window never grows past the screen, the view scrolls instead. */
function fitOverlay() {
  document.documentElement.style.setProperty('--ov', `${Math.round((S.config ? S.config.settings.widget_opacity : 0.45) * 100)}%`);
  const q = $('.quick');
  if (!q || !T) return;
  const h = Math.ceil(q.getBoundingClientRect().height) + 26;
  if (h === X.fitH) return;
  X.fitH = h;
  T.core.invoke('overlay_fit', { height: h }).catch(() => {});
}

/** Turns the pinned window into a widget: see-through, sized by its content, more opaque while it has the keyboard, moved with the mouse. */
function initOverlay() {
  document.documentElement.classList.add('overlay');
  document.body.classList.add('overlay');
  S.view = 'quick';
  const focus = (on) => document.body.classList.toggle('focus', on);
  window.addEventListener('focus', () => focus(true));
  window.addEventListener('blur', () => focus(false));
  focus(document.hasFocus());
  let wait = 0;
  const later = () => { clearTimeout(wait); wait = setTimeout(fitOverlay, 30); };
  later();
  new MutationObserver(later).observe($('#main'), { childList: true, subtree: true });
  document.addEventListener('load', later, true);
  document.addEventListener('mousedown', (e) => {
    if (e.button !== 0 || !T || e.target.closest('button, textarea, input, select, a, img, [data-act], .att, .note')) return;
    T.core.invoke('overlay_drag').catch(() => {});
  });
}

/** Starts the features of this file once the interface is ready. */
function initExtras() {
  if (X.overlay) initOverlay();
  if (T && T.event) {
    T.event.listen('shortcut', (e) => onShortcut(e.payload));
    T.event.listen('refresh', () => poll());
  }
  if (T) T.core.invoke('apply_shortcuts').catch(() => {});
  refreshBadges();
  if (!X.overlay) {
    document.addEventListener('mouseover', (e) => { const line = e.target.closest && e.target.closest('.item[data-item]'); X.hover = line ? line.dataset.item : ''; });
    document.addEventListener('mouseleave', () => { X.hover = ''; });
    document.addEventListener('scroll', sessionSoon, true);
    document.addEventListener('keyup', sessionSoon);
    if (T && T.event) T.event.listen('capture-line', async (e) => {
      const l = e.payload || {};
      if (typeof l.path !== 'string' || typeof l.checklist !== 'string' || typeof l.item !== 'string') return;
      if (!S.project || S.project.path.toLowerCase() !== l.path.toLowerCase()) await openProject(l.path);
      if (S.view === 'quick') S.view = 'tests';
      S.active = { checklist: l.checklist, item: l.item };
      startCapture(!!l.back, { checklist: l.checklist, item: l.item, note: '' });
    });
    // The window asks before it closes: what is being written is saved first.
    if (T && T.event) T.event.listen('closing', async () => { await saveSession(); T.core.invoke('quit').catch(() => {}); });
    // In the program the tick comes from the engine; in a browser a timer is enough.
    if (T && T.event) T.event.listen('watch', () => watchProjects());
    else setInterval(watchProjects, 1000);
    watchProjects();
  }
}
