# Undead Horizon

A zombie survival game that runs in your browser. It's written in Rust, compiled to WebAssembly, and works on a phone.

**[Play it](https://cpoooo.github.io/undead-horizon/)** (no account needed: press Play)

![Wave 4 of an Infinite run: a triple kill, two blades circling the player, and more zombies closing in](docs/images/infinite.jpg)

You fight off waves, level up, and pick one of three powers each time until the build gets ridiculous. A boss shows up every five waves.

| Pick a power | Defend a crystal |
| --- | --- |
| ![The level-up screen with three powers to choose from](docs/images/level-up.jpg) | ![Siege mode: a crystal in a walled room, with traps the player has placed](docs/images/siege.jpg) |

## Ways to play

- **Infinite:** endless waves in a world that never ends.
- **Campaign:** five chapters, each with a story and its own boss.
- **Outbreak:** rounds in a closed map, with doors to buy, windows to board up and a mystery box.
- **Siege:** build defenses between waves and keep the crystal alive.
- **Home Base:** a place to walk around, shop and test guns.

There are 21 powers, 8 evolved versions of them, 8 guns, 4 characters and 15 kinds of enemy. With an account you can also play with friends and get on the leaderboard.

<img src="docs/images/phone.jpg" width="480" alt="Two phone screens: choosing a power, and playing with the touch buttons">

## Controls

On a phone, drag on the left side to move and use the buttons on the right.

| Key | What it does |
| --- | --- |
| `W` `A` `S` `D` or arrows | Move |
| Mouse | Aim. It fires by itself when zombies are close |
| `Space` or `Shift` | Dash |
| `Q` | Your character's ability |
| `R` | Ultimate, once it's charged |
| `E` | Open, buy, talk |
| `1` `2` `3` | Pick a power |
| `F` | Auto-aim |
| `Esc` or `P` | Pause |

## Under the hood

- **The game runs at a fixed 120 steps a second,** whatever your screen does, and drawing is smoothed between steps. ([`src/game.rs`](src/game.rs))
- **The world is made from a hash,** so it goes on forever without being stored. ([`src/world.rs`](src/world.rs))
- **There isn't a single audio file.** Every sound and all the music is synthesized while you play. ([`src/audio.rs`](src/audio.rs))
- **Co-op goes straight from player to player** over WebRTC. The host owns the zombies, every player owns their own character, and another player takes over if the host leaves. ([`src/coop.rs`](src/coop.rs))
- **Accounts, saves and the leaderboard** are a small API on Neon, with Hono and Postgres. ([`server/`](server))

I built this with Claude Code. The notes we work from, with a full map of the code, are in [`CLAUDE.md`](CLAUDE.md).

## Run it yourself

You need [Rust](https://rustup.rs).

```bash
git clone https://github.com/CPoooo/undead-horizon.git
cd undead-horizon
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.21.14 --locked
trunk serve --release
```

It opens at http://127.0.0.1:8080. Keep that Trunk version: a newer one breaks the sign-in code.

`cargo test --release` runs the tests of the game's rules, without a browser.
