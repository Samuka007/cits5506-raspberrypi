# Pi 3 aarch64 NixOS image with Rust HAL Morse LED

This repository builds a headless NixOS SD image for Raspberry Pi 3 (`aarch64-linux`) and runs a Rust service that sends a Morse-code message on BCM GPIO17.

## What is included

- Nix flake with `nixosConfigurations.pi3`
- Headless NixOS image config (`sd-image-aarch64`)
- SSH enabled by default
- Kernel pinned to `pkgs.linuxPackages` to maximize binary cache hits
- Rust workspace under `rust/` with shared dependency versions
- Rust binaries:
  - `blink-gp17` (Morse message service used in image)
  - `blink-basic-gp17` (original 500 ms on/off blink)
  - `reaction-game-gp17-gp4` (Lab Task 01)
  - `distance-hcsr04-gp4-gp17` (Lab Task 02)
- Shared HAL stack used by both binaries:
  - `embedded-hal`
  - `linux-embedded-hal` (using `gpio_cdev`)
  - `gpio-cdev`
- `systemd` service that starts at boot and restarts on failure
- Morse message requirement implemented with:
  - short flash for dot (`.`)
  - long flash for dash (`-`)
  - default sentence: `RUST PI LAB READY` (4 words)

## Rust dev shell for VS Code hints

Use a Nix dev shell so `rust-analyzer` and Rust toolchain are available:

```bash
nix develop
```

Included in the shell:

- `rustc`
- `cargo`
- `rustfmt`
- `rust-analyzer`
- `RUST_SRC_PATH` (for better analyzer support)

## Default login (lab-only)

For convenience, this image sets insecure defaults:

- user: `nixos` / password: `nixos`
- root password: `nixos`
- SSH password auth enabled

Change these before using outside a lab setup.

## Build outputs

- Rust package:
  - `nix build .#packages.aarch64-linux.blink-gp17`
- SD image:
  - `nix build .#nixosConfigurations.pi3.config.system.build.sdImage`

The image artifact is available at `result/sd-image/*.img.zst`.

## Run lab task binaries

From the Rust workspace root:

```bash
cd rust
cargo run -p reaction-game-gp17-gp4
cargo run -p distance-hcsr04-gp4-gp17
```

Notes:

- Reaction game expects LED on GP17 and button on GP4.
- HC-SR04 expects TRIG on GP4 and ECHO on GP17 through the resistor divider from the lab sheet.

## Building with OrbStack (recommended)

Run the build directly inside your OrbStack Linux machine so macOS does not need local Linux builders:

```bash
orb create -a arm64 ubuntu:noble nix-builder
orb -m nix-builder sh -lc 'curl -fsSL https://install.determinate.systems/nix | sh -s -- install --no-confirm --no-modify-profile'
orb -m nix-builder sh -lc 'sudo ln -sf /nix/var/nix/profiles/default/bin/nix /usr/local/bin/nix && sudo ln -sf /nix/var/nix/profiles/default/bin/nix-store /usr/local/bin/nix-store'
orb -m nix-builder -p -w /Users/$USER/Workspace/rasp nix build .#nixosConfigurations.pi3.config.system.build.sdImage
```

The image will exist inside the VM result path. To copy it into this repository:

```bash
orb -m nix-builder -p -w /Users/$USER/Workspace/rasp sh -lc 'cp -f $(readlink -f result)/sd-image/*.img.zst ./nixos-sd-image-aarch64-linux.img.zst'
```

## Building from macOS via remote builder (optional)

`sdImage` is an `aarch64-linux` derivation. On macOS, use a Linux remote builder.

1. Ensure your OrbStack Linux VM has Nix installed and can build for `aarch64-linux`.
2. Add the builder to your host Nix config (`~/.config/nix/nix.conf`), example:

```conf
builders = ssh-ng://your-linux-builder aarch64-linux - 8 1
builders-use-substitutes = true
substituters = https://cache.nixos.org/
trusted-public-keys = cache.nixos.org-1:6NCHdD59X431o0gWypbQ9fJ8iJj2KfY+fR6f5W6o3xE=
```

3. Build from this repository on macOS:

```bash
nix build .#nixosConfigurations.pi3.config.system.build.sdImage
```

With a pinned stable nixpkgs and cached kernel package, most dependencies come from binary cache.

## Flash and boot

1. Decompress and flash image to SD card.
2. Wire LED to:
   - BCM GPIO17 (physical pin 11)
   - GND
   - current-limiting resistor in series
3. Insert SD card and power on Pi 3.
4. Verify service:

```bash
systemctl status blink-gp17
journalctl -u blink-gp17 -f
```

Expected behavior: LED flashes Morse code for `RUST PI LAB READY` continuously on BCM GPIO17.
