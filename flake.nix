{
  description = "Raspberry Pi 3 aarch64 NixOS image with Rust HAL GPIO blink service";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-24.11";
    nixos-hardware.url = "github:NixOS/nixos-hardware/master";
  };

  outputs =
    {
      self,
      nixpkgs,
      nixos-hardware,
      ...
    }:
    let
      imageSystem = "aarch64-linux";
      pkgs = import nixpkgs { system = imageSystem; };
      devSystems = [
        "aarch64-darwin"
        "aarch64-linux"
      ];

      mkRustBin =
        pname:
        pkgs.rustPlatform.buildRustPackage {
          inherit pname;
          version = "0.1.0";
          src = ./rust;
          cargoRoot = ".";
          cargoBuildFlags = [
            "-p"
            pname
          ];
          cargoLock.lockFile = ./rust/Cargo.lock;
        };

      blink-gp17 = mkRustBin "blink-gp17";
      blink-basic-gp17 = mkRustBin "blink-basic-gp17";
      reaction-game-gp17-gp4 = mkRustBin "reaction-game-gp17-gp4";
      distance-hcsr04-gp4-gp17 = mkRustBin "distance-hcsr04-gp4-gp17";
    in
    {
      packages.${imageSystem} = {
        inherit
          blink-gp17
          blink-basic-gp17
          reaction-game-gp17-gp4
          distance-hcsr04-gp4-gp17
          ;
      };

      devShells = nixpkgs.lib.genAttrs devSystems (
        system:
        let
          pkgsForSystem = import nixpkgs { inherit system; };
        in
        {
          default = pkgsForSystem.mkShell {
            packages = with pkgsForSystem; [
              cargo
              rust-analyzer
              rustc
              rustfmt
            ];
            RUST_SRC_PATH = "${pkgsForSystem.rustPlatform.rustLibSrc}";
          };
        }
      );

      nixosConfigurations.pi3 = nixpkgs.lib.nixosSystem {
        system = imageSystem;
        specialArgs = {
          inherit
            blink-gp17
            blink-basic-gp17
            reaction-game-gp17-gp4
            distance-hcsr04-gp4-gp17
            ;
        };
        modules = [
          ./nixos/configuration.nix
          nixos-hardware.nixosModules.raspberry-pi-3
        ];
      };
    };
}
