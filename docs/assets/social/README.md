# Launch assets

Social card, demo clip and GIF for Instinct. Every file here is generated. Edit the sources and run the build.

| File | Size | What it is |
| --- | --- | --- |
| `instinct-card.png` | 1280 x 640, 74 KB | Social card for X, Reddit and GitHub. |
| `instinct-card-og.png` | 1200 x 630, 73 KB | The same card at the Open Graph size, for `og:image`. |
| `grade-demo.mp4` | 1280 x 720, 18.5 s, 442 KB | H.264, yuv420p, 25 fps, no audio. Captions are burned in for sound-off viewing. |
| `grade-demo.gif` | 800 x 450, 18.5 s, 1.3 MB | The same clip at 10 fps and 96 colours, for READMEs and Reddit. |

## Sources

| File | Role |
| --- | --- |
| `instinct-card.html` | Static source for both cards. `?og` renders the 1200 x 630 variant. |
| `end-card.html` | Last frame of the clip: the playground URL and the `npx` command. |
| `demo-claude.md` | The memory file pasted in the clip. A made-up 14,006-byte CLAUDE.md for a billing service, 117 rules in 19 sections. |
| `make-frames.mjs` | Drives the real playground and screenshots the four playground frames. Burns each caption in as a bar in the page's own font. |
| `build.sh` | Builds everything. |

## Where the numbers come from

All numbers are what the playground at `docs/playground/` prints for `demo-claude.md`. Nothing is typed in by hand.

- 14,006 bytes, about 3,502 tokens added to every prompt, grade D.
- With Instinct: about 501 bytes (126 tokens) per question. That is the full lesson an agent receives, top 1, averaged over 40 lookups in the rules' own words and 5 unrelated questions. 5 of 5 unrelated questions got nothing.
- Tokens are bytes divided by 4, rounded up. The card says `~3,500` and `~126`.
- "70+ agents" is the README's own claim ("more than 70 other agents").

If the playground's measure changes, run the build again and update the card text to match what the clip shows.

## How they were made

1. `build.sh` serves `docs/` on a throwaway local port.
2. It screenshots both cards from `instinct-card.html` with `see-page.mjs` at the exact sizes above.
3. `make-frames.mjs` opens `/playground/`, pastes `demo-claude.md`, clicks Grade it, and captures four 1280 x 720 frames: the empty box, the pasted file, the D card, and the "With Instinct" rows. It then captures `end-card.html`.
4. ffmpeg holds each still for 3.5 to 4.5 s with 0.5 s crossfades and encodes H.264.
5. ffmpeg turns the clip into the GIF with a generated palette.

## Regenerate

```sh
sh docs/assets/social/build.sh
```

Needs node 22 or later, ffmpeg, python3 (only as a throwaway static server), and `~/.claude/tools/see-page.mjs`, a small headless-Chrome screenshot tool that is not part of this repository. Any tool that loads a URL at a fixed viewport and saves a PNG can replace it. Set `PORT=NNNN` if 8770 is taken.

The card and end card use the Inter and JetBrains Mono files in `docs/assets/family/fonts/`. The accent is `#76b900`.
