# Install Sermon Search in Codex CLI

Extract the `sermon-search` directory into `.agents/skills/` under the folder where you want to use the skill. Keep the whole directory together, including the `references/` folder.

From that working folder, start Codex CLI. Type `$sermon-search` and select the skill, then enter a request such as “Find passages about listening and cite the source text.” To check discovery, open the `/skills` picker and look for `sermon-search`.

Run Codex in a local session that can reach the Message Search service at `http://127.0.0.1:8987`. Start the service and load the corpus before attempting a real search.

[Codex skill discovery and invocation](https://learn.chatgpt.com/docs/build-skills)
