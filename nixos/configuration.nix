{
  pkgs,
  modulesPath,
  blink-gp17,
  blink-basic-gp17,
  reaction-game-gp17-gp4,
  distance-hcsr04-gp4-gp17,
  ...
}:
{
  imports = [
    "${modulesPath}/installer/sd-card/sd-image-aarch64.nix"
  ];

  boot.kernelPackages = pkgs.linuxPackages;

  networking.hostName = "pi3-gpio";
  networking.useDHCP = true;

  services.openssh.enable = true;
  services.openssh.settings = {
    PasswordAuthentication = true;
    PermitRootLogin = "yes";
  };

  users.users.root.initialPassword = "nixos";
  users.users.nixos = {
    isNormalUser = true;
    extraGroups = [ "wheel" ];
    initialPassword = "nixos";
    openssh.authorizedKeys.keys = [
      "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIH5yVF+v62wfdqqnK0+e2NGFpimB+AItsiTcVkaTc5K4 samuka_007@MacBook-Air-4.local"
    ];
  };

  security.sudo.wheelNeedsPassword = false;

  environment.systemPackages = with pkgs; [
    blink-gp17
    blink-basic-gp17
    reaction-game-gp17-gp4
    distance-hcsr04-gp4-gp17
    vim
    git
  ];

  # Manual mode: run binaries over SSH shell as needed.
  # systemd.services.blink-gp17 = {
  #   description = "Blink LED on BCM GPIO17";
  #   wantedBy = [ "multi-user.target" ];
  #   after = [ "local-fs.target" ];
  #   serviceConfig = {
  #     Type = "simple";
  #     User = "root";
  #     Restart = "always";
  #     RestartSec = "2s";
  #     ExecStart = "${blink-gp17}/bin/blink-gp17";
  #   };
  # };

  systemd.defaultUnit = "multi-user.target";

  nix.settings.experimental-features = [
    "nix-command"
    "flakes"
  ];

  system.stateVersion = "24.11";
}
