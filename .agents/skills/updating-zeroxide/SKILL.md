---
name: updating-zeroxide
description: Brings a Zeroxide console application up to date with the latest Zeroxide template (skeleton) by replaying the template's changes since the app was created, keeping the developer's own changes. Use when asked to update, sync, or upgrade the app's structure, skeleton, or template, or to pull in the latest Zeroxide changes.
---

# Updating to the Latest Zeroxide Template

A Zeroxide app starts as a copy of the template at https://github.com/ryangjchandler/laravel-zeroxide (branch `main`), then diverges as the developer renames it and adds commands. This skill applies only what the template changed since the app's copy was taken, with a three-way merge, so the developer's edits stay. It updates structure: configuration, CI, agent guidance, and example code. Zeroxide's runtime behavior lives in the `zeroxide` crate, which updates with `cargo update -p zeroxide` rather than this skill. To upgrade the `laravel-rust` crate itself, use the `upgrading-laravel-rust` skill. If the template's changes bump `laravel-rust`, run it afterwards.

## 1. Start From a Clean Worktree

Run `git status --short`. If it shows changes, ask the developer to commit or stash them first, so the update shows up as its own diff.

## 2. Fetch the Template

Fetch the template's history into the app's repository without adding a remote:

```sh
git fetch --no-tags https://github.com/ryangjchandler/laravel-zeroxide main
latest=$(git rev-parse FETCH_HEAD)
```

## 3. Find the Template Commit the App Is Based On

Read `template-commit` from `[package.metadata.zeroxide]` in `Cargo.toml`. This skill records it after every update.

If it's missing, the app has never been updated. Use the last template commit made before the app's first commit:

```sh
first=$(git log --reverse --format=%cI | head -1)
base=$(git rev-list -1 --before="$first" FETCH_HEAD)
```

Tell the developer which commit you picked (`git log -1 --format='%h %s (%cs)' $base`), because it's an estimate. If the app wasn't created from the template on GitHub, its first commit may be much later than its copy of the template. Ask the developer to confirm or give the right commit, and compare `git diff $base FETCH_HEAD --stat` with the app's files if they're unsure.

If `base` equals `latest`, the app is already up to date. Say so and stop.

## 4. Read What Changed

```sh
git log --reverse --format='%h %s' $base..FETCH_HEAD
git diff --stat $base FETCH_HEAD
```

Read the commit messages and the full diff before applying anything, so you know why each change was made.

## 5. Apply the Changes

Leave out the files that belong to the developer (`README.md`, `Cargo.lock`) and the template files the developer deleted, such as the example `inspire` command:

```sh
excludes=(':(exclude)README.md' ':(exclude)Cargo.lock')
for file in $(git diff --name-only --diff-filter=MD $base FETCH_HEAD); do
    [ -e "$file" ] || excludes+=(":(exclude)$file")
done

git diff $base FETCH_HEAD -- . "${excludes[@]}" | git apply --3way
```

`git apply --3way` stages each merged file. Where the developer and the template changed the same lines, it leaves conflict markers and exits non-zero. Resolve every conflict by keeping the developer's intent and adding the template's change. For example, keep their package name, `APP_NAME`, and extra configuration, and add the template's new settings around them. Find leftover markers with `git diff --check`.

Then review these by hand:

- Template changes to example code the developer replaced: carry the change over to their own code when it's a pattern every command should follow. Skip it otherwise.
- New files the template added, such as new examples: keep the ones the developer would want and delete the rest.
- `Cargo.toml` dependency changes: run `cargo update` for any added or bumped dependency. If `laravel-rust` changed version, follow the `upgrading-laravel-rust` skill from its step 3.

## 6. Record the New Base

Set the template commit in `Cargo.toml` so the next update starts from here:

```toml
[package.metadata.zeroxide]
template-commit = "<full value of $latest>"
```

## 7. Verify

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- list
```

Fix anything the update broke, and don't commit for the developer unless they ask.

## 8. Summarize

Tell the developer:

- The template range applied (`base` → `latest`, short hashes and dates) and whether `base` was recorded or estimated.
- Each template change that applied, in a sentence each, and the conflicts you resolved and how.
- The template changes you skipped and why, such as edits to examples they deleted.
- Anything they should check themselves, such as new `.env.example` settings to copy into their `.env`.
