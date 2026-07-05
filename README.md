# DEV IN PROGRESS

# cosmic-cpupower-applet

A lightweight system tray applet written in Rust for managing CPU power profiles on Linux desktops. Provides quick access to cpupower features and exposes a minimal UI for switching profiles and viewing current state.

STATUS: DEV IN PROGRESS

## Purpose
- Offer a compact, fast applet to view and change CPU frequency and power settings.
- Integrate with desktop environments through a system tray indicator.
- Keep UI and behavior minimal and predictable.

## Current status
- Core codebase in Rust.
- Basic UI and command integration implemented.
- Development ongoing; expect breaking changes and frequent updates.

## Requirements
- Linux desktop environment with system tray support.
- Rust toolchain (stable) and Cargo.
- cpupower or equivalent system utility installed and accessible.
- Appropriate permissions to query and change CPU governor/frequency (may require sudo or system policy configuration).

## Building from source
1. Install Rust: https://www.rust-lang.org/tools/install
2. Clone the repository:
   - git clone https://github.com/AceMythos/cosmic-cpupower-applet.git
3. Build:
   - cd cosmic-cpupower-applet
   - cargo build --release
4. The binary will be located at `target/release/`.

## Running
- Run the built binary from a terminal:
  - ./target/release/cosmic-cpupower-applet
- For desktop integration, create a desktop entry or autostart entry depending on your environment.

## Configuration
- Configuration is read from a simple TOML file (path and exact keys TBD in code).
- Expected settings:
  - default profile
  - available profiles
  - polling interval
  - permissions/command overrides

## Usage
- Left-click the tray icon to open the main menu.
- Select a profile to apply immediately.
- The applet displays current governor/frequency information in the menu.

## Limitations and notes
- Designed for Linux only.
- Requires appropriate privileges to change system power settings.
- Not production-ready; API and on-disk formats may change during development.

## Contributing
- Open issues for bugs and feature requests.
- Fork the repo, create feature branches, and submit pull requests.
- Follow standard Rust formatting and include tests where applicable.
- Provide clear commit messages; work in small, focused PRs.

## License
- MIT or see LICENSE file in the repository.

DEV IN PROGRESS
