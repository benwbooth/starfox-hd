{
  description = "Star Fox SNES HD Remaster (Rust)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    # The original game's source data (reference/, ignored by git: not ours
    # to publish), which the port embeds: Ben's local copy; elsewhere,
    # --override-input reference path:/your/ultrastarfox/SF.
    reference = {
      url = "path:/home/ben/src/starfox-hd/reference/ultrastarfox/SF";
      flake = false;
    };
  };

  outputs = inputs@{ self, nixpkgs, flake-utils, reference }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        # Shared runtime libraries. The engine (incl. the SPC-700 core) is
        # pure Rust now; SDL3 is still C, and GL/libstdc++ are needed at
        # runtime for the windowed binary.
        runtimeLibs = with pkgs; [
          SDL2      # legacy audio device fallback
          sdl3      # Rust app shell (sf-app) window + input + audio
          libGL
          libGLU
          vulkan-loader     # wgpu Vulkan backend (surface via VK_KHR_wayland_surface)
          wayland           # native Wayland windowing (no Xwayland needed)
          libdecor          # SDL3 client-side window decorations on Wayland
          stdenv.cc.cc.lib  # libstdc++ (SDL3 / GL drivers)
          zlib              # rustup rustc's dynamically linked LLVM runtime
        ];
        # The independent Mesen oracle needs these even in its headless test
        # runner. Keep them in the development environment only.
        oracleRuntimeLibs = with pkgs; [ libx11 icu ];
        # The whole repository is the source, as in devloop's builds (some
        # crates read ../../data at build or run time).
        cargoDeps = pkgs.rustPlatform.importCargoLock { lockFile = ./rust/Cargo.lock; };
        persistentCargo = name: cargoArgs: ''
          runHook preBuild
          workDir=$TMPDIR/cargo-nix
          if [ -w /var/tmp/cargo-nix ]; then
            workDir=/var/tmp/cargo-nix/${name}
          fi
          # The store vendor copy only changes with Cargo.lock; the per-build
          # copy gets new mtimes, which would rebuild every dependency.
          # A fixed path for the vendored crates (a symlink, set under the lock
          # below): cargo fingerprints each dependency by its path, so a new
          # vendor folder in the store (any Cargo.lock change) rebuilt them all.
          sed -i "s|^directory = .*|directory = \"$workDir/vendor\"|" "$NIX_BUILD_TOP/.cargo/config.toml"
          (
            # Writable by everyone: each build may run as a different nixbld
            # user. Kept to this subshell so the outputs get normal modes.
            umask 000
            mkdir -p "$workDir/src" "$workDir/target"
            touch "$workDir"
            # One build at a time in this directory: devloop's builds of the
            # working tree (home-services devloop/nix-dev-build) run these
            # same steps, and two syncs into src/ would mix their files.
            exec {lock}>>"$workDir/.lock"
            flock "$lock"
            ln -sfn ${cargoDeps} "$workDir/vendor.new" && mv -fT "$workDir/vendor.new" "$workDir/vendor"
            # Nix seeds GCC with the output's hash (-frandom-seed), which
            # differs per commit and in devloop's builds; bindgen reruns on
            # any change to its clang flags, and everything above it with
            # it. A fixed seed keeps builds deterministic and reusable.
            for v in $(env | sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*\)=.*-frandom-seed=.*/\1/p'); do
              case ''${!v} in *-frandom-seed=*)
                export "$v=$(sed 's/-frandom-seed=[^ ]*/-frandom-seed=${name}/g' <<<"''${!v}")" ;;
              esac
            done
            # Only rewrite files whose content changed (cargo checks mtimes).
            rsync -rc --no-times --no-perms --chmod=a+rwX --delete ./ "$workDir/src/"
            # mold links several times faster than the default linker.
            export RUSTFLAGS="''${RUSTFLAGS:-} -C link-arg=-fuse-ld=mold"
            # The linker wrapper rejects output paths outside the build dir.
            export NIX_ENFORCE_PURITY=0
            cd "$workDir/src"
            # cxx-qt copies its QML exports with fs::copy, which also
            # chmods the destination: that fails on a file left by another
            # nixbld user. The exports are regenerated every build anyway.
            rm -rf "$workDir/target/cxxqt"
            # Build scripts that copy files out of the read-only store
            # (fs::copy keeps the mode): libsqlite3-sys its bindings,
            # libssh2-sys and lzfse-sys their headers. A copy left by
            # another nixbld user is read-only to this one and the script
            # panics (lzfse.h, 2026-11-25). Any build-script run whose out/
            # holds a file this user can't write goes, fingerprint
            # included: with only out/ removed cargo still thinks the
            # script ran and the crate then fails to find its outputs.
            for d in "$workDir"/target/*/build/*; do
              [ -d "$d/out" ] || continue
              if [ -n "$(find "$d/out" -type f ! -writable -print -quit 2>/dev/null)" ]; then
                rm -rf "$d" "$(dirname "$(dirname "$d")")/.fingerprint/$(basename "$d")"
                continue
              fi
            done
            # fs::copy also chmods its destination, which only the owner
            # may: a writable file another nixbld user left in a build
            # script's out/ still fails (tree-sitter's stdlib-symbols.txt,
            # 2026-11-30). Copy such files over themselves (mode and times
            # kept) so this user owns them; cheaper than rerunning scripts.
            find "$workDir"/target -path '*/build/*/out/*' -type f ! -user "$(id -u)" -print0 2>/dev/null |
              while IFS= read -r -d "" f; do
                cp -p "$f" "$f.own" 2>/dev/null && mv -f "$f.own" "$f" || rm -f "$f.own"
              done
            # A build script that copies a read-only file out of the store
            # (libsqlite3-sys's bindgen.rs) leaves a read-only copy, and its next
            # run can't copy over it: make such files writable first.
            find "$workDir"/target -path '*/build/*/out/*' -type f -user "$(id -u)" ! -perm -u+w \
              -exec chmod a+rwX {} + 2>/dev/null || true
            # The dev profile for incremental builds, but optimized as for
            # everyday use (it's the installed app): -O3, no debug info, no
            # debug assertions or overflow checks, whatever Cargo.toml's
            # dev profile says (it's for quick test builds).
            CARGO_PROFILE_DEV_OPT_LEVEL=3 CARGO_PROFILE_DEV_DEBUG=false \
            CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false CARGO_PROFILE_DEV_OVERFLOW_CHECKS=false \
            CARGO_HOME="$NIX_BUILD_TOP/.cargo" CARGO_TARGET_DIR="$workDir/target" \
              cargo build ${cargoArgs} --offline --locked -j "$NIX_BUILD_CORES"
            find "$workDir/target" -mindepth 1 -user "$(id -u)" ! -perm -o+w -exec chmod a+rwX {} + 2>/dev/null || true
          )
          ln -sfn "$workDir/target" target
          runHook postBuild
        '';
      in
      {
        devShells.default = pkgs.mkShell {
          FLAKE_INPUTS = builtins.concatStringsSep ":" (
            map (input: input.outPath) (
              builtins.attrValues (builtins.removeAttrs inputs [ "self" ])
            )
          );

          buildInputs = with pkgs; [
            # Build tools
            pkg-config
            gcc          # cc: Rust's default linker driver

            # Runtime deps
            SDL2
            sdl3
            libGL
            libGLU

            # Asset extraction / codegen (tools/*.py)
            python3
            python3Packages.pillow

            # Lossless retail-ROM reconstruction. WLA-DX provides independent
            # 65C816 and Super FX assemblers for the verification toolchain;
            # neither assembler is linked into the shipping Rust port.
            wla-dx

            # Dev tools
            gdb
            valgrind
          ];

          shellHook = ''
            export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath (runtimeLibs ++ oracleRuntimeLibs)}:$LD_LIBRARY_PATH"
            echo "Star Fox HD dev shell ready (Rust)"
            echo "  cd rust && cargo build"
            echo "  ./scripts/run.sh        # launch from the repo root"
          '';
        };

        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "starfox-hd";
          version = "0.1.0";
          src = pkgs.lib.cleanSourceWith {
            src = ./.;
            filter = path: type: !(type == "directory" && baseNameOf path == "target") && baseNameOf path != "result";
          };
          inherit cargoDeps;
          cargoRoot = "rust";
          # (Not in the flake's source nor in devloop's copy of the tree.)
          postPatch = ''
            rm -rf reference/ultrastarfox/SF
            mkdir -p reference/ultrastarfox
            cp -r --no-preserve=mode ${reference} reference/ultrastarfox/SF
          '';
          nativeBuildInputs = with pkgs; [ pkg-config rsync mold flock makeWrapper ];
          buildInputs = runtimeLibs;
          # The dev profile (optimized, incremental). devloop runs these
          # same steps on the working tree at every save, in the same
          # directory, so the system's build of a commit compiles nothing.
          buildPhase = persistentCargo "starfox-hd" "--manifest-path rust/Cargo.toml --profile dev -p sf-app --bin starfox1-hd --bin starfox2-hd";
          installPhase = ''
            runHook preInstall
            install -Dm755 target/debug/starfox1-hd $out/bin/starfox1-hd
            install -Dm755 target/debug/starfox2-hd $out/bin/starfox2-hd
            install -Dm644 rust/sf-app/assets/starfox-hd.png \
              $out/share/icons/hicolor/512x512/apps/io.github.benwbooth.starfox-hd.png
            install -Dm644 rust/sf-app/assets/io.github.benwbooth.starfox-hd.desktop \
              $out/share/applications/io.github.benwbooth.starfox-hd.desktop
            mkdir -p $out/share/starfox-hd/shaders
            cp rust/sf-render/shaders/*.glsl $out/share/starfox-hd/shaders/ 2>/dev/null || true
            runHook postInstall
          '';
          doCheck = false;
          # Native Wayland and Vulkan (SDL and wgpu load them at run time).
          postFixup = ''
            for b in starfox1-hd starfox2-hd; do
              wrapProgram $out/bin/$b --set-default SDL_VIDEO_DRIVER wayland --set-default WGPU_BACKEND vulkan \
                --suffix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath runtimeLibs}:/run/opengl-driver/lib
            done
          '';
          meta.mainProgram = "starfox1-hd";
        };
      });
}
