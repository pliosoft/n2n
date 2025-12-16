# n2n - Project Guide

## What This Project Does

n2n is a Rust CLI that wraps `node2nix` and `nix-env` to install npm packages into the user's Nix profile. 

## Project Structure

```
n2n/
├── src/main.rs      # CLI implementation
├── Cargo.toml       # Rust 2024 edition
├── flake.nix        # Nix flake that builds and wraps the binary
└── README.md
```

## Key Implementation Details

### Package Name Validation
The `is_valid_package_name()` function validates input to prevent shell injection. Only allows: `[a-zA-Z0-9@/_.-]`

### Scoped Packages
npm scoped packages like `@scope/name` require the full name quoted for nix attribute lookup:
```rust
.arg(format!("\"{}\"", package_name))
```

### nixpkgs Resolution
Uses `-I nixpkgs=flake:nixpkgs` for pure flake environments without channels.

### Node.js Version
Uses `--nodejs-18` flag for node2nix since `nodejs_14` was removed from nixpkgs.

## Build Commands

```bash
nix build              # Build the flake
nix run . -- cowsay    # Run directly
cargo build            # Dev build (won't have node2nix in PATH)
```

## Testing

Test with both regular and scoped packages:
```bash
./result/bin/n2n cowsay
./result/bin/n2n @fission-ai/openspec
```

## Flake Structure

The flake wraps the Rust binary with `node2nix` and `nix` in PATH using `wrapProgram`. This makes the tool self-contained.
