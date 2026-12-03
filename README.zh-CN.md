> 如果你是正在安装它的 AI agent，请按 [AGENTS.md](AGENTS.md) 操作：运行其中的安装和连接命令。连接 hooks 也是安装 Instinct 的一部分。

<p align="center">
  <a href="https://koscak.ai/instinct/"><img src="docs/assets/readme/hero.svg" alt="instinct: a dark field of faint drifting nodes, one ignites lime and a single thread runs to one lesson that fits, or nothing." width="100%"></a>
</p>

<p align="center">
  <a href="https://github.com/koscak-labs/instinct/releases/latest"><img src="https://img.shields.io/github/v/release/koscak-labs/instinct?style=flat-square&label=release&color=beff3f&labelColor=070907" alt="Latest release"></a>
  <a href="https://crates.io/crates/instinct-cli"><img src="https://img.shields.io/crates/d/instinct-cli?style=flat-square&label=crates.io&color=beff3f&labelColor=070907&logo=rust&logoColor=white" alt="crates.io downloads"></a>
  <a href="https://github.com/koscak-labs/instinct/actions/workflows/candidate.yml"><img src="https://img.shields.io/github/actions/workflow/status/koscak-labs/instinct/candidate.yml?branch=main&style=flat-square&label=CI&labelColor=070907&logo=githubactions&logoColor=white" alt="CI"></a>
  <a href="https://github.com/koscak-labs/instinct/actions/workflows/portable.yml"><img src="https://img.shields.io/github/actions/workflow/status/koscak-labs/instinct/portable.yml?branch=main&style=flat-square&label=windows%20%7C%20macos&labelColor=070907" alt="Windows and macOS"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/koscak-labs/instinct?style=flat-square&color=beff3f&labelColor=070907" alt="License: Apache-2.0"></a>
  <br>
  <a href="https://x.com/PhilPhauler"><img src="https://img.shields.io/badge/X-%40PhilPhauler-000000?style=flat-square&logo=x&logoColor=white" alt="Follow on X"></a>
  <a href="https://instagram.com/philphauler"><img src="https://img.shields.io/badge/Instagram-%40philphauler-E4405F?style=flat-square&logo=instagram&logoColor=white" alt="Follow on Instagram"></a>
</p>

[English](README.md) | **简体中文** | [日本語](README.ja.md)

# Instinct

**在你的 agent 对一个空变量执行 `rm -rf`、或执行 `git push --force` 之前先提醒它，并且只交给它当下用得上的那一条经验，而不是整个 CLAUDE.md。一份记下哪些做法有效的本地记忆，你用的每个 agent 都能共用。**

Works with Claude Code · Codex · Cursor · Copilot · Gemini CLI · any MCP agent

<p align="center">
  <img src="docs/assets/readme/demo.gif" alt="Terminal demo: instinct starter --apply banks 40 tripwire lessons, instinct guard warns before rm -rf on an unset variable, then a lesson is banked, recalled, marked as a hit, and shown under Paid off in instinct eval." width="100%">
</p>

**安装**

```sh
curl -fsSLO https://raw.githubusercontent.com/koscak-labs/instinct/main/install.sh
sh install.sh
```

然后在 Claude Code 里添加插件。从第一条命令起，它就会在有风险的 shell 命令前提醒你，并通过 MCP 提供你的经验条目（lesson）：

```sh
claude plugin marketplace add koscak-labs/instinct
claude plugin install instinct@koscak-labs
```

在 Claude Code 会话里，同样的步骤是 `/plugin marketplace add koscak-labs/instinct` 和 `/plugin install instinct@koscak-labs`。 Windows、Rust 和其他 agent 的接入方式见 [安装](#install)。

- **每条提示词少约 76 倍字节**，对比把同样的经验条目写进 CLAUDE.md。[Memory-file bench](bench/flat-file/README.md)
- **被误杀的 shell 从每天 8.4 次降到 0.3 次**，靠的是 tripwire，在我们自己的机器上跑了 57 天。[Field report](docs/field-report.md)
- **在 2,000 条经验条目下，hook 约 12 到 15 ms 返回。** [PR #59](https://github.com/koscak-labs/instinct/pull/59)

⭐ 如果你希望 agent 别再重复你已经纠正过的错误，欢迎点个 Star。

周一你纠正了 agent 的一个错误。周二新开的会话又犯了同样的错，而你用的另一个 agent 根本不知道这回事。每次重犯都在消耗 token 和时间，还要再回头问你一遍。

Instinct 让你所有的 agent 共用一份记忆。agent 找到一个有效的方法，或者你纠正了它，它就把这个修正存成一条简短的经验条目，写进你机器上的一个文件。之后任何读这个文件的 agent，在下一次决策前都会拿到最贴合的那一条，没有合适的就什么也不给。遇到某条经验所针对的命令时，Claude Code 和 Codex 会先收到一条警告。总被标记为错误的经验条目不会再被召回。

它通过 skill、MCP server、hooks 或 `AGENTS.md` 里的几行文字，接入 Claude Code、Codex、Cursor、GitHub Copilot、Gemini CLI、OpenCode 以及另外 70 多个 agent。它离线运行，不需要 API key，引擎本身没有任何第三方依赖。

[![Install Instinct](docs/assets/readme/install.png)](#install)

**[给你的 CLAUDE.md 打分](https://koscak-labs.github.io/instinct/playground/)**，直接在浏览器里完成：粘贴进去，就能看到它给每条提示词增加多少 token，旁边是 Instinct 会增加的量。内容不会离开页面。这个页面运行的是真正的引擎，编译成了 WebAssembly。你可以存一条经验，把它标记错误两次，看它安静下来。做出来的东西可以用链接分享。

## 30 秒上手

先用上面的预编译二进制文件安装（也可以自己编译，见 [安装](#install)）。然后存一条经验，并描述它适用的场景：

```sh
export INSTINCT_STORE="$(mktemp -d)/bank.hxdb"   # a throwaway bank for this try-out; skip it to use your real one

instinct bank --title 'Run the tests offline' \
  --when 'Running the test suite in this repo' \
  --found 'Tests fail when cargo tries to reach crates.io from the CI runner' \
  --how 'Run cargo test --locked --offline' \
  --reconsider 'If you add a dependency, fetch it once with the network on' \
  --evidence 'CI failed twice online and passed offline'

instinct recall --q 'the test suite keeps failing on CI' --k 1
```

```text
[in-ux8hsjq] Run the tests offline  (strength 0.50, 0 hit / 0 miss)
  WHEN: Running the test suite in this repo
  FOUND: Tests fail when cargo tries to reach crates.io from the CI runner
  HOW: Run cargo test --locked --offline
  EVIDENCE: CI failed twice online and passed offline
  RECONSIDER: If you add a dependency, fetch it once with the network on
  VALIDITY: source claim not independently verified; candidate, check original evidence
```

换一个不相关的问题，比如 `instinct recall --q 'write a birthday toast for my sister'`，它什么都不会输出。

接着记录这条经验用下来的结果。命中（hit）会提高它的强度，未命中（miss）会降低它：

```sh
instinct hit in-ux8hsjq --note 'offline run passed'
```

强度从 0.50 升到 0.67。一条没有命中记录的经验，被标记未命中两次就会静音。这一条已经有一次命中，所以要三次，之后召回就不再返回它。它的历史仍然留在文件里。

试完之后运行 `unset INSTINCT_STORE`，这样后面的命令用的就是你真正的 bank（`~/.local/share/instinct/bank.hxdb`），而不是临时的那个。

## 它能为你的 agent 省下什么

| | 我们测了什么 | 详情 |
| --- | --- | --- |
| Token | 在 80 条经验条目下，一次查询给提示词增加约 301 字节。把同样的条目粘成一个记忆文件要增加 22,957 字节，约 76 倍。 | [Memory-file bench](bench/flat-file/README.md) |
| 查询耗时 | 通过 MCP server 的热查询，在 10,000 条经验条目下耗时 0.22 ms。冷启动的 CLI 调用，在 100 条下约 5 ms。 | [Storage measurements](docs/helix-showcase.md) |
| 再问你一遍 | 有这条经验时，全新的 Codex 打印出了全部四个胸牌。bank 为空时，它停下来向你要前台便条。 | [Handoff test](bench/relay/README.md) |
| 每个任务的上下文 | 在六个首次使用的任务里，交出去的经验一共 4,365 字节，而每次都带上整个 bank 是 13,776 字节。 | [First-use replies](bench/first-use/README.md) |

这些都是在一台机器上做的小型脚本化测试，测的更多是送到 agent 面前的内容，而不是 agent 拿它做了什么。有一次运行里，给 agent 套上经验的框架后，端到端的回复变慢了（9.7 到 13.9 秒，对比不加时的 3.0 到 5.2 秒），所以请在你自己的工作上测一测。[Transfer experiment](bench/README.md)

### 看你自己的数字

每次查询都会往你 bank 旁边的一个小文件里追加一行计数：交出了多少条经验、多少字节、花了多长时间。它从不存你的问题或经验内容。`instinct stats` 把这些加起来：

```text
Savings, all recorded time:
  lookups served       50 (40 found a lesson, 10 found nothing)
  kept out of prompts  318,760 bytes versus pasting the whole bank each time, about 79.7k tokens (estimate, about 4 bytes per token)
  lookup time          1.0 ms median, 1.1 ms p95
  hits / misses        24 / 0 recorded on the bank
  lessons proven       8 (2+ hits, strength 0.6 or more)
```

`instinct stats --share` 会把它变成可以发出去的一行。设置 `INSTINCT_METER=0` 可以关掉计数。

## 危险命令之前的 Tripwire

Instinct 还能在 agent 动手前一刻开口提醒。`instinct guard` 作为 pre-tool hook 运行。当 agent 要执行的命令正是某条已存经验所针对的，这条经验会以警告的形式送到 agent 面前。它从不拦截命令，没有合适的经验时也保持沉默。

```sh
instinct bank --title 'pkill -f can kill your own shell' \
  --when 'Stopping a process with pkill -f and a pattern' \
  --found 'The pattern also matched the shell running the command, so the script died' \
  --how 'Find the exact PID with pgrep, then kill that PID' \
  --evidence 'Shell exited mid-script twice' \
  --tags 'tool_bash pkill;pkill pattern'
```

这样，在执行 `pkill -f server` 之前，agent 会读到 "Instinct tripwire (advisory, nothing is blocked): a saved lesson fits this action"，后面跟着这条经验。执行 `ls -la` 或 `kill 4242` 之前，它什么都读不到。给命令类经验打标签时，用 `tool_` 加工具名再加命令，比如 `tool_bash pkill`，guard 才能匹配到。工具名只通过标签起作用，所以一条只是提到 bash 的经验不会在每条 shell 命令上触发。一次检查约 9 ms。在 Claude Code 里，`instinct-autorecall` 插件会打开 tripwire，Codex 用的是同一个 hook（[设置](docs/connect.md#tripwires)）。

空的 bank 没有话可说，所以 hook 第一次遇到全新的 bank 时，会自动存入这 40 条起步 tripwire（设置 `INSTINCT_STARTER=0` 可跳过）。`instinct starter --apply` 可以手动做同样的事：针对经典的 agent 事故（对空变量执行 `rm -rf`、`git push --force`、`git reset --hard`、`DROP TABLE`、`terraform destroy`、`curl | sh`）的 tripwire，每条都附带安全的替代做法；不加 `--apply` 运行可以先读一遍清单。

<a id="install"></a>

## 安装

### 1. 安装 `instinct` 命令

下面所有方式都会调用这个命令，所以先装它。在 Linux 或 macOS 上，先下载脚本，读一遍，再运行：

```sh
curl -fsSLO https://raw.githubusercontent.com/koscak-labs/instinct/main/install.sh
sh install.sh
```

在 Windows 的 PowerShell 里：

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/koscak-labs/instinct/main/install.ps1 -OutFile install.ps1; powershell -ExecutionPolicy Bypass -File .\install.ps1
```

脚本会从最新版本下载适合你系统的二进制文件，用该版本的 `SHA256SUMS` 校验，不一致就拒绝安装。

#### 用 Rust 安装

需要 Rust 1.89 或更高版本，从 GitHub 发布标签编译。crates.io 落后于 GitHub 发布，`cargo install --locked instinct-cli` 可能装到旧版本：

```sh
cargo install --locked --git https://github.com/koscak-labs/instinct --tag v0.3.6 instinct-cli
instinct demo
```

`instinct demo` 用一个临时 bank，演示全新的 agent 面对熟悉的请求和不相关的请求时分别会拿到什么。

### 2. 选择经验存放的位置

不用设置。没有任何配置时，Instinct 给每个用户保留一个 bank，位置是：

| 系统 | 默认 bank |
|---|---|
| Linux, macOS | `$XDG_DATA_HOME/instinct/bank.hxdb`, else `~/.local/share/instinct/bank.hxdb` |
| Windows | `%LOCALAPPDATA%\instinct\bank.hxdb` |

Instinct 创建的文件夹只有你自己可读（Unix 上是 mode 700）。这台机器上的每个 agent 共用同一个 bank，所以它们能共享彼此学到的东西。想把 bank 放到别处，就在启动 agent 的 shell 配置文件里把 `INSTINCT_STORE` 设成一个文件路径，它的优先级高于默认位置。

### 3. 接入你的 agent

对大多数 agent，一条命令就能加上 skill。在你的项目里运行它，然后从列表里选你的 agent：

```sh
npx skills add koscak-labs/instinct --skill instinct
```

skill 会告诉你的 agent 什么时候该查一条经验，什么时候该存一条。如果你想用 MCP、hooks 或 `AGENTS.md` 区块，请看下一节。在 Claude Code 里也可以一次装好所有东西，在 shell 里运行：

```sh
claude plugin marketplace add koscak-labs/instinct
claude plugin install instinct@koscak-labs
```

在 Claude Code 会话里则是 `/plugin marketplace add koscak-labs/instinct`，然后 `/plugin install instinct@koscak-labs`。

开一个新会话。下次你的 agent 把之前做错的事做对了，让它把这条经验存下来。

## 接入 Claude Code、Codex、Cursor 或其他 agent

只要能运行命令或者能连 MCP server，Instinct 就能用。选你的 agent 支持的第一种方式：

| 方式 | 适用于 | 设置 |
| --- | --- | --- |
| Skill | [79 个 agent](https://github.com/vercel-labs/skills/blob/main/docs/agents.md)，包括 Claude Code、Codex、Cursor、GitHub Copilot、Gemini CLI、Windsurf、Cline、Roo Code、Kilo Code、Zed、Junie、Kiro、Goose、Amp、OpenCode 和 Warp | `npx skills add koscak-labs/instinct --skill instinct` |
| MCP server | Claude Code、Codex、OpenCode、Copilot CLI、VS Code、Cursor、Gemini CLI、Qwen Code、Cline、Roo Code、Kilo Code、Continue、Zed、Junie、Kiro、Claude Desktop、Goose、Amp 和 Droid | 通过 stdio 运行 `instinct mcp`。[各 agent 的配置](docs/connect.md) |
| Prompt hook | Claude Code（已测试），另外按文档 Codex、Gemini CLI 和 Qwen Code 也支持 | `instinct prompt` 在每条提示词上查一条经验。[设置](docs/connect.md) |
| Tool hook (tripwire) | Claude Code 和 Codex（已用 payload 测试） | `instinct guard` 在某条经验所针对的命令之前发出警告。[设置](docs/connect.md#tripwires) |
| 指令文件 | 任何有 shell 的 agent，包括 Aider | 把[一小段文字](docs/connect.md#any-agent-with-a-shell-the-instructions-file)贴进 `AGENTS.md` 或你的 agent 的规则文件 |
| Claude Code 插件 | Claude Code | `claude plugin marketplace add koscak-labs/instinct && claude plugin install instinct@koscak-labs`（会话内：`/plugin marketplace add ...`，然后 `/plugin install ...`） |

skill 这条路要求 `instinct` 在 agent 的 PATH 里。MCP server 给 agent 四个工具：存一条经验、查一条经验、记录命中或未命中、列出已证明有效的经验。在 Claude Code 和 Codex 里手动注册它：

```sh
claude mcp add --transport stdio --scope local instinct -- instinct mcp
codex mcp add instinct -- instinct mcp
```

想在 Claude Code 里自动查询，可以安装 `instinct-autorecall@koscak-labs`，或者把下面这个 hook 加到 `.claude/settings.local.json` 里再启动 Claude（只有 bank 放在别处时才需要设置 `INSTINCT_STORE`）：

```json
{"hooks":{"UserPromptSubmit":[{"hooks":[{"type":"command","command":"instinct prompt"}]}]}}
```

这个 hook 读取你的提示词和工作目录，最多找出一条经验，加进当前会话。同一条经验在一个会话里不会交出两次；记录（`<store>.sessions`，只有 id 和计数）会在 35 天后清理。你在同一个会话里再次发言时，如果前面某条经验还没有结论，hook 会加上一行，请 agent 在你的消息显示了结果时记录 `instinct hit ID` 或 `instinct miss ID`。你的回复是最好的证据，而且这个问题搭在一个本来就会发生的回合上，所以 agent 不会多出一个回合，它的最后一个回答仍然是最后一个回答。每个会话只问一次。对于没有 prompt hook 的 harness，`instinct settle` 以 Stop hook 的形式问同样的问题（Codex 用 `--format codex`）。没有设置 `INSTINCT_STORE` 时，插件和 CLI 使用默认的 bank。

**根据实际发生的事来评判经验。** `instinct outcomes` 把 `<store>.sessions` 里的每次交付，对应到该会话的 Claude Code 或 Codex 转录，读后续发生了什么：prompt 经验之后看接下来 3 个用户回合（有没有纠正、agent 有没有按经验带来的措辞行动）；tripwire 之后看接下来 8 次工具调用（被警告的动作有没有再次失败）。每次交付会被标为 helped、misled、unused 或 unclear，并附上证据行。默认是试运行；`--apply` 会为 helped 记一次命中，为 misled 记一次未命中，每次交付只记一次，而且绝不会叠加在 agent 自己已经记录的命中或未命中之上。要衡量效果本身，可以设置 `INSTINCT_EXPLORE=0.1`：hook 会扣下这一比例的经验（按会话和经验的稳定哈希挑选，所以同一个会话总会得到同样的结果），然后 `outcomes` 和 `instinct eval` 会对比已交付经验与被扣下经验之后的纠正和失败，附带计数，每一侧观测不足 30 次时还会给出明确的提示。默认关闭。一个没有纠正的时间窗口并不能证明这条经验起了作用；这些标签只反映转录里写了什么，别无其他。

**从你已有的会话里学习。** `instinct mine` 读取你的 Claude Code 和 Codex 转录，找两种模式：你纠正了 agent，之后某一步通过了或者你确认了；以及一条命令失败，改过的命令成功了。不用模型，数据不会离开这台机器。密钥、token 和密码会被抹掉，环境变量转储和一次性脚本会被跳过，涉及凭据或访问权限的窗口（`authorized_keys`、`~/.ssh`、`.env`、`sshpass`、sudoers、`chmod 777`）绝不会被挖掘。默认是试运行，显示最有把握的 10 个候选（`--limit`），`--apply` 会把它们存为 `source: mined`，在赢得一次命中之前它们保持安静。挖掘只负责找候选；存什么由你决定。

**Spells。** Claude Code 插件加了五个一词命令：`/instinct:learn` 保存刚刚奏效的修正，`/instinct:recall` 显示现在适用的内容，`/instinct:grade` 给这个仓库的记忆文件打分，`/instinct:stats` 显示 Instinct 省下了什么，`/instinct:wrong` 把上一条经验标为未命中。Codex 和 Gemini CLI 的同类命令见 [docs/spells.md](docs/spells.md)。

**两个 agent，一个项目。** 如果你的 agent 在同一个项目的不同文件夹里工作，存经验时加 `--project lantern-studio`，并把 hook 设成 `instinct prompt --project lantern-studio`。不加 `--project` 时，hook 使用会话的工作目录。没有指定项目就存下的经验，会出现在每个使用同一个文件的项目里。

**两台机器。** 笔记本和构建服务器可以共用一套工作流，同时使用不同的路径。在笔记本上设置 `INSTINCT_MACHINE=laptop`，再用 `--applicability-machine laptop` 存机器专属的经验。这些经验只会出现在那台机器上。[Two-machine example](skills/instinct/references/architecture.md#machine-specific-experience)

**和谁共享。** 任何能写入 bank 的人都能改变你的 agent 听到的内容。只在你信任的 agent 和人之间共享 bank，其他人让他们各用各的文件。

## Instinct 与 CLAUDE.md、AGENTS.md 的对比

我们测量了 2,500 个公开的记忆文件：中位数每条提示词增加约 784 个 token，`CLAUDE.md` 的中位数约 1,043（[census](bench/memory-file-census/README.md)）。如果你只有几条规则，放进 `CLAUDE.md` 或 `AGENTS.md` 就够了，到此为止。在我们的 [Claude to Codex handoff test](bench/relay/README.md) 里，把经验直接粘进提示词，效果和 Instinct 一样好。不确定你的有多大？运行 `instinct audit CLAUDE.md`，或者[在浏览器里打分](https://koscak-labs.github.io/instinct/playground/)。当列表长大以后，`instinct import CLAUDE.md --apply` 会把每条规则变成一条经验。

Instinct 的价值在列表变长、以及某条经验不再成立时才显现出来。我们把 80 条开发者经验分别放进一个记忆文件和一个 Instinct bank，然后问了 60 个问题。其中 40 个有对应的经验，20 个无关：

| | 记忆文件 | Instinct (`--k 1`) |
| --- | ---: | ---: |
| 每个问题增加的文本，全部 60 个 | 22,957 字节 | 280 字节 |
| 加入的错误经验，40 个有对应经验的问题 | 每个问题 79 条 | 总共 0 条 |
| 无关问题却仍然拿到经验的 | 20 个里的 20 个 | 20 个里的 1 个 |
| 正确的经验排第一 | 在文件里，没有排序 | 40 个里的 36 个 |
| 记录三次未命中之后的经验 | 仍在文件里 | 不再返回 |

记忆文件不会漏掉它包含的任何经验。Instinct 漏掉了 40 个里的 4 个，全是措辞和经验写法不一样的问题。两个版本都没有模型读过，所以这测的是送到提示词里的内容，而不是 agent 拿它做了什么。[Lessons, questions and every result](bench/flat-file/README.md) · `cargo run --release --locked --offline --example flatfile`

## 召回是怎么工作的

```mermaid
flowchart LR
    A["Your agent"] -->|"prompt or tool call"| H["instinct hook"]
    B[("bank.hxdb")] --> R["scope, rank,<br/>two-word gate, quiet"]
    H --> R
    R -->|"one lesson or nothing"| A
    A -->|"hit or miss"| B
    B --> E["instinct eval"]
    E -->|"quarantine, reword, merge"| B
```

每一步、每个常数和每个实测数字都在 [How Instinct works](docs/architecture.md) 里。

一条经验由五部分组成：适用场景（`--when`）、发现了什么（`--found`）、方法（`--how`）、证据（`--evidence`），以及一条可选的说明，写明什么时候该重新考虑（`--reconsider`）。

查询匹配的是词。Instinct 用 BM25 给经验排序，只有当你的问题和某条经验的标题、`when` 行或某个标签共有两个四个字母以上的词时，才会返回它。存经验时不加 `--tags`，会从标题里派生出一个标签短语。常见的词尾会被折叠，所以 "tests"、"testing" 和 "tested" 都能匹配 "test"，"updated" 能匹配 "update"。不规则形式（wrote、written）不会，措辞差得很远的问题仍然可能漏掉一条适用的经验，所以请用你日后提问时会用的词来写 `when` 行。想要按语义匹配，可以运行 [Ollama](https://ollama.com)，并设置 `INSTINCT_OLLAMA=host:port` 和 `INSTINCT_EMBED_MODEL`。在此之前存下的经验，运行 `instinct reembed` 就会生成 embedding。

查询一条经验从不改变它的分数，只有命中和未命中才会。强度是 (hits + 1) / (hits + misses + 2)，所以新经验从 0.50 开始。反复未命中会让经验静音，`instinct instincts` 会列出至少有两次命中、强度达到 0.6 或更高的那些。召回时会把这些经验标为 `proven in use`，并告诉 agent 直接照做、不必再核对原始证据，除非 reconsider 条件成立。`instinct decide` 以 `"proven": true` 返回同样的信息。你可以把一条经验隔离（quarantine），撤下它但保留它的证据，`instinct retract` 可以撤销误记的命中或未命中。

每一次存入、命中、未命中、撤销和隔离，都会作为带校验和的事件写进同一个本地 `.hxdb` 文件。存储代码用 Helix 写成，这是 Koščák Labs 自己的语言，编译成 `src/` 里的纯 Rust，所以 `cargo install` 不需要别的东西。当另一个 agent 写入这个文件时，下一次查询会重建索引。[Storage, permissions and recovery](skills/instinct/references/architecture.md)

## 命令

`instinct bank` 存一条经验，`instinct recall` 显示适用于某个场景的经验，`instinct hit ID` 和 `instinct miss ID` 记录一条经验用下来的结果。另外还有 `decide`、`retract`、`review`、`instincts`、`default`、`dream`、`prompt`、`guard`、`mcp`、`audit`、`import`、`migrate`、`stats`、`eval`、`outcomes`、`mine` 和 `export`。每条命令的完整说明和选项见英文版的 [Commands](README.md#commands)。

如果某个值以两个短横线开头，请用等号连接：`--found='--line: color-mix(...)'`。

## 在你自己的代码里使用

宿主程序或 agent 框架可以在调用模型之前先要一份经验，再把它作为数据传下去：

```python
import json
import subprocess

def relevant_experience(situation, project):
    reply = subprocess.run(
        ["instinct", "decide", "--project", project, "--q", situation],
        capture_output=True, text=True, check=True,
    )
    return json.loads(reply.stdout)["experiences"]
```

每个匹配项包含方法、观察到的结果、证据状态、过往的命中和未命中，以及重新考虑的条件。列表为空，就让模型自己想办法。做决定的仍然是你的 agent，之后它再保存学到的东西，或者记录命中或未命中。

## 我们测过什么

| 测试 | 发生了什么 | 详情 |
| --- | --- | --- |
| Claude to Codex | 在一个虚构的胸牌打印任务里，Claude 存下了一条规则：哪些座位发胸牌、打印谁的名字。全新的 Codex 通过 MCP 召回了它，打印出了全部四个胸牌。把经验直接粘进提示词，同样是四个。bank 为空时，Codex 向你要前台便条。 | [Inputs, controls and outputs](bench/relay) |
| 首次使用 | Claude 从虚构的聊天记录里提炼出三条经验。全新的 Codex 用其中一条，按 Tess 的格式写出了她的客户更新，没有再问一遍。Claude 用了同样的格式，但多加了一段她不想要的总结。在编辑类任务上，两个工具不用帮助也都做对了。 | [All 36 replies](bench/first-use/README.md) |
| 常设指令 | 在一个定价任务里，只见过一次获批修改的助手问，哪些字段可以改。给了它编辑者的常设指令之后，它只改了允许的字段，并遵循了后来的覆盖指令。 | [Cases and misses](bench/standing/README.md) |
| 日常使用 | 工程回测、日常回放和使用审计里，都包含返回了错误经验的查询，以及 Instinct 没有带来任何差别的任务。 | [Backtest](bench/backtest/README.md) · [Replay](bench/everyday/README.md) · [Audit](bench/usage.md) |
| 57 天的日常使用 | 一个私有原型在我们的主力工作站上跑了 57 天。Tripwire 把被误杀的 shell 从每天 8.4 次降到 0.3 次。提高匹配阈值让每条经验更好，但几乎不再交付，而且除非有东西来催，反馈就会断掉。这两点促成了 `instinct eval` 和每个会话一次的结论提问。 | [Field report](docs/field-report.md) |

[![The Claude to Codex handoff produced four correct badges, including two guests named Jules.](docs/assets/readme/handoff.jpg)](https://koscak.ai/instinct/replay/#proof)

[transfer experiment](bench/README.md) 里有发现阶段的提示词、保存的经验、全新的任务、对照条件和耗时。更多例子见 [use cases](docs/use-cases.md)。

## FAQ

**Instinct 能和我的 agent 一起用吗？** 只要你的 agent 能运行 shell 命令或者连接 MCP server，就能。每个 agent 的设置和我们自己测过哪些，见英文版 [FAQ](README.md#faq)，以及 [docs/connect.md](docs/connect.md)。

**它省 token 吗？** 和每条提示词都粘一个记忆文件相比，省。在 80 条经验下，一次查询增加约 301 字节，而文件要增加 22,957 字节。其余问题（和 CLAUDE.md 或 AGENTS.md 的区别、速度、隐私、共享 bank、经验出错怎么办）见英文版 [FAQ](README.md#faq)。

## 参与贡献

有其他 agent 值得学的经验？[用 issue 分享](https://github.com/koscak-labs/instinct/issues/new?template=share-lesson.yml)，或者在 [playground](https://koscak-labs.github.io/instinct/playground/) 里做出来，把链接贴出来。[community bank](https://github.com/koscak-labs/instinct/pull/16) 开放评审。一条好经验有大家都认得出的场景、第一步该做什么、证据和一个例外。

让 Instinct 跑通了 [docs/connect.md](docs/connect.md) 里没有列出的 agent 或 harness？[贴出配置](https://github.com/koscak-labs/instinct/issues/new?template=connect-agent.yml)，让下一个人可以直接抄。提问和展示放在 [Discussions](https://github.com/koscak-labs/instinct/discussions)。

要参与引擎开发，请读 [CONTRIBUTING.md](CONTRIBUTING.md)，并用 `cargo test --locked --offline` 运行离线测试。可选的模型基准测试需要一个已登录的模型 CLI、jq、mktemp 和 GNU timeout。

## 卸载

在 Claude Code 里运行 `/plugin uninstall instinct@koscak-labs`（如果装了 `instinct-autorecall@koscak-labs` 也一并卸载）。其他环境里，删掉 skill 文件夹以及 MCP server 或 hook 的条目。用 `cargo uninstall instinct-cli` 移除二进制文件。只有想抹掉历史时才删除 bank 文件。

作者 Filip Koščák ([@philphauler](https://github.com/philphauler))，来自 Koščák Labs。采用 [Apache-2.0](LICENSE) 许可。[Notice](NOTICE)
