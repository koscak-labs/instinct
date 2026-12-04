> AI エージェントとしてセットアップする場合は [AGENTS.md](AGENTS.md) に従い、そのインストールと接続のコマンドを実行してください。hooks の接続も Instinct のセットアップに含まれます。

# Instinct

Instinct なら、チャットが終わっても解決方法は残ります。たとえば、プロジェクトのテストをオフラインで動かせるコマンドが見つかったら、自分でもエージェントでも手元のコンピューターに保存できます。次に同じテストで困ったときは、Instinct に接続した別のエージェントでも、そのコマンドを探せます。

- **実例を見る：** [Claude が記録したルールで、新しい Codex セッションが正しい名札を4枚作れた例](bench/relay/README.md)。インストールは不要です。
- **自分で試す：** [解決方法を一つ保存して、あとから呼び出す](#30-秒で試す)。
- **設定を確認する：** インストール済みなら `instinct doctor` で、接続済みのツールと残りの設定を確認できます。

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

[English](README.md) | [简体中文](README.zh-CN.md) | **日本語**

対応ツール：Claude Code、Codex、Cursor、Copilot、Gemini CLI など（MCP 対応エージェントでも利用できます）。

<p align="center">
  <img src="docs/assets/readme/demo.gif" alt="Terminal demo: instinct starter --apply banks 40 tripwire lessons, instinct guard warns before rm -rf on an unset variable, then a lesson is banked, recalled, marked as a hit, and shown under Paid off in instinct eval." width="100%">
</p>

**インストール**

```sh
curl -fsSLO https://raw.githubusercontent.com/koscak-labs/instinct/main/install.sh
sh install.sh
```

次に Claude Code でプラグインを追加します。最初のコマンドから危険なシェルコマンドの前に警告し、保存したレッスン（lesson）を MCP で提供します。

```sh
claude plugin marketplace add koscak-labs/instinct
claude plugin install instinct@koscak-labs
```

Claude Code のセッション内では、同じ手順は `/plugin marketplace add koscak-labs/instinct` と `/plugin install instinct@koscak-labs` です。 Windows、Rust、他のエージェントについては [インストール](#install) を参照してください。

- **プロンプトあたり約 76 分の 1 のバイト数**。同じレッスンを CLAUDE.md に書いた場合との比較です。[Memory-file bench](bench/flat-file/README.md)
- **強制終了されたシェルが 1 日 8.4 回から 0.3 回に減少**。tripwire を使い、自分たちのマシンで 57 日間測定しました。[Field report](docs/field-report.md)
- **レッスンが 2,000 件ある状態でも、hook の応答は約 12 から 15 ms。** [PR #59](https://github.com/koscak-labs/instinct/pull/59)

⭐ エージェントに同じ指摘を繰り返させたくないなら、Star をお願いします。

### 保存したメモはどう使われる？

状況に合うメモがなければ、Instinct は何も返しません。提案が役に立ったかどうかは、ユーザーもエージェントも記録できます。何度も役に立たなかったメモは、提案されなくなります。Claude Code では、危険なコマンドを実行する前にプラグインが警告することもできます。

skill、MCP server、hooks、または `AGENTS.md` に数行足す方法で、Claude Code、Codex、Cursor、GitHub Copilot、Gemini CLI、OpenCode、そのほか 70 以上のエージェントに接続できます。オフラインで動作し、API キーは不要で、エンジンはサードパーティの依存を持ちません。

[![Install Instinct](docs/assets/readme/install.png)](#install)

**[CLAUDE.md を採点する](https://koscak-labs.github.io/instinct/playground/)** ことがブラウザ上でできます。貼り付けると、毎回のプロンプトに何トークン足されるかと、Instinct を使った場合に足される量を並べて確認できます。内容がページの外に出ることはありません。同じページで、WebAssembly にコンパイルした本物のエンジンが動いています。レッスンを保存し、間違いと 2 回記録して、静かになる様子を見てください。作ったものはリンクで共有できます。

## 30 秒で試す

まず上のビルド済みバイナリでインストールします（ビルドする場合は [インストール](#install) を参照）。次に、レッスンを保存し、それが当てはまる状況を書きます。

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

`instinct recall --q 'write a birthday toast for my sister'` のように無関係な質問をすると、何も出力されません。

次に、そのレッスンがどうなったかを記録します。hit は強度を上げ、miss は下げます。

```sh
instinct hit in-ux8hsjq --note 'offline run passed'
```

強度は 0.50 から 0.67 になります。hit のないレッスンは、miss が 2 回で沈黙します。このレッスンには hit が 1 回あるので 3 回かかり、その後は recall が返さなくなります。履歴はファイルに残ります。

終わったら `unset INSTINCT_STORE` を実行して、以降のコマンドが使い捨ての bank ではなく、本物の bank（`~/.local/share/instinct/bank.hxdb`）を使うようにします。

## エージェントに何を節約させるか

| | 測定したこと | 詳細 |
| --- | --- | --- |
| トークン | レッスンが 80 件あるとき、1 回の検索でプロンプトに約 301 バイト追加されます。同じレッスンを 1 つのメモリファイルとして貼ると 22,957 バイトで、約 76 倍です。 | [Memory-file bench](bench/flat-file/README.md) |
| 検索時間 | MCP server 経由のウォームな検索は、レッスン 10,000 件で 0.22 ms です。コールドな CLI 呼び出しは、100 件で約 5 ms です。 | [Storage measurements](docs/helix-showcase.md) |
| 聞き直し | レッスンがある状態では、新しい Codex は 4 枚すべてのバッジを出力しました。bank が空のときは、手を止めてデスクのメモを聞いてきました。 | [Handoff test](bench/relay/README.md) |
| タスクあたりのコンテキスト | 初回利用の 6 タスクで、渡されたレッスンは合計 4,365 バイトでした。bank 全体を毎回含める場合は 13,776 バイトです。 | [First-use replies](bench/first-use/README.md) |

これらは 1 台のマシンで行った小規模なスクリプト化テストで、エージェントが何をしたかよりも、エージェントに何が届いたかを測っています。ある実行では、レッスンをエージェント向けに整えて渡すと、エンドツーエンドの応答がかえって遅くなりました（補助なしの 3.0 から 5.2 秒に対して 9.7 から 13.9 秒）。ご自分の作業で測ってください。[Transfer experiment](bench/README.md)

### 自分の数字を見る

検索のたびに、bank の隣の小さなファイルに 1 行ぶんのカウントが追加されます。渡したレッスンの数、バイト数、かかった時間です。質問やレッスンの内容は保存しません。`instinct stats` がそれを集計します。

```text
Savings, all recorded time:
  lookups served       50 (40 found a lesson, 10 found nothing)
  kept out of prompts  318,760 bytes versus pasting the whole bank each time, about 79.7k tokens (estimate, about 4 bytes per token)
  lookup time          1.0 ms median, 1.1 ms p95
  hits / misses        24 / 0 recorded on the bank
  lessons proven       8 (2+ hits, strength 0.6 or more)
```

`instinct stats --share` は、これを投稿できる 1 行にまとめます。`INSTINCT_METER=0` を設定すると、メーターを止められます。

## 危険なコマンドの前の Tripwire

Instinct は、エージェントが実行する直前に声をかけることもできます。`instinct guard` は pre-tool hook として動きます。エージェントがこれから実行しようとするコマンドが、保存済みのレッスンの対象であるとき、そのレッスンが警告としてエージェントに届きます。コマンドをブロックすることはなく、合うものがなければ何も言いません。

```sh
instinct bank --title 'pkill -f can kill your own shell' \
  --when 'Stopping a process with pkill -f and a pattern' \
  --found 'The pattern also matched the shell running the command, so the script died' \
  --how 'Find the exact PID with pgrep, then kill that PID' \
  --evidence 'Shell exited mid-script twice' \
  --tags 'tool_bash pkill;pkill pattern'
```

これで `pkill -f server` の前に、エージェントは「Instinct tripwire (advisory, nothing is blocked): a saved lesson fits this action」と、それに続くレッスンを読みます。`ls -la` や `kill 4242` の前には何も読みません。コマンドのレッスンには、`tool_` にツール名とコマンドを続けたタグ（たとえば `tool_bash pkill`）を付けてください。guard はそれで照合します。ツール名はタグを通じてしか効かないので、bash に触れているだけのレッスンが、すべてのシェルコマンドで発動することはありません。1 回のチェックは約 9 ms です。Claude Code では `instinct-autorecall` プラグインが tripwire を有効にし、Codex も同じ hook を使えます（[設定](docs/connect.md#tripwires)）。

空の bank は何も言えないので、hook は新しい bank を初めて見たときに 43 件のスターター tripwire を入れます（`INSTINCT_STARTER=0` で省略できます）。`instinct starter --apply` で手動でも同じことができます。エージェントの典型的な大事故（空の変数への `rm -rf`、`git push --force`、`git reset --hard`、`DROP TABLE`、`terraform destroy`、`curl | sh`）に対する tripwire で、それぞれ安全な代替手段が付いています。先に一覧を読みたいときは `--apply` を付けずに実行してください。

<a id="install"></a>

## インストール

### 1. `instinct` コマンドをインストールする

以下のどの方法もこのコマンドを呼ぶので、最初に入れてください。Linux と macOS では、スクリプトをダウンロードし、中身を読んでから実行してください。

```sh
curl -fsSLO https://raw.githubusercontent.com/koscak-labs/instinct/main/install.sh
sh install.sh
```

Windows の PowerShell では：

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/koscak-labs/instinct/main/install.ps1 -OutFile install.ps1; powershell -ExecutionPolicy Bypass -File .\install.ps1
```

スクリプトは最新リリースからお使いのシステム用のバイナリを取得し、そのリリースの `SHA256SUMS` で検証して、一致しなければインストールしません。

#### Rust で入れる

Rust 1.89 以降が必要です。GitHub のリリースタグからビルドします。crates.io は GitHub のリリースより遅れるため、`cargo install --locked instinct-cli` では古いバージョンが入ることがあります。

```sh
cargo install --locked --git https://github.com/koscak-labs/instinct --tag v0.3.12 instinct-cli
instinct demo
```

`instinct demo` は使い捨ての bank を使い、新しいエージェントが、見覚えのある依頼と無関係な依頼に対して何を受け取るかを見せます。

### 2. レッスンの置き場所を選ぶ

設定は不要です。何も設定しなければ、Instinct はユーザーごとに 1 つの bank を次の場所に作ります。

| システム | デフォルトの bank |
|---|---|
| Linux, macOS | `$XDG_DATA_HOME/instinct/bank.hxdb`, else `~/.local/share/instinct/bank.hxdb` |
| Windows | `%LOCALAPPDATA%\instinct\bank.hxdb` |

Instinct は、あなただけが読めるフォルダを作ります（Unix では mode 700）。マシン上のすべてのエージェントが同じ bank を共有するので、互いに学んだことが共有されます。bank を別の場所に置くには、エージェントを起動するシェルのプロファイルで `INSTINCT_STORE` にファイルパスを設定してください。デフォルトより優先されます。

### 3. エージェントを接続する

たいていのエージェントでは、1 つのコマンドで skill を追加できます。プロジェクトで実行し、一覧から使っているエージェントを選んでください。

```sh
npx skills add koscak-labs/instinct --skill instinct
```

skill は、いつレッスンを検索し、いつ保存するかをエージェントに伝えます。代わりに MCP、hooks、`AGENTS.md` のブロックを使う場合は、次のセクションを見てください。Claude Code では、すべてを一度にインストールすることもできます。シェルから：

```sh
claude plugin marketplace add koscak-labs/instinct
claude plugin install instinct@koscak-labs
```

Claude Code のセッション内では、`/plugin marketplace add koscak-labs/instinct`、続いて `/plugin install instinct@koscak-labs` です。

新しいセッションを始めてください。以前は間違えていたことをエージェントが正しくできたら、次にそのレッスンを保存するよう頼みます。

## Claude Code、Codex、Cursor、その他のエージェントに接続する

コマンドを実行できる、または MCP server と通信できるものなら、Instinct は動きます。エージェントが対応している方法のうち、最初のものを選んでください。

| 方法 | 対応するもの | 設定 |
| --- | --- | --- |
| Skill | [79 のエージェント](https://github.com/vercel-labs/skills/blob/main/docs/agents.md)。Claude Code、Codex、Cursor、GitHub Copilot、Gemini CLI、Windsurf、Cline、Roo Code、Kilo Code、Zed、Junie、Kiro、Goose、Amp、OpenCode、Warp を含む | `npx skills add koscak-labs/instinct --skill instinct` |
| MCP server | Claude Code、Codex、OpenCode、Copilot CLI、VS Code、Cursor、Gemini CLI、Qwen Code、Cline、Roo Code、Kilo Code、Continue、Zed、Junie、Kiro、Claude Desktop、Goose、Amp、Droid | stdio 経由の `instinct mcp`。[各エージェントの設定](docs/connect.md) |
| Prompt hook | Claude Code（テスト済み）。Codex、Gemini CLI、Qwen Code はドキュメント上で対応 | `instinct prompt` がプロンプトごとにレッスンを検索します。[設定](docs/connect.md) |
| Tool hook (tripwire) | Claude Code と Codex（payload でテスト済み） | `instinct guard` が、レッスンの対象であるコマンドの前に警告します。[設定](docs/connect.md#tripwires) |
| 指示ファイル | シェルを持つすべてのエージェント（Aider を含む） | [短いブロック](docs/connect.md#any-agent-with-a-shell-the-instructions-file)を `AGENTS.md` かエージェントのルールファイルに貼る |
| Claude Code plugin | Claude Code | `claude plugin marketplace add koscak-labs/instinct && claude plugin install instinct@koscak-labs`（セッション内では `/plugin marketplace add ...`、続いて `/plugin install ...`） |

skill 経由の方法では、エージェントの PATH に `instinct` が必要です。MCP server はエージェントに 4 つのツールを提供します。レッスンの保存、検索、hit または miss の記録、実績のあるレッスンの一覧です。Claude Code と Codex に手動で登録するには次のようにします。

```sh
claude mcp add --transport stdio --scope local instinct -- instinct mcp
codex mcp add instinct -- instinct mcp
```

Claude Code で自動検索するには、`instinct-autorecall@koscak-labs` をインストールするか、次の hook を `.claude/settings.local.json` に追加して Claude を起動してください（bank が別の場所にある場合だけ `INSTINCT_STORE` を設定します）。

```json
{"hooks":{"UserPromptSubmit":[{"hooks":[{"type":"command","command":"instinct prompt"}]}]}}
```

この hook はプロンプトと作業フォルダを読み、最大 1 件のレッスンを見つけて、セッションに追加します。同じセッションで同じレッスンを 2 回渡すことはありません。記録（`<store>.sessions`、ID と件数のみ）は 35 日後に削除されます。同じセッションであなたが再び書き込んだとき、前のレッスンにまだ判定がなければ、hook は 1 行を追加します。あなたのメッセージから結果がわかる場合に、`instinct hit ID` か `instinct miss ID` を記録するようエージェントに頼む内容です。あなたの返信が最良の証拠であり、この質問はもともと起きるはずのターンに相乗りするので、エージェントが余分にターンを使うことはなく、最後の回答はそのまま最後の回答です。質問はセッションにつき 1 回です。プロンプト hook のないハーネスでは、`instinct settle` が Stop hook として同じ質問をします（Codex は `--format codex`）。プラグインと CLI は、`INSTINCT_STORE` が未設定ならデフォルトの bank を使います。

**実際に起きたことからレッスンを判定する。** `instinct outcomes` は、`<store>.sessions` にある各配信を、そのセッションの Claude Code または Codex のトランスクリプトに結び付け、その後に何が起きたかを読みます。プロンプトのレッスンの後は次の 3 ユーザーターンを見ます（訂正があったか、レッスンがもたらした言葉にエージェントが従ったか）。tripwire の後は次の 8 回のツール呼び出しを見ます（警告された操作がまた失敗したか）。各配信は helped、misled、unused、unclear のいずれかに分類され、証拠の行が付きます。これはドライランで、`--apply` を付けると helped に hit、misled に miss を、配信ごとに 1 回だけ記録します。エージェント自身が記録した hit や miss の上に重ねることはありません。効果そのものを測るには `INSTINCT_EXPLORE=0.1` を設定します。すると hook はその割合のレッスンを渡さずに保留し（セッションとレッスンの安定したハッシュで選ぶので、同じセッションは常に同じ結果になります）、`outcomes` と `instinct eval` が、配信されたレッスンと保留されたレッスンの後の訂正や失敗を比較します。件数を添え、片側の観測が 30 件未満の間は、わかりやすい警告も出します。デフォルトではオフです。訂正のない期間は、レッスンが効いた証拠にはなりません。ラベルが示すのはトランスクリプトに書かれていることだけで、それ以上ではありません。

**すでにあるセッションから学ぶ。** `instinct mine` は Claude Code と Codex のトランスクリプトを読み、2 つのパターンを探します。あなたがエージェントを訂正し、その後のステップが通った、またはあなたが確認した場合。コマンドが失敗し、変更したコマンドが成功した場合です。モデルは使わず、データはマシンの外に出ません。キー、トークン、パスワードは伏せ字になり、環境変数のダンプと使い捨てスクリプトは飛ばされ、認証情報やアクセス権に触れる範囲（`authorized_keys`、`~/.ssh`、`.env`、`sshpass`、sudoers、`chmod 777`）は決して採掘されません。デフォルトはドライランで、確度の高い上位 10 件の候補を表示し（`--limit`）、`--apply` で `source: mined` として bank に入ります。これらは hit を得るまで静かなままです。採掘が見つけるのは候補です。何を bank に入れるかはあなたが決めます。

**Spells。** Claude Code プラグインは、1 語のコマンドを 5 つ追加します。`/instinct:learn` は、いま効いた修正を保存します。`/instinct:recall` は、いま当てはまるものを表示します。`/instinct:grade` は、このリポジトリのメモリファイルを採点します。`/instinct:stats` は、Instinct が節約したものを表示します。`/instinct:wrong` は、直前のレッスンを miss にします。Codex と Gemini CLI 向けの同じ spell は [docs/spells.md](docs/spells.md) にあります。

**2 つのエージェント、1 つのプロジェクト。** エージェントが同じプロジェクトの別々のフォルダで作業するなら、`--project lantern-studio` を付けてレッスンを保存し、hook を `instinct prompt --project lantern-studio` に設定します。`--project` がないと、hook はセッションの作業フォルダを使います。プロジェクトなしで保存したレッスンは、同じファイルを使うすべてのプロジェクトに現れます。

**2 台のマシン。** ノート PC とビルドサーバーは、同じワークフローを共有しつつ、異なるパスを使えます。ノート PC で `INSTINCT_MACHINE=laptop` を設定し、マシン固有のレッスンを `--applicability-machine laptop` を付けて保存します。それらのレッスンは、そのマシンでだけ表示されます。[Two-machine example](skills/instinct/references/architecture.md#machine-specific-experience)

**共有する相手。** bank に書き込める人は誰でも、あなたのエージェントに伝わる内容を変えられます。bank を共有するのは、信頼できるエージェントと人の間だけにして、それ以外の人には別のファイルを使ってもらってください。

## Instinct と CLAUDE.md、AGENTS.md の違い

公開されているメモリファイル 2,500 件を測定したところ、中央値でプロンプトごとに約 784 トークン、`CLAUDE.md` の中央値では約 1,043 トークンが加わっていました（[census](bench/memory-file-census/README.md)）。ルールが数個なら、`CLAUDE.md` か `AGENTS.md` に書いてそこでやめてかまいません。[Claude to Codex handoff test](bench/relay/README.md) では、レッスンをプロンプトに直接貼っても Instinct と同じようにうまくいきました。自分のファイルの大きさがわからないときは、`instinct audit CLAUDE.md` を実行するか、[ブラウザで採点](https://koscak-labs.github.io/instinct/playground/)してください。リストが大きくなったら、`instinct import CLAUDE.md --apply` で各ルールをレッスンに変換できます。

Instinct が効いてくるのは、リストが増えたときと、レッスンが成り立たなくなったときです。80 件の開発者向けレッスンを、1 つのメモリファイルと 1 つの Instinct bank に入れ、60 問を尋ねました。そのうち 40 問には対応するレッスンがあり、20 問は無関係です。

| | メモリファイル | Instinct (`--k 1`) |
| --- | ---: | ---: |
| 質問ごとに追加されるテキスト、全 60 問 | 22,957 バイト | 280 バイト |
| 追加された誤ったレッスン、対応する 40 問 | 1 問あたり 79 件 | 合計 0 件 |
| 無関係なのにレッスンが付いた質問 | 20 問中 20 問 | 20 問中 1 問 |
| 正しいレッスンが 1 位 | ファイル内、順位なし | 40 問中 36 問 |
| miss を 3 回記録した後のレッスン | ファイルに残る | 返されなくなる |

メモリファイルは、含んでいるレッスンを取りこぼしません。Instinct は 40 問中 4 問を取りこぼし、そのすべてがレッスンとは言い回しの違う質問でした。どちらのバージョンもモデルは読んでいないので、これはプロンプトに届く内容を測ったもので、エージェントがそれをどう使うかを測ったものではありません。[Lessons, questions and every result](bench/flat-file/README.md) · `cargo run --release --locked --offline --example flatfile`

## recall の仕組み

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

各ステップ、定数、測定値は [How Instinct works](docs/architecture.md) にあります。

レッスンは 5 つの部分からなります。いつ当てはまるか（`--when`）、何がわかったか（`--found`）、方法（`--how`）、証拠（`--evidence`）、そして任意の、いつ見直すべきかのメモ（`--reconsider`）です。

検索は単語で照合します。Instinct は BM25 でレッスンを順位付けし、質問がレッスンのタイトル、`when` 行、またはタグのいずれかと、4 文字以上の単語を 2 つ共有するときにだけ、1 件を返します。`--tags` なしで bank に入れると、タイトルからタグのフレーズが 1 つ作られます。一般的な語尾は畳み込まれるので、"tests"、"testing"、"tested" はどれも "test" に、"updated" は "update" に一致します。不規則な活用（wrote、written）は一致しません。また、言い回しが大きく違う質問は、合うはずのレッスンを逃すことがあります。あとで質問に使いそうな言葉で `when` 行を書いてください。意味による照合も使うには、[Ollama](https://ollama.com) を動かして `INSTINCT_OLLAMA=host:port` と `INSTINCT_EMBED_MODEL` を設定します。それ以前に保存したレッスンには、`instinct reembed` を実行すると embedding が付きます。

レッスンを検索しても、そのスコアは変わりません。変えるのは hit と miss だけです。強度は (hits + 1) / (hits + misses + 2) なので、新しいレッスンは 0.50 から始まります。miss が重なるとレッスンは沈黙し、`instinct instincts` は hit が 2 回以上で強度が 0.6 以上のものを一覧にします。recall はそれらのレッスンに `proven in use` と付け、reconsider の条件が当てはまらない限り、元の証拠を確かめ直さずに従うようエージェントに伝えます。`instinct decide` は同じ内容を `"proven": true` として返します。レッスンを quarantine にすると、証拠を残したまま撤回できます。`instinct retract` は、誤って記録した hit や miss を取り消します。

保存、hit、miss、取り消し、quarantine はすべて、チェックサム付きのイベントとして、1 つのローカルな `.hxdb` ファイルに書かれます。ストレージのコードは Koščák Labs 独自の言語である Helix で書かれ、`src/` にあるプレーンな Rust にコンパイルされているので、`cargo install` 以外に必要なものはありません。別のエージェントがファイルに書き込むと、次の検索でインデックスが再構築されます。[Storage, permissions and recovery](skills/instinct/references/architecture.md)

## コマンド

`instinct bank` はレッスンを保存し、`instinct recall` は状況に合うレッスンを表示し、`instinct hit ID` と `instinct miss ID` はレッスンがどうなったかを記録します。ほかに `decide`、`retract`、`review`、`instincts`、`default`、`dream`、`prompt`、`guard`、`mcp`、`audit`、`import`、`migrate`、`stats`、`eval`、`outcomes`、`mine`、`export` があります。各コマンドの詳しい説明とオプションは、英語版の [Commands](README.md#commands) を参照してください。

値がダッシュ 2 つで始まる場合は、等号でつないでください。`--found='--line: color-mix(...)'`

## 自分のコードから使う

ホストプログラムやエージェントフレームワークは、モデルを呼ぶ前にレッスンを求め、データとして渡せます。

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

各一致には、方法、観察された結果、証拠の状態、これまでの hit と miss、見直しの条件が含まれます。リストが空なら、モデルが自力で考えます。判断するのはあくまでエージェントで、そのあと学んだことを保存するか、hit や miss を記録します。

## テストしたこと

| テスト | 結果 | 詳細 |
| --- | --- | --- |
| Claude to Codex | 架空のバッジ印刷タスクで、Claude はどの席にバッジを出すか、誰の名前を印刷するかというルールを保存しました。新しい Codex が MCP 経由でそれを呼び出し、4 枚すべてのバッジを出力しました。レッスンをプロンプトに貼った場合も 4 枚でした。bank が空のときは、Codex はデスクのメモを聞いてきました。 | [Inputs, controls and outputs](bench/relay) |
| 初回利用 | Claude は架空のチャットから 3 つのレッスンを抜き出しました。新しい Codex はそのうち 1 つを使い、Tess の形式でクライアント向けの更新を、聞き直さずに書きました。Claude も同じ形式を使いましたが、彼女が望んでいない要約を付け足しました。編集タスクでは、どちらのツールも助けなしで正しくできました。 | [All 36 replies](bench/first-use/README.md) |
| 常設の指示 | 価格設定のタスクで、承認された編集を 1 回見ただけのアシスタントは、どのフィールドを変更してよいかを尋ねました。編集者の常設の指示を渡すと、許可されたフィールドだけを変更し、あとから出た上書きにも従いました。 | [Cases and misses](bench/standing/README.md) |
| 日常の利用 | エンジニアリングのバックテスト、日常のリプレイ、利用監査のいずれにも、誤ったレッスンを返した検索や、Instinct が差を生まなかったタスクが含まれています。 | [Backtest](bench/backtest/README.md) · [Replay](bench/everyday/README.md) · [Audit](bench/usage.md) |
| 57 日間の日常利用 | 非公開のプロトタイプが、私たちのメインのワークステーションで 57 日間動きました。tripwire により、強制終了されたシェルは 1 日 8.4 回から 0.3 回に減りました。一致のしきい値を上げると、レッスンごとの質は上がりましたが、ほとんど配信されなくなり、何かが促さない限りフィードバックも途絶えました。この 2 点が `instinct eval` と、セッションごとに 1 回の判定の質問を形作りました。 | [Field report](docs/field-report.md) |

[![The Claude to Codex handoff produced four correct badges, including two guests named Jules.](docs/assets/readme/handoff.jpg)](https://koscak.ai/instinct/replay/#proof)

[transfer experiment](bench/README.md) には、発見時のプロンプト、保存したレッスン、新しいタスク、比較条件、所要時間があります。ほかの例は [use cases](docs/use-cases.md) にあります。

## FAQ

**自分のエージェントで使えますか？** シェルコマンドを実行できるか、MCP server に接続できるエージェントなら使えます。各エージェントの設定と、私たち自身がテストしたものについては、英語版の [FAQ](README.md#faq) と [docs/connect.md](docs/connect.md) を参照してください。

**トークンは節約できますか？** メモリファイルを毎回のプロンプトに貼る場合と比べれば、節約できます。レッスンが 80 件のとき、検索 1 回で追加されるのは約 301 バイトで、ファイルでは 22,957 バイトです。そのほかの質問（CLAUDE.md や AGENTS.md との違い、速度、プライバシー、bank の共有、レッスンが間違っていたら）は、英語版の [FAQ](README.md#faq) を参照してください。

## コントリビュート

ほかのエージェントにも覚えさせたいレッスンがありますか？[issue として共有](https://github.com/koscak-labs/instinct/issues/new?template=share-lesson.yml)するか、[playground](https://koscak-labs.github.io/instinct/playground/) で作ってリンクを投稿してください。[community bank](https://github.com/koscak-labs/instinct/pull/16) はレビュー用に公開されています。よいレッスンには、誰もが思い当たる状況、最初の一手、証拠、例外があります。

[docs/connect.md](docs/connect.md) に載っていないエージェントやハーネスで Instinct を動かせましたか？次の人がコピーできるよう、[設定を投稿](https://github.com/koscak-labs/instinct/issues/new?template=connect-agent.yml)してください。質問や紹介は [Discussions](https://github.com/koscak-labs/instinct/discussions) へどうぞ。

エンジンの開発に参加するには、[CONTRIBUTING.md](CONTRIBUTING.md) を読み、`cargo test --locked --offline` でオフラインテストを実行してください。任意のモデルベンチマークには、認証済みのモデル CLI、jq、mktemp、GNU timeout が必要です。

## アンインストール

Claude Code では `/plugin uninstall instinct@koscak-labs` を実行します（`instinct-autorecall@koscak-labs` を追加していた場合はそれも）。ほかの環境では、skill フォルダと、MCP server または hook のエントリを削除します。バイナリは `cargo uninstall instinct-cli` で削除します。bank ファイルを削除するのは、履歴を消したいときだけにしてください。

作者は Filip Koščák ([@philphauler](https://github.com/philphauler))、Koščák Labs。ライセンスは [Apache-2.0](LICENSE)。[Notice](NOTICE)
