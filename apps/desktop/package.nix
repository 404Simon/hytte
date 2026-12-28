{
  lib,
  pkgs,
  crane,
  rust-bin,
  fetchurl,
  linkFarm,
  cmake,
  makeWrapper,
  pkg-config,
  fontconfig,
  libxkbcommon,
  vulkan-loader,
  wayland,
}:

let
  toolchain = (lib.importTOML ../../rust-toolchain.toml).toolchain.channel;
  craneLib = (crane.mkLib pkgs).overrideToolchain rust-bin.stable.${toolchain}.minimal;
  rune = lib.findFirst (package: package.name == "rune") null (lib.importTOML ./Cargo.lock).package;
  font =
    path: hash:
    fetchurl {
      inherit hash;
      name = "font.ttf";
      url = "https://raw.githubusercontent.com/google/fonts/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9/ofl/${path}";
    };
  shared = [
    ../../Cargo.toml
    ../../crates
    ../../locales
    ../../openapi.json
  ];
  sources =
    files:
    lib.fileset.toSource {
      root = ../..;
      fileset = lib.fileset.unions (shared ++ files);
    };
  common = {
    version = (lib.importTOML ./Cargo.toml).workspace.package.version;
    strictDeps = true;
    doCheck = false;
    nativeBuildInputs = [
      cmake
      makeWrapper
      pkg-config
    ];
    dontUseCmakeConfigure = true;
  };
  build =
    args: extra:
    craneLib.buildPackage (
      args
      // extra
      // {
        cargoArtifacts = craneLib.buildDepsOnly (args // { cargoCheckCommand = "true"; });
      }
    );
  cli = build (
    common
    // {
      pname = "hytte";
      src = sources [ ../../Cargo.lock ];
      cargoExtraArgs = "--locked --package hytte-cli";
    }
  ) { };
in
build
  (
    common
    // {
      pname = "hytte-desktop";
      src = sources [
        ./Cargo.toml
        ./Cargo.lock
        ./gui
        ./linux
        ../web/public/icon.svg
      ];
      postUnpack = ''
        cd $sourceRoot/apps/desktop
        sourceRoot=.
      '';
      cargoToml = ./Cargo.toml;
      cargoLock = ./Cargo.lock;
      cargoVendorDir = craneLib.vendorCargoDeps {
        cargoLock = ./Cargo.lock;
        outputHashes.${rune.source} = "sha256-dE+r46qmE5bn9Db2b0aHxxhDlRK9LwpUR35bZQUfVGc=";
      };
    }
  )
  {
    HYTTE_FONTS = linkFarm "hytte-fonts" {
      "figtree.ttf" =
        font "figtree/Figtree%5Bwght%5D.ttf" "sha256-Jq09ubMf993mepH/UV0CLS9JXNUGWQaZzyZPC/5vtxQ=";
      "sofia.ttf" =
        font "sofiasansextracondensed/SofiaSansExtraCondensed%5Bwght%5D.ttf" "sha256-abQsiDrTNN70mwRP/6U5E1j2saZoJZ8Y/c3Av+hU/EU=";
    };

    postInstall = ''
      install -Dm755 -t $out/bin ${cli}/bin/hytte
      install -Dm644 -t $out/share/applications linux/hytte.desktop
      install -Dm644 ../web/public/icon.svg $out/share/icons/hicolor/scalable/apps/hytte.svg
      install -Dm644 -t $out/lib/systemd/user linux/hytte.service
      substituteInPlace $out/lib/systemd/user/hytte.service --replace-fail 'ExecStart=hytte' "ExecStart=$out/bin/hytte"
      wrapProgram $out/bin/hytte-desktop --prefix LD_LIBRARY_PATH : ${
        lib.makeLibraryPath [
          fontconfig
          libxkbcommon
          vulkan-loader
          wayland
        ]
      }
    '';

    meta = {
      description = "Desktop app, command line and background service for Hytte";
      homepage = "https://github.com/404Simon/hytte";
      license = lib.licenses.agpl3Only;
      mainProgram = "hytte-desktop";
      platforms = lib.platforms.linux;
    };
  }
