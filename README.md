# Fedibench

Fedibench is a native macOS social media workbench written in Rust with GPUI. It embeds Fedibelt v0.2.0 directly through `fedibelt-sdk` and defaults to the deterministic offline demo.

## Run

The Fedibelt checkout must be next to this repository (`../fedibelt`). A Rust toolchain and Xcode including its Metal Toolchain are required to build on macOS.

```sh
cargo run --release
```

To create an ad-hoc signed macOS app bundle:

```sh
./scripts/bundle.sh
open target/Fedibench.app
```

The three-column interface supports combined and account-specific feeds, individually collapsing the menu and inspector, dragging the column dividers, dark and light appearance, and responsive compact navigation. The timeline uses GPUI's variable-height virtualized `ListState` with incremental SDK pages. Demo posts and actions remain in memory and use synthetic accounts. Layout preferences are stored in `~/Library/Application Support/Fedibench/preferences.json`.

| Shortcut | Action |
| --- | --- |
| Command-F | Search |
| Command-N | Compose |
| Command-R | Refresh |
| Up / Down | Select timeline posts |
| Tab / Shift-Tab | Move focus |
| Command-C | Copy selected post text or input selection |
| Escape | Dismiss composer and context actions |
| Command-Q | Quit |

## Live sources

Fedibench can open a live SDK client using a JSON array of Fedibelt `Source` objects. See `../fedibelt/docs/sources.example.json` for the format.

```sh
./target/release/fedibench --live /path/to/sources.json
```

The SDK uses a local database in `~/Library/Application Support/Fedibench/accounts.db` and its default OS credential store. In Settings, configured Mastodon, Pixelfed and Misskey sources can begin browser-based authorization and receive a validated callback on an ephemeral loopback port.

For AT Protocol app passwords, Lemmy passwords, Nostr key import and existing access tokens, the terminal onboarding command prompts without echoing input, hands credentials to the SDK, then launches the workbench. Substitute a configured source identifier.

```sh
./target/release/fedibench --live /path/to/sources.json --authenticate source-id
```

Credentials should never be placed in the sources file or command-line arguments. Live integration has been compiled but has not been exercised with real credentials.

## Development and verification

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release
```

The `FEDIBENCH_WINDOW_WIDTH`, `FEDIBENCH_WINDOW_HEIGHT` and `FEDIBENCH_DEMO_LATENCY_MS` environment variables can reproduce narrow layouts and loading states. `FEDIBENCH_PROFILE=1` logs timeline operation elapsed time without post content or account credentials.

Actual native release screenshots are in [`screenshots/`](screenshots/). They include the 1280 × 800 logical-pixel main content area, dark theme, selected post, media retrieval and partial failures, composer, content warning, loading, and a 760 × 700 narrow content area. macOS window chrome is included in the captures.

## Current limitations

- Fedibelt demo image payloads are deliberately synthetic test bytes. They are retrieved through the SDK and shown with a preview-unavailable state when decoding fails. Real image decoding is bounded, and video/audio playback is unavailable.
- The composer and search field implement native text input, selection, clipboard and IME handling in a single-line editor. Multiline composing and attachment uploads require further UI work.
- Notification results currently display associated posts. Additional notification kinds and full notification pagination remain unfinished.
- Fedibelt 0.2.0 has no mute, block or report capability. The interface identifies those operations as unavailable. Realtime updates depend on events emitted by the SDK, with explicit refresh available.
- Full accessibility semantics and independently measured frame pacing remain unfinished. Keyboard actions and visible focus styles are available.

The project uses GPUI for native rendering, Tokio for SDK operations and serde for preferences. The input component adapts the Apache-2.0-licensed GPUI text-input example.

### Measured demo run

On this development Mac, the optimized application loaded the first combined page in 1,304 ms, including deterministic SDK latency and seeding three synthetic posts. Refresh completed in 938 ms. The process sampled approximately 42–100 MiB resident memory, depending on activity. The release executable was about 22 MiB. These are spot measurements from the native application and do not establish a scrolling frame-rate benchmark.

The native UI was exercised for source switching, scrolling and pagination, refresh, theme changes, column dragging, content warnings, post text selection, demo publishing, media retrieval and failure handling, and local post actions. The client was closed and reopened using the standard quit shortcut. The four requested Cargo checks passed, including three regression tests.
