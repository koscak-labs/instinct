---
description: Show Instinct savings and the shareable one-line summary
allowed-tools: Bash(instinct stats *)
---
## Stats

!`export INSTINCT_STORE="${INSTINCT_STORE:-$HOME/.local/share/instinct/bank.hxdb}"; instinct stats 2>&1 || true`

Share line (last 7 days):
!`export INSTINCT_STORE="${INSTINCT_STORE:-$HOME/.local/share/instinct/bank.hxdb}"; instinct stats --share 2>&1 || true`

Show both blocks as printed. Do not add numbers of your own. If the store is empty, say that Instinct has no lessons yet and that `/instinct:learn` banks the first one.
