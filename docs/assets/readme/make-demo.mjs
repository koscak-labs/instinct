// Records the README demo GIF from real `instinct` runs.
// usage: node docs/assets/readme/make-demo.mjs /path/to/instinct WORKDIR
// Needs node 22+, ffmpeg, and ~/.claude/tools/see-page.mjs. Writes docs/assets/readme/demo.gif.
// Every command below runs for real against a throwaway store. The page only draws the captured text.
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [bin, work] = process.argv.slice(2).map((p) => resolve(p));
if (!bin || !work) throw new Error("usage: node make-demo.mjs INSTINCT_BIN WORKDIR");
const here = dirname(fileURLToPath(import.meta.url));
const seePage = join(process.env.HOME, ".claude/tools/see-page.mjs");
rmSync(work, { recursive: true, force: true });
mkdirSync(work, { recursive: true });
const env = { ...process.env, INSTINCT_STORE: join(work, "bank.hxdb"), NO_COLOR: "1" };

const run = (args, input) => {
  const r = spawnSync(bin, args, { env, input, encoding: "utf8" });
  return (r.stdout + r.stderr).replace(/\n+$/, "").split("\n");
};
const payload = '{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"rm -rf \\"$BUILD_DIR\\"/*"}}';
const question = "the test suite keeps failing on CI";

// scene = { cmd: [display lines], out: [output lines], next?: a second command in the same scene }
const scenes = [];
scenes.push({ cmd: ["instinct starter --apply"], out: run(["starter", "--apply"]) });
scenes.push({ cmd: [`echo '${payload}' | \\`, "  instinct guard --format text"], out: run(["guard", "--format", "text"], payload) });
const bankOut = run(["bank", "--title", "Run the tests offline", "--when", "Running the test suite in this repo",
  "--found", "Tests fail when cargo tries to reach crates.io from the CI runner",
  "--how", "Run cargo test --locked --offline", "--evidence", "CI failed twice online and passed offline"]);
const recallOut = run(["recall", "--q", question, "--k", "1"]);
const id = recallOut[0].match(/^\[(in-[a-z0-9]+)\]/)[1];
scenes.push({
  cmd: ["instinct bank --title 'Run the tests offline' \\", "  --when 'Running the test suite in this repo' \\", "  --found 'Tests fail when cargo tries to reach crates.io' \\", "  --how 'Run cargo test --locked --offline' \\", "  --evidence 'CI failed twice online and passed offline'"],
  out: [bankOut[0].replace(/ \(new lesson.*/, "")],
  next: { cmd: [`instinct recall --q '${question}' --k 1`], out: recallOut.slice(0, 5) },
});
const hitOut = run(["hit", id, "--note", "offline run passed"]);
const evalOut = run(["eval", "--since", "all"]).slice(0, 7);
scenes.push({ cmd: [`instinct hit ${id} --note 'offline run passed'`], out: hitOut, next: { cmd: ["instinct eval --since all | head -7"], out: evalOut } });

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const colour = (l) => {
  if (/^banked \d+ as source/.test(l)) return `<b class=g>${esc(l)}</b>`;
  if (/^Instinct tripwire/.test(l)) return `<b class=a>${esc(l)}</b>`;
  if (/^Paid off/.test(l)) return `<b class=g>${esc(l)}</b>`;
  if (/^hit recorded|^banked in-/.test(l)) return `<span class=g>${esc(l)}</span>`;
  return esc(l);
};
const page = (cmdLines, outLines) => {
  const cmd = cmdLines.map((l, i) => (i === 0 ? `<span class=p>$ </span>` : "") + esc(l)).join("\n");
  const out = outLines.map((l) => `<div class=o>${colour(l)}</div>`).join("");
  return `<!doctype html><meta charset=utf-8><style>
*{box-sizing:border-box}html,body{margin:0;background:#0b0e0a}
body{width:1280px;height:600px;overflow:hidden;font:25px/35px "DejaVu Sans Mono","Noto Sans Mono",monospace;font-variant-ligatures:none;font-feature-settings:"liga" 0,"calt" 0;color:#e6e9e1}
.bar{height:44px;background:#151a12;border-bottom:2px solid #76b900;display:flex;align-items:center;padding:0 22px;color:#9aa293;font-size:20px;letter-spacing:.04em}
.bar i{width:13px;height:13px;border-radius:50%;background:#3a4234;margin-right:9px;display:inline-block}
.t{padding:14px 28px;height:556px}
.c{white-space:pre-wrap;overflow-wrap:anywhere}.o{white-space:pre;overflow:hidden;text-overflow:ellipsis}
.p,.g{color:#76b900}.a{color:#f2b134}</style>
<div class=bar><i></i><i></i><i></i>instinct</div><div class=t><div class=c>${cmd}${outLines.length ? "" : "<span class=p>_</span>"}</div>${out}</div>`;
};

const frames = []; // [cmd lines, output lines, seconds]
const add = (cmd, out, s) => frames.push([cmd, out, s]);
for (const sc of scenes) {
  add(sc.cmd, [], 1.0);
  // long output: the terminal scrolls, so keep the last 15 lines
  if (sc.out.length > 8) add(sc.cmd, sc.out.slice(0, Math.ceil(sc.out.length / 3)).slice(-12), 0.6);
  add(sc.cmd, sc.out.slice(-12), sc.next ? 1.2 : 3.4);
  if (sc.next) {
    add(sc.next.cmd, [], 0.9);
    add(sc.next.cmd, sc.next.out, 3.6);
  }
}
const list = [];
frames.forEach(([cmd, out, s], i) => {
  const f = join(work, `f${String(i).padStart(2, "0")}`);
  writeFileSync(f + ".html", page(cmd, out));
  execFileSync("node", [seePage, "--url", "file://" + f + ".html", "--size", "1280x600", "--wait", "0.3", "--shot", f + ".png"], { stdio: "ignore" });
  list.push(`file '${f}.png'\nduration ${s}`);
});
list.push(`file '${join(work, `f${String(frames.length - 1).padStart(2, "0")}`)}.png'`);
writeFileSync(join(work, "list.txt"), list.join("\n"));
const total = frames.reduce((a, f) => a + f[2], 0);
execFileSync("ffmpeg", ["-v", "error", "-y", "-f", "concat", "-safe", "0", "-i", join(work, "list.txt"),
  "-vf", "fps=10,scale=1000:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=48:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle",
  join(here, "demo.gif")]);
console.log("frames", frames.length, "seconds", total.toFixed(1));
