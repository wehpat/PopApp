# Pop

I built **Pop** for my own personal use to keep my daily finances and health tracking in one fast, private place on my desktop. Everything stays stored locally in an embedded SQLite database on my machine with zero cloud dependencies, and while I designed it around my own workflow, I'm sharing it here in case anyone else finds a lightweight, offline-first personal tracker useful.

## Features

- **100% Offline & Local-First:** My transactions, budgets, and health logs stay on my machine in a local SQLite database (`pop.db`) with no mandatory accounts or internet connection.
- **Personal Workspaces:** Switch cleanly between **Finance** tracking (transactions, plan monitoring) and **Health** logs (daily monitoring, history) inside a single lightweight desktop window.
- **Local `.xlsx` & `.pdf` Exports:** Export transaction records straight to the desktop as formatted Excel spreadsheets (`.xlsx`) or printable statements (`.pdf`) via native OS save dialogs.
- **Multi-Profile Support:** Create and switch between local user profiles with customizable workspace permissions so separate profiles stay organized on the same machine.

## Tech Stack

- **Desktop & Backend:** Tauri v2, Rust, SQLite (`rusqlite`)
- **Frontend:** SvelteKit, Svelte 5, TypeScript, Vite

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) (LTS)
- [Rust & Cargo](https://www.rust-lang.org/tools/install)
- [Tauri v2 System Prerequisites](https://v2.tauri.app/start/prerequisites/)

### Run in Development

```bash
npm install
npm run tauri dev