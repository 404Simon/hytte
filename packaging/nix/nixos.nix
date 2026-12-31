{ pkgs, ... }:

let
  hytte = pkgs.callPackage ./package.nix { };
in
{
  environment.systemPackages = [ hytte ];
  systemd.packages = [ hytte ];
  systemd.user.services.hytte.wantedBy = [ "default.target" ];
}
