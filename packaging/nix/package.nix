{
  lib,
  stdenvNoCC,
  fetchurl,
  autoPatchelfHook,
  makeWrapper,
  fontconfig,
  libgcc,
  libxkbcommon,
  vulkan-loader,
  wayland,
}:

let
  release = lib.importJSON ./release.json;
in
stdenvNoCC.mkDerivation {
  pname = "hytte-desktop";
  inherit (release) version;

  src = fetchurl {
    inherit (release) hash;
    url = "https://github.com/404Simon/hytte/releases/download/v${release.version}/hytte-desktop-v${release.version}-linux-x86_64.tar.gz";
  };

  strictDeps = true;
  nativeBuildInputs = [
    autoPatchelfHook
    makeWrapper
  ];
  buildInputs = [ libgcc ];

  installPhase = ''
    runHook preInstall
    install -Dm755 -t $out/bin hytte hytte-desktop
    install -Dm644 -t $out/share/applications hytte.desktop
    install -Dm644 -t $out/share/icons/hicolor/scalable/apps hytte.svg
    install -Dm644 -t $out/lib/systemd/user hytte.service
    substituteInPlace $out/lib/systemd/user/hytte.service --replace-fail 'ExecStart=hytte' "ExecStart=$out/bin/hytte"
    wrapProgram $out/bin/hytte-desktop --prefix LD_LIBRARY_PATH : ${
      lib.makeLibraryPath [
        fontconfig
        libxkbcommon
        vulkan-loader
        wayland
      ]
    }
    runHook postInstall
  '';

  meta = {
    description = "Desktop app, command line and background service for Hytte";
    homepage = "https://github.com/404Simon/hytte";
    license = lib.licenses.agpl3Only;
    mainProgram = "hytte-desktop";
    platforms = [ "x86_64-linux" ];
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
  };
}
