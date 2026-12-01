---
description: Show Instinct savings and the shareable one-line summary
---
Run these commands and show both outputs as printed. Add no numbers of your own.

```
export INSTINCT_STORE="${INSTINCT_STORE:-$HOME/.local/share/instinct/bank.hxdb}"
instinct stats
instinct stats --share
```

If the store is empty, say Instinct has no lessons yet and that `/prompts:learn` banks the first one.
