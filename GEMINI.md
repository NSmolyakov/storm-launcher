# Project Context: Storm Game Launcher

Desktop game library and launcher built with **Tauri + Vue 3 + TypeScript + Rust** for Linux (Ubuntu).
Aggregates local games and titles from Steam, Epic Games, and Heroic Games with Proton support.

## Architecture & Boundaries
- **Rust (`src-tauri/src/`):** OS integration, filesystem scanning, store/launcher manifest parsing, Proton execution, and Tauri IPC commands. Never use `.unwrap()` in IPC commands; return `Result<T, String>`.
- **Frontend (`src/`):** State management via composables (`src/composables/useGames.ts`), filtering, sorting, search, favorites (`storm_favorite_game_ids` in `localStorage`), and UI rendering.
- **Types (`src/types/`):** Keep TypeScript interfaces strictly aligned with Rust `serde` structs.

## UI & Styling Rules
- **CSS-First Approach:** Prefer pure CSS (Grid, Flexbox, CSS custom properties, `:has()`) over JavaScript for layout, state transitions, and visual logic.
- **Design System:** Always reuse existing primitives (`BaseButton`, `BaseDrawer`, `BaseSegments`, etc.) and design tokens before creating new components or custom CSS overrides.
- **Launcher Badges:** For games installed via third-party launchers (e.g., GOG via Heroic), display the launcher icon/label (`Heroic`), not the storefront (`GOG`).

## Code Conventions
- Vue 3 `<script setup lang="ts">` with strict TypeScript types for props and emits.
- Keep `localStorage` persistence encapsulated inside composables, never inside `.vue` components.

## Verification
- After editing `.ts` or `.vue` files, verify types via `npm run type-check`.
- After editing `.rs` files, verify compilation via `cargo check` inside `src-tauri/`.