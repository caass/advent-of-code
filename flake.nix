{
  description = "Advent of Code development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      # Explicit list instead of flake-utils. nixpkgs dropped x86_64-darwin in
      # 26.11, so Intel Macs are left out.
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in
    {
      devShells = forAllSystems (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };

          # Stable toolchain from rust-overlay. The default profile already
          # includes cargo, rustc, clippy and rustfmt.
          rust = pkgs.rust-bin.stable.latest.default.override {
            extensions = [
              "rust-analyzer"
              "rust-src"
            ];
          };

          # Latest Python in nixpkgs. uv installs the project's dependencies
          # into .venv using this interpreter, and it never downloads its own.
          python = pkgs.python3;

          # `x <args>` runs ./x.py from the repository root, from any directory.
          x = pkgs.writeShellApplication {
            name = "x";
            runtimeInputs = [
              pkgs.git
              pkgs.uv
            ];
            text = ''
              cd "$(git rev-parse --show-toplevel)"
              exec uv run ./x.py "$@"
            '';
          };
        in
        {
          default = pkgs.mkShell {
            name = "aoc-devshell";

            packages = [
              rust
              x
              pkgs.cargo-nextest # `./x.py test` and `./x.py completion`
              pkgs.samply # `./x.py profile`
              pkgs.uv # manages the Python dependencies in pyproject.toml
              python
            ];

            UV_PYTHON = "${python}/bin/python3";
            UV_PYTHON_PREFERENCE = "only-system";
            UV_PYTHON_DOWNLOADS = "never";

            # Python dev tools (ruff, ty, ...) come from the dev group in
            # pyproject.toml, so their versions are locked in uv.lock. Expose
            # the synced venv so they run as plain `ruff` and `ty`. Run `uv sync`
            # after changing dependencies.
            shellHook = ''
              export PATH="$PWD/.venv/bin:$PATH"
            '';
          };
        }
      );

      formatter = forAllSystems (system: nixpkgs.legacyPackages.${system}.nixfmt);
    };
}
