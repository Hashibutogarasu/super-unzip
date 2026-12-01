# super-unzip

Extract zip and rar archives, even when file names use legacy encodings such as GBK. The command is available as `super-unzip` and as the alias `sunzip`.

## Usage

### Download a prebuilt binary

Prebuilt binaries are attached to each [release](https://github.com/Hashibutogarasu/super-unzip/releases). Download the archive for your platform, extract it, and run `super-unzip` or `sunzip`.

| Platform              | Archive                                          |
| --------------------- | ------------------------------------------------ |
| Linux x86_64          | `super-unzip-<tag>-x86_64-unknown-linux-gnu.tar.gz`  |
| Linux aarch64         | `super-unzip-<tag>-aarch64-unknown-linux-gnu.tar.gz` |
| macOS x86_64          | `super-unzip-<tag>-x86_64-apple-darwin.tar.gz`   |
| macOS aarch64         | `super-unzip-<tag>-aarch64-apple-darwin.tar.gz`  |
| Windows x86_64        | `super-unzip-<tag>-x86_64-pc-windows-msvc.zip`   |

### Run with Nix

```sh
nix run github:Hashibutogarasu/super-unzip/v0.1.0 -- <FILE> <DESTINATION>
```

### Install into a Nix profile

```sh
nix profile add github:Hashibutogarasu/super-unzip/v0.1.0
sunzip <FILE> <DESTINATION>
```

To remove it from the profile:

```sh
nix profile remove super-unzip
```

To also delete the unused files from the Nix store:

```sh
nix-collect-garbage
```

## Arguments

```
super-unzip [OPTIONS] <FILE> <DESTINATION>
```

| Argument        | Description                                                  |
| --------------- | ------------------------------------------------------------ |
| `<FILE>`        | Archive file to extract.                                     |
| `<DESTINATION>` | Directory to extract into. It is created if it does not exist. |

| Option       | Description                                                                 |
| ------------ | --------------------------------------------------------------------------- |
| `--password` | Prompt for the archive password. The input is not echoed to the terminal.   |
| `--rar`      | Treat the archive as a rar file. Without it the archive is treated as zip.  |
| `-h, --help` | Print help.                                                                 |
| `-V, --version` | Print version.                                                           |

### Examples

```sh
sunzip archive.zip out
sunzip --password secret.zip out
sunzip --rar archive.rar out
```
