# cheat-engine

A terminal-based memory scanner and editor written in Rust.

This project is inspired by Cheat Engine workflows, but optimized for keyboard-first usage in a TUI with process filtering, typed scans, iterative narrowing, and pinned addresses.

## Highlights

- Cross-platform memory backend:
  - Windows: Win32 APIs (`ReadProcessMemory`, `WriteProcessMemory`, `VirtualQueryEx`)
  - Unix-like systems: `/proc/<pid>/mem` and `/proc/<pid>/maps`
- Typed scan pipeline: `i32`, `i64`, `u32`, `u64`, `f32`, `f64`
- First scan + narrowing scans
- Result writing and live refresh
- Pinned addresses with rename/write/refresh support
- Memory region browser
- Process picker with fuzzy name matching and PID filtering

## Build

### Prerequisites

- Rust stable toolchain (install via <https://rustup.rs>)

### Commands

```bash
cargo build
cargo run
```

Release build:

```bash
cargo build --release
cargo run --release
```

## Permissions

Memory inspection/modification is OS-protected.

- Windows:
  - Run from an elevated shell (Administrator) when targeting protected processes.
- Unix-like systems:
  - You typically need root privileges, `CAP_SYS_PTRACE`, or a ptrace-allowed relationship.
  - On Linux, `ptrace_scope` may block access.

## Usage Overview

1. Start the app.
2. In Process Picker, type to filter by process name or PID.
3. Press `Enter` to attach.
4. In Scan tab, enter a value and press `Enter` for first scan.
5. Change in-game/program value, enter new value, press `Enter` again to narrow.
6. In Results tab:
   - `Enter` pins selected address.
   - `Ctrl+W` writes selected address.
   - `Ctrl+R` refreshes all result values.
7. In Pinned tab:
   - `Ctrl+W` write pinned value.
   - `Ctrl+R` refresh pinned values.
   - `Ctrl+N` rename label.
   - `Del` unpin.

## Keybindings

### Global

- `Ctrl+Q` or `Ctrl+C`: Quit
- `Ctrl+P`: Return to process picker
- `Tab` / `Shift+Tab`: Next/previous tab

### Process Picker

- `Type`: Update filter
- `Backspace`: Remove character from filter
- `Esc`: Clear filter
- `Up` / `Down`: Move selection
- `Enter`: Attach selected process
- `Ctrl+R`: Reload process list

### Scan Tab

- `Type`: Enter scan value
- `Enter`: Run scan
- `Left` / `Right`: Change scan type
- `Ctrl+R`: Reset scan session
- `Esc`: Clear input

### Results Tab

- `Up` / `Down`: Move selection
- `Ctrl+W`: Write selected result
- `Ctrl+R`: Refresh displayed values
- `Enter`: Pin selected result
- `Esc`: Cancel write input mode

### Pinned Tab

- `Up` / `Down`: Move selection
- `Ctrl+W`: Write selected pinned entry
- `Ctrl+R`: Refresh all pinned values
- `Ctrl+N`: Rename selected label
- `Delete`: Unpin selected entry
- `Esc`: Cancel edit mode

### Regions Tab

- `Up` / `Down`: Scroll memory map

## Project Structure

```text
src/
  main.rs                 # Terminal bootstrap + event loop

  app/
    mod.rs                # App module root and top-level dispatch
    models.rs             # Core app state and enums
    navigation.rs         # Tab/main-screen routing
    picker.rs             # Process picker state + attach logic
    scan.rs               # Scan tab key handling + scan execution
    results.rs            # Results tab interactions
    pinned.rs             # Pinned tab interactions
    regions.rs            # Regions tab interactions
    fuzzy.rs              # Picker fuzzy-match scoring

  memory/
    mod.rs                # Platform-neutral memory facade
    types.rs              # Shared memory/scanning types and conversions
    scan.rs               # Parallel scanning algorithms
    platform_windows.rs   # Win32 process/memory backend
    platform_unix.rs      # /proc-based process/memory backend

  ui/
    mod.rs                # UI root + shared palette/helpers
    main_screen.rs        # Tab bar + status panel
    picker.rs             # Process picker rendering
    scan.rs               # Scan tab rendering
    results.rs            # Results tab rendering
    pinned.rs             # Pinned tab rendering
    regions.rs            # Regions tab rendering
```

## Notes for Developers

- Scan comparisons currently use exact byte equality for the selected type.
- The first scan splits readable regions into fixed-size chunks and parallelizes with Rayon.
- Narrowing scans re-read only previously matched addresses for speed.
- UI and state transitions are intentionally decoupled:
  - App modules mutate state.
  - UI modules read state and render.
