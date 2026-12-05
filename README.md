# Gitter

Gitter is a read-only Git diff viewer for the terminal and Linux desktop. It
uses `gix` to read Git repositories and `imara-diff`'s Histogram algorithm to
find changed lines. You can review local Git changes, inspect a commit, or
compare two text files outside a repository.

Choose [a prebuilt download](#download-gitter) to run Gitter without Cargo, or
[install from source](#install-from-source) to get the `gitter` and
`gitter-desktop` commands in your terminal.

## Download Gitter

The [v0.1.0 release](https://github.com/sawankrs98-afk/gitter/releases/tag/v0.1.0)
has ready-to-run archives for **Linux x86-64**. You can run these downloads
without installing Rust or Cargo.

| Download | Requirements |
| --- | --- |
| [Gitter CLI](https://github.com/sawankrs98-afk/gitter/releases/download/v0.1.0/gitter-v0.1.0-linux-x86_64.tar.gz) | glibc 2.39 or newer |
| [Gitter Desktop](https://github.com/sawankrs98-afk/gitter/releases/download/v0.1.0/gitter-desktop-v0.1.0-linux-x86_64.tar.gz) | glibc 2.44 or newer, Wayland or X11, and a working Vulkan driver |

From the directory where you saved the download, run the commands for the
version you chose.

**CLI**

```sh
mkdir -p gitter-cli
tar -xzf gitter-v0.1.0-linux-x86_64.tar.gz -C gitter-cli
./gitter-cli/gitter /path/to/repo
```

**Desktop**

```sh
mkdir -p gitter-desktop
tar -xzf gitter-desktop-v0.1.0-linux-x86_64.tar.gz -C gitter-desktop
./gitter-desktop/gitter-desktop /path/to/repo
```

To verify a download, save [SHA256SUMS](https://github.com/sawankrs98-afk/gitter/releases/download/v0.1.0/SHA256SUMS)
beside the archive and run `sha256sum --ignore-missing -c SHA256SUMS`.
Your downloaded archive should report `OK`.

The release binaries were built on Arch Linux. Compatibility with other
distributions has not been verified. If the download is incompatible with
your system, try building from source.

## Install from source

### 1. Get the code

Install Git and a current stable Rust toolchain with Cargo. Then clone the
repository and enter the project folder.

```sh
git clone https://github.com/sawankrs98-afk/gitter.git
cd gitter
```

To build the exact source from the v0.1.0 release, run `git switch --detach v0.1.0`
before installing.

### 2. Install the CLI or desktop viewer

Choose the command for the version you want. You can run both commands to
install both versions.

| Version | Install command | Run it |
| --- | --- | --- |
| CLI | `cargo install --path . --locked --bin gitter` | `gitter /path/to/repo` |
| Linux desktop | `cargo install --path . --locked --features desktop --bin gitter-desktop` | `gitter-desktop /path/to/repo` |

The desktop feature adds GPUI 0.2.2. It needs a Wayland or X11 session, a working
Vulkan driver, and the Linux libraries used by GPUI, including fontconfig,
FreeType, and libxkbcommon.

Replace `/path/to/repo` with the Git repository you want to inspect, or use `.`
from inside that repository. Cargo installs executables in `~/.cargo/bin` by
default. If your shell reports `command not found`, add that directory to your
`PATH` or run the executable directly, for example
`~/.cargo/bin/gitter /path/to/repo`.

### Build without installing

Run these commands from the cloned project folder.

| Build | Command | Executable |
| --- | --- | --- |
| CLI | `cargo build --locked --release` | `target/release/gitter` |
| Linux desktop | `cargo build --locked --release --features desktop --bin gitter-desktop` | `target/release/gitter-desktop` |

To run a build directly, use the executable listed above with the repository
path as its argument.

## Desktop viewer

```sh
cargo run --locked --features desktop --bin gitter-desktop -- /path/to/repo
```

Pass a repository folder or a directory inside it. When you omit the path,
Gitter starts from the current directory. Use **Open folder** to switch
repositories and **Refresh** to reload changes after editing, staging, or
committing.

In **Changes**, pick a comparison in the toolbar and select a file in the sidebar.

| Comparison | What you see |
| --- | --- |
| **Staged → disk** | Edits since staging, including untracked files |
| **Committed → staged** | What you have staged since the last commit |
| **Committed → disk** | The total difference between the last commit and the files on disk, including untracked files |

In **History**, select a commit in the sidebar and then one of its changed
files. The diff shows what the commit changed compared with its first parent.
For the first commit, the starting point is an empty tree. **Open on GitHub**
appears for a GitHub `origin` remote. The commit needs to be available on GitHub
for the page to load.

## Command line

The first `--` in each example passes the remaining arguments to Gitter. If you
downloaded the CLI, replace `cargo run --locked --` with `./gitter-cli/gitter`
when running from the download directory.

| What to do | Command |
| --- | --- |
| Compare two text files | `cargo run --locked -- old.txt new.txt` |
| Compare one tracked file on disk with its staged version | `cargo run --locked -- /path/to/repo/src/main.rs` |
| Show unstaged changes and untracked files in a repo | `cargo run --locked -- /path/to/repo` |
| Compare the last commit with the staging area | `cargo run --locked -- --staged /path/to/repo` |
| Compare the last commit with files on disk | `cargo run --locked -- --head-worktree /path/to/repo` |
| List commit IDs and titles | `cargo run --locked -- --history /path/to/repo` |
| Show what the latest commit changed | `cargo run --locked -- --commit HEAD /path/to/repo` |

Replace `HEAD` with a commit ID from `--history` to inspect an older commit.
History follows commits reachable from the current checkout. Relative paths
also work. For example, `cargo run --locked -- .` scans the current repository.

A `-` line came from the old version. A `+` line came from the new one.
Repository and commit diffs label files with `A` for added, `M` for modified, or
`D` for deleted. Output shows changed lines without surrounding context.
Binary and non-UTF-8 files still appear in the changed file list. Gitter shows
a short notice for those files and displays the text diffs for the other files.

## Troubleshooting

If the desktop viewer reports `Unable to init GPU context`, run
`vulkaninfo --summary` if it is installed. If that fails too, check your Vulkan
driver. On NVIDIA systems, `nvidia-smi` can detect a driver/library version
mismatch. If the driver was just updated, reboot to load the installed version.

The Linux folder picker uses the desktop portal. You can also pass the repo
path when launching the viewer.

## Code layout

| Path | Role |
| --- | --- |
| [`src/main.rs`](src/main.rs) | Read CLI arguments and print results |
| [`src/lib.rs`](src/lib.rs) | Share the Git and diff code between both binaries |
| [`src/repository/`](src/repository/) | Read files from Git and disk, build comparisons, and walk commit history |
| [`src/diff.rs`](src/diff.rs) | Find added and removed lines with `imara-diff` |
| [`src/bin/gitter-desktop/main.rs`](src/bin/gitter-desktop/main.rs) | Start GPUI and open the window |
| [`src/bin/gitter-desktop/app.rs`](src/bin/gitter-desktop/app.rs) | Handle selections, load repository data, and build commit links |
| [`src/bin/gitter-desktop/view.rs`](src/bin/gitter-desktop/view.rs) | Draw the sidebar, toolbar, and diff pane |
