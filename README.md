<p align="center"><img src="src/mark.svg" width="84" alt="Saut waveform"></p>

# saut.

**Sound for the soul.** Listen to Quran recitations, vocal nasheeds and spiritual audio in a desktop player built with Rust and Tauri.

[Build Saut](#build-saut) · [Recording credits](SOURCES.md) · [Report a problem](https://github.com/Ntureyc/saut/issues)

![Saut Home with the Quran library and playback controls](preview.png)

## Start listening

- Open **Reciters** and choose a reading. Each entry shows its recitation style and chapter coverage. Search by name or style. The default reading covers all 114 surahs.
- Open **Quran** and select a chapter. Select a timed ayah to seek to it. Select the title in the player to reopen the reader. Where the provider has no timings, Saut requests the appropriate text edition without fabricating timestamps.
- Use the bookmark control to save your place. Open a recording’s **Options** to queue it next, add it to a playlist, see credits or keep an eligible copy offline.
- **Listening settings** includes speed, sleep timer and the quality tiers available for the current recording. Some streams only offer original quality. Live radio has no seek bar or download.
- **Offline → Import audio** copies selected audio into your private app folder. You can also import directly into a category. Choose files you have permission to use. Removing a copy leaves the original in place.

The app also includes Radio adhkar, al-Tabari tafsir lessons, a selection of Read Alfurqan podcast episodes and individually credited vocal recordings. There is no account requirement, advertising SDK or playback analytics.

<details><summary>Reader and Arabic interface</summary>

![Synchronized highlighting in Al-Fatihah](reader.png)

![Saut in Arabic, with RTL navigation and dark theme](arabic.png)

</details>

## Controls and data

English, Arabic and Bengali are available in the header. Content titles and names may stay in their source language. Press **Ctrl + F** for search, **Space** for play or pause and **← / →** to seek 10 seconds outside input controls. The player supports OS media controls when available in the system webview. Playback continues while minimized. Closing the window exits Saut.

Saut uses the separate application identity `com.ntureyc.saut`. Existing desktop installations, files and their preferences are left in place. Installing Saut does not silently upload, delete, classify or migrate an older library. Import selected personal recordings explicitly. Previous playlists and settings stay in their original application.

Favorites, playlist names, positions, bookmarks, audio settings and recent activity use local webview storage. Imported and downloaded audio lives in the Saut app data directory. Metadata uses the application cache. Clearing webview storage removes the local index. Remote providers receive network requests for catalog updates, verse text and streams. See [sources and licenses](SOURCES.md) before redistributing media.

## Build Saut

Install [Tauri system prerequisites](https://v2.tauri.app/start/prerequisites/), Rust stable and a compatible system webview. Windows builds require WebView2 and the MSVC toolchain. Linux requires WebKitGTK, GTK and OpenSSL development packages. Run from the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo install tauri-cli --version 2.13.0 --locked
cargo tauri dev
cargo tauri build
```

Windows installers are written under `src-tauri/target/release/bundle/`. The app requires no Node.js build chain. Rust implements both the native host and the WebAssembly interface. Static HTML, CSS and SVG provide the presentation. The Rust builder generates the necessary webview JavaScript bindings and startup loader under ignored `dist/`.

## Development

- `src/src/` contains the Rust UI, playback, localization and library state.
- `src-tauri/src/` handles provider requests, caching, local imports and verified downloads.
- `src/data/` contains the bundled catalog and rights records. Audio is streamed from its credited origin.
- `builder/` compiles WebAssembly and prepares the desktop assets.

See [the check workflow](.github/workflows/check.yml) for formatting, linting, native tests and UI tests. Run the builder before compiling the native host directly. The UI's host-side tests require `RUSTFLAGS=--cfg=web_sys_unstable_apis` for the Media Session bindings. The WebAssembly target config supplies this automatically.

[MIT](LICENSE) applies to the application code. Audio, artwork from third parties and provider data retain their respective rights.
