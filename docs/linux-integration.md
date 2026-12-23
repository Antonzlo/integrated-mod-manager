# linux-integration branch

Test branch of the fork, based on `main` of `jpbhatt21/integrated-mod-manager` (`6151048`). It collects open pull requests and new fixes so they can be tested together. It is not meant to be merged as a whole: each part should go upstream as its own pull request.

State on 2026-12-23, version 4.2.2. Test builds: `linux-test-28`, `windows-test-11`.

## Upstream pull requests in this branch

All of them are still open upstream and should be merged there. Once one is merged, its commits here become redundant.

| PR | Author | What | Note |
|---|---|---|---|
| #35 | AndreAledia | Sort button text, A-Z and Z-A sorting | merged as is |
| #39 | Antonzlo | Accessible dialog titles | merged as is |
| #40 | Antonzlo | AppImage crash on current Mesa | same patch, here as `6fa5e88` |
| #41 | Mylaur5 | `d3dx_user.ini` path on Linux | same patches, here as `b7d082d` and `70b9dd2`. The PR targets the outdated `linux` branch, it should target `main` |
| #42 | Mylaur5 | Cut-off rows in the download popover | merged as is |
| #43 | Mylaur5 | Hotkeys without a default in the config dialog | merged as is |
| #44 | Mylaur5 | Sort by install and update date, remember the choice | merged as is |
| #51 | Wolfkid200444 | Language flags, Wine `Z:` paths | adapted in `b2107b8`, original author kept. Its `main.rs` change is left out, see `0822d86`. The PR targets the outdated `linux` branch and conflicts with `main` |

## Upstream pull requests not in this branch

| PR | What | Why |
|---|---|---|
| #31 | In-game preview capture | Windows only, targets the `nos` branch |
| #48 | Concurrent downloads for one mod | Cleaning before extraction can delete the other archives in a shared folder |
| #49 | Defer UAC | Symlinks on Windows need admin rights or Developer Mode, needs a Windows test |
| #50 | Login for restricted previews | The status does not check the login, and downloads do not get the cookies |

## Pull request #1 in the fork (Mylaur5, targets `linux-support`)

Partly taken by cherry-pick, author kept. Do not merge it here, it conflicts in `main.rs`.

| Original | Here | What |
|---|---|---|
| `13e11a3` | `9f28b3c` | Bundled Genshin weapon icons |
| `b33767d` | `a8d20d0` | No duplicate cards in Online |
| `89c3453` | `83aa3ee` | Mod picture does not shrink when About is open |
| `aa56dd3` | `a929f53` | A missing mod link counts as disabled |
| `6630194` | `0db9374` | Exact state after toggling a mod |
| `9cf148b` | `ca0efef` | Only the NVIDIA explicit sync part |

Already here in another form: `4795b39`, `6032fe3` (#41), `a0ab0ab` (#42), `ba03f8d` (same bug as `992079a`), `55a6003` (same bug as `8056521`), `e560c71` and the rest of `9cf148b` (GPU rendering is already on). Not taken: `308f242`, `4e4d6d7`, `a910ce3` (build only).

These six changes are not in an upstream pull request yet. They are in 4.2.2, but not in `linux-test-28` or `windows-test-11`.

## New changes without an upstream pull request

Suggested split. Keep the order inside a group.

| Group | Commits |
|---|---|
| Settings reset on a slow start (important) | `992079a` |
| Failed installs (important) | `b05b6a0`, `d4033e7` |
| WebKitGTK rendering and recovery | `0822d86`, `2954604` |
| Linux hot reload titles, start button, build hash | `3962ad0`, `b612ed9`, `8bb4ff9` |
| Blur setting | `3437790`, `91b1026`, `29bbf95`, `8056521`, `2d08f6e`, `bff5154`, `552f503`, `ac535be` |
| Scrolling and Online speed | `5a60485`, `815c75d`, `b766cc7`, `076cf38` |
| Flashing and animations | `a2217fc`, `a30b458`, `72e3754` |
| CI | `37363c3`, `2268038`, `2f411ea`, `f92ec50`, `b008044`, `be018ac` |

- `552f503` hides NSFW previews when blur is off. Never take or keep `2d08f6e` without it.
- Do not send the version bumps (`506a34f` and the one to 4.2.2) upstream. They also clear the update signatures in `latest.json`.

## Open questions

- The WebKit page process died once when switching between the game and IMM. The cause is unknown, `2954604` only reloads the page.
- GPU rendering was tested only on one NVIDIA card (RTX 3070, KDE Wayland).
- The shared UI changes and the portable build have not been tested on Windows.
- Wine `Z:` paths were checked only with a script.
- The mod reload key is fixed to F10, which Endfield also uses for a menu. A setting would have to change `d3dx.ini` and `Core/EFMI/KeyBindings.ini` too.

To see every commit that is not upstream: `git log --no-merges upstream/main..linux-integration`
