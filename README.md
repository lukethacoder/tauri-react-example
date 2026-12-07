## Tauri React Example (2027)

![tauri-react-dnd.gif](./docs/tauri-react-dnd.gif)

![test-screenshot.jpg](./docs/test-screenshot.png)

A [React](https://react.dev/) and [Vite](https://vite.dev/) starter running with [Tauri 2](https://v2.tauri.app/).

Includes `@hello-pangea/dnd`, the maintained fork of `react-beautiful-dnd`.
Native file drag-and-drop is disabled with `"dragDropEnabled": false` in
`src-tauri/tauri.conf.json` so browser drag-and-drop works.

### Prerequisites

- Node.js 22.12 or newer
- pnpm 12.26.0 (`npm install -g pnpm@12.26.0`)
- Current stable Rust (`rustup update stable`); the project selects stable automatically
- [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/)

### Development

```sh
pnpm install
pnpm tauri dev
```

### Production Build

```sh
pnpm tauri build
```

### Build Checks

```sh
pnpm build
cargo check --locked --manifest-path src-tauri/Cargo.toml
```

### Manual Smoke Test

- Toggle between the Rust-command and drag-and-drop views.
- Send a message with **call rust** and confirm the response.
- Reorder items with the mouse and keyboard.
- Check native menus and the Ctrl/Cmd+1 title-changing global shortcut.
- Close the window and test both answers to the confirmation dialog.

The greeting returns input literally without invoking a shell. Confirming window
closure exits the app; cancelling leaves it open.

The production CSP allows only local scripts and Tauri IPC connections. Inline
styles remain enabled for React and drag-and-drop styling. The separate development
CSP also permits the inline refresh script and local WebSocket used by Vite.
