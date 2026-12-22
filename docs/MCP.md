# TuringCheck tool for AI assistants (MCP)

*[Version française plus bas](#français).*

`turingcheck-mcp` gives an assistant ready-made commands, so it no longer edits the JSON files by hand.

- **Nothing is public**: it is a small program started on your computer by your assistant. It only talks to that assistant and only reads the files of your projects. No server, no network port, no account.
- Keep it **next to `TuringCheck.exe`**: it reads the same settings.

## 1. Add it to Claude Code

In TuringCheck, open **Help** and copy the command shown under "Tool for AI assistants": it already contains the right path. It looks like this:

```powershell
claude mcp add --scope user turingcheck -- "C:\path\to\turingcheck-mcp.exe"
```

`--scope user` makes it available in all your projects. Remove it to add the tool to the current project only.

### ChatGPT (Codex)

Codex is the coding assistant of ChatGPT (terminal, editor extension, desktop app). It reads `AGENTS.md`, which TuringCheck fills in. To give it the tool as well:

```powershell
codex mcp add turingcheck -- "C:\path\to\turingcheck-mcp.exe"
```

The same thing by hand, in `%USERPROFILE%\.codex\config.toml`:

```toml
[mcp_servers.turingcheck]
command = 'C:\path\to\turingcheck-mcp.exe'
```

The ChatGPT chat on the web cannot read the files of your computer, so it cannot use this tool. Use copy and paste instead: in TuringCheck, tab **AI instruction** of a project, **Copy the request for the chat**, then **Paste the answer of the chat**.

## 2. Check

```powershell
claude mcp list
```

The `turingcheck` line must be marked as connected. Sessions that were already open must be restarted.

## 3. Use it

Nothing to do: the instruction written by TuringCheck tells the assistant to prefer these tools. To try, ask "use turingcheck_todo".

| Tool | Role |
|---|---|
| `turingcheck_todo` | Lines waiting for the assistant, most serious first, with your notes and the paths of the files |
| `turingcheck_add_checklist` | Creates a checklist (simple or double validation) with its lines |
| `turingcheck_add_lines` | Adds lines to a checklist |
| `turingcheck_line` | Reads one line with all its notes |
| `turingcheck_note` | Adds a note from the assistant |
| `turingcheck_close` | Closes a line: archived, "to confirm" or "to re-test", following your settings |

The project is the folder where the assistant works. It can give another folder with the `project` argument.

## 4. Remove it

```powershell
claude mcp remove --scope user turingcheck
```

## Other assistants

Any MCP client that starts a local program ("stdio") works the same way: command = path of `turingcheck-mcp`, no argument.

---

## Français

`turingcheck-mcp` donne à un assistant des commandes prêtes à l'emploi : il n'écrit plus les fichiers JSON à la main.

- **Rien n'est public** : c'est un petit programme lancé sur votre PC par votre assistant. Aucun serveur, aucun port réseau, aucun compte.
- Gardez-le **à côté de `TuringCheck.exe`** : il lit les mêmes paramètres.

1. **Ajouter** : dans TuringCheck, ouvrez **Aide** et copiez la commande de votre assistant sous « Outil pour les assistants IA » (elle contient déjà le bon chemin), puis lancez-la dans un terminal. Il y en a une pour Claude Code et une pour ChatGPT Codex (`codex mcp add turingcheck -- "chemin"`). La discussion ChatGPT sur le web ne peut pas lire vos fichiers : utilisez le copier-coller de l'onglet « Instruction IA » (« Copier la demande », puis « Coller la réponse »).
2. **Vérifier** : `claude mcp list` doit montrer `turingcheck` connecté. Relancez les sessions déjà ouvertes.
3. **Utiliser** : rien à faire, l'instruction de TuringCheck dit à l'assistant de préférer ces outils. Pour essayer : « utilise turingcheck_todo ».
4. **Retirer** : `claude mcp remove --scope user turingcheck`.

Les outils sont ceux du tableau ci-dessus.
