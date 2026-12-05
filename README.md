# Gitter

Gitter is a command line tool for comparing text files and reviewing staged or
unstaged Git changes and commit history. It uses `gix` to read Git repositories and `imara-diff` to
find changed lines.

## Run from source

With Rust and Cargo installed, run the examples below from the Gitter checkout.
The `--` tells Cargo to pass the remaining arguments to Gitter.

| What to compare | Example |
| --- | --- |
| Two text files, even outside a Git repo | `cargo run -- old.txt new.txt` |
| One tracked file on disk against its staged version | `cargo run -- /path/to/repo/src/main.rs` |
| Files on disk against the staging area across a repo, including untracked files | `cargo run -- /path/to/repo` |
| The staging area against the latest commit | `cargo run -- --staged /path/to/repo` |
| Files on disk against the latest commit | `cargo run -- --head-worktree /path/to/repo` |
| List commits reachable from the current checkout | `cargo run -- --history /path/to/repo` |
| Show what changed in the latest commit | `cargo run -- --commit HEAD /path/to/repo` |

Replace `HEAD` with a commit ID from `--history` to inspect that commit.
Gitter compares a commit with its first parent. The first commit is compared
with an empty tree.

Relative paths work too. For example, `cargo run -- .` scans the Gitter checkout
for unstaged changes.

## Read the output

A line starting with `-` comes from the old version. A line starting with `+`
comes from the new version. When you pass a repository folder, each file starts
with an `A` (added), `M` (modified), or `D` (deleted) and its path.

Gitter compares UTF-8 text and prints changed lines. Folder scans can return an
error if a changed file contains invalid UTF-8.
