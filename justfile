app_id := "com.system76.CosmicCpupowerApplet"

build-release:
    cargo build --release

run:
    cargo run

install: build-release
    sudo cp target/release/cosmic-cpupower-applet /usr/bin/
    sudo cp resources/{{app_id}}.desktop /usr/share/applications/
    sudo cp resources/{{app_id}}.policy /usr/share/polkit-1/actions/
    @echo "Installed."
    @echo "Add the applet in COSMIC Settings -> Desktop -> Panel."
    @echo "Polkit policy installed: password prompt once per session."

uninstall:
    sudo rm -f /usr/bin/cosmic-cpupower-applet
    sudo rm -f /usr/share/applications/{{app_id}}.desktop
    sudo rm -f /usr/share/polkit-1/actions/{{app_id}}.policy
    @echo "Uninstalled."

check:
    cargo clippy -- -D warnings
