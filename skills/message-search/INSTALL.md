# Install the Message Search skill

Download and extract `message-search.zip`. Keep the entire `message-search` directory together, including its `references/` folder.

### ChatGPT

In ChatGPT, open **Plugins → Skills → Add → Upload from your computer**, then upload `message-search.zip`. Once installed, invoke it by typing `@message-search` in a chat.

| Host | Move the extracted folder here in your project | Invoke from that project |
| --- | --- | --- |
| Codex CLI | `.agents/skills/message-search/` | Type `$message-search` and select the skill |
| Claude Code | `.claude/skills/message-search/` | Type `/message-search` |

The installed directory contains `SKILL.md` directly inside `message-search/`. Launch your agent in that project and invoke the skill with a request such as “Find passages about listening and cite the exact text.”

Start Message Search with an indexed corpus. The skill uses `http://127.0.0.1:8987` when reachable and falls back to `https://search.designsolutions.no` if the local service cannot be reached. If you started the local service on another port, include its loopback URL in your request.

[Codex skill discovery](https://learn.chatgpt.com/docs/build-skills#where-codex-loads-local-skills) · [Claude Code skills](https://code.claude.com/docs/en/skills)
