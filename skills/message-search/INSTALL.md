# Install the Message Search skill

Upload `message-search.zip` directly in ChatGPT. For Codex CLI or Claude Code, extract the archive and use the `skills/message-search/` directory, keeping its `references/` folder with `SKILL.md`.

### ChatGPT

In ChatGPT, upload `message-search.zip` under **Plugins → Skills → Add → Upload from your computer**. Then add a custom MCP server connection for `https://search.designsolutions.no/mcp` under Plugins and enable its read-only tools. Once both are installed, invoke Message Search in a chat.

| Host | Move the extracted folder here in your project | Invoke from that project |
| --- | --- | --- |
| Codex CLI | Copy `skills/message-search/` to `.agents/skills/message-search/` | Type `$message-search` and select the skill |
| Claude Code | Copy `skills/message-search/` to `.claude/skills/message-search/` | Type `/message-search` |

The installed directory contains `SKILL.md` directly inside `message-search/`. Launch your agent in that project and invoke the skill with a request such as “Find passages about listening and cite the exact text.”

Start Message Search with an indexed corpus. The skill uses `http://127.0.0.1:8987` when reachable and falls back to `https://search.designsolutions.no` if the local service cannot be reached. If you started the local service on another port, include its loopback URL in your request.

[Codex skill discovery](https://learn.chatgpt.com/docs/build-skills#where-codex-loads-local-skills) · [Claude Code skills](https://code.claude.com/docs/en/skills)
