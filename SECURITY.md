# Security

## Reporting a vulnerability

Please report security problems privately through GitHub: open the [Security tab](https://github.com/koscak-labs/instinct/security) and choose **Report a vulnerability**. Do not open a public issue for a vulnerability. We will credit you in the fix unless you ask us not to.

Fixes go into the latest release. Older versions do not get backports.

## What to know before you share a bank

Instinct puts saved text in front of an AI agent. That makes the bank file part of your agent's instructions, so treat write access to it like write access to your agent's prompt.

- **Anyone who can write to a bank can change what your agents are told.** A lesson can carry instructions an agent will read and may follow. Share a bank only between people and agents you trust, and give everyone else their own file.
- **Keep the file private.** Create banks with `umask 077` so only your user can read them. The Claude Code plugin does this for its default path, `~/.local/share/instinct/bank.hxdb`. The CLI writes the bank file with mode 600.
- **Read lessons from others before you import them.** Community lessons are reviewed in public, but a lesson is still text written by someone else. Check what it tells the agent to do before you add it to your bank.
- **Saved evidence is a claim, not proof.** A lesson saved with `instinct bank` is marked as an unverified candidate. Hits and misses change how strongly it is suggested, and they come from whoever records them.
- **Lookups stay on your machine.** Recall runs offline by default. If you set `INSTINCT_OLLAMA`, the question and lesson text are sent to that Ollama server to build embeddings, so point it at a server you control.
- **Do not save secrets.** Lessons are stored as plain text, and `instinct export` prints them. Keep tokens, passwords and private keys out of lesson fields.

## Scope

In scope: the `instinct` CLI, the MCP server, the prompt hook, the Claude Code plugins, the `.hxdb` store and the browser playground in this repository.

Out of scope: problems that need write access to your bank or your user account to begin with, and the behaviour of the AI models that read the lessons.
