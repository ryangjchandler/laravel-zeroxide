use std::path::Path;

use laravel::ErrorContext as _;
use laravel::console::{Console, command};

/// Rename the application, then remove this command.
#[command("app:rename")]
async fn rename(
    /// The new package and binary name, such as `acme`.
    name: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let name = match name {
        Some(name) => name,
        None => {
            console
                .ask("What should the application be called?")
                .placeholder("acme")
                .required(true)
                .validate(|name: &String| validate(name))
                .await?
        }
    };

    if let Err(message) = validate(&name) {
        console.error(message);

        return Ok(1);
    }

    // Edit the project this binary was built from, wherever it runs...
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = read(root, "Cargo.toml")?;
    let Some(current) = package_name(&manifest) else {
        console.error("Couldn't find the package name in `Cargo.toml`.");

        return Ok(1);
    };
    let title = title(&name);

    write(
        root,
        "Cargo.toml",
        &replace_line(
            &manifest,
            &format!("name = \"{current}\""),
            &format!("name = \"{name}\""),
            1,
        ),
    )?;

    if root.join("Cargo.lock").exists() {
        let lock = read(root, "Cargo.lock")?;
        write(
            root,
            "Cargo.lock",
            &replace_line(
                &lock,
                &format!("name = \"{current}\""),
                &format!("name = \"{name}\""),
                usize::MAX,
            ),
        )?;
    }

    for file in [".env.example", ".env"] {
        if root.join(file).exists() {
            let env = read(root, file)?;
            write(
                root,
                file,
                &replace_prefixed(&env, "APP_NAME=", &format!("APP_NAME={}", env_value(&title))),
            )?;
        }
    }

    for file in documents(root)? {
        let document = read(root, &file)?;
        write(root, &file, &rename_mentions(&document, &name, &title))?;
    }

    remove_self(root)?;

    console.success(format!("Renamed the application to `{name}`."));
    console.note(
        "Next steps",
        format!(
            "The `app:rename` command has removed itself. Run `cargo run` to rebuild `{name}`, then commit the changes."
        ),
    );

    Ok(0)
}

fn validate(name: &str) -> Result<(), &'static str> {
    if name.is_empty() || name.len() > 64 {
        return Err("Use between 1 and 64 characters.");
    }

    if !name.starts_with(|character: char| character.is_ascii_alphabetic()) {
        return Err("Start the name with a letter.");
    }

    if !name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err("Use only letters, numbers, `-`, and `_`.");
    }

    if name == "app" {
        return Err("`app` is the library's name, so choose another.");
    }

    if name == "zeroxide" {
        return Err("`zeroxide` is the framework crate's name, so choose another.");
    }

    Ok(())
}

fn package_name(manifest: &str) -> Option<&str> {
    manifest
        .lines()
        .skip_while(|line| line.trim() != "[package]")
        .find_map(|line| line.trim().strip_prefix("name = \"")?.strip_suffix('"'))
}

/// `acme-cli` becomes `Acme Cli`...
fn title(name: &str) -> String {
    name.split(['-', '_'])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut characters = word.chars();
            characters.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + characters.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The README, `AGENTS.md`, and every page in `docs/` that exist...
fn documents(root: &Path) -> laravel::Result<Vec<String>> {
    let mut documents: Vec<String> = ["README.md", "AGENTS.md"]
        .into_iter()
        .filter(|file| root.join(file).exists())
        .map(String::from)
        .collect();

    if root.join("docs").is_dir() {
        let mut pages: Vec<String> = std::fs::read_dir(root.join("docs"))
            .context("failed to read `docs`")?
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|file| file.ends_with(".md"))
            .map(|file| format!("docs/{file}"))
            .collect();
        pages.sort();
        documents.extend(pages);
    }

    Ok(documents)
}

/// Name the app where a document names it, keeping mentions of the Zeroxide template itself, and
/// drop the instructions for this command...
fn rename_mentions(contents: &str, name: &str, title: &str) -> String {
    let contents = without_rename_instructions(contents);
    let contents = replace_word(&contents, "Zeroxide", title, |rest| {
        rest.starts_with(" template") || rest.starts_with(" repository")
    });

    replace_word(&contents, "acme", name, |_| false)
}

fn without_rename_instructions(contents: &str) -> String {
    let mut skipping = false;
    let mut after_block = false;

    contents
        .split_inclusive('\n')
        .filter(|line| {
            let text = line.trim();
            let blank_after_block = std::mem::take(&mut after_block) && text.is_empty();

            if text == "<!-- app:rename -->" {
                skipping = true;
            } else if text == "<!-- /app:rename -->" {
                skipping = false;
                after_block = true;
                return false;
            }

            !skipping && !blank_after_block && !text.contains("src/console/rename.rs")
        })
        .collect()
}

/// Replace `word` where it stands alone, unless `keep` matches the text after it...
fn replace_word(contents: &str, word: &str, to: &str, keep: impl Fn(&str) -> bool) -> String {
    let is_word = |character: char| character.is_ascii_alphanumeric() || matches!(character, '-' | '_');
    let mut result = String::with_capacity(contents.len());
    let mut rest = contents;

    while let Some(index) = rest.find(word) {
        result.push_str(&rest[..index]);
        let after = &rest[index + word.len()..];

        if result.ends_with(is_word) || after.starts_with(is_word) || keep(after) {
            result.push_str(word);
        } else {
            result.push_str(to);
        }

        rest = after;
    }

    result.push_str(rest);
    result
}

fn env_value(value: &str) -> String {
    if value.contains(' ') {
        format!("\"{value}\"")
    } else {
        value.to_owned()
    }
}

fn replace_line(contents: &str, from: &str, to: &str, limit: usize) -> String {
    let mut replaced = 0;

    map_lines(contents, |line| {
        if replaced < limit && line == from {
            replaced += 1;
            to.to_owned()
        } else {
            line.to_owned()
        }
    })
}

fn replace_prefixed(contents: &str, prefix: &str, to: &str) -> String {
    map_lines(contents, |line| {
        if line.starts_with(prefix) {
            to.to_owned()
        } else {
            line.to_owned()
        }
    })
}

fn map_lines(contents: &str, mut map: impl FnMut(&str) -> String) -> String {
    contents
        .split_inclusive('\n')
        .map(|line| {
            let (text, ending) = line.strip_suffix('\n').map_or((line, ""), |text| (text, "\n"));
            map(text) + ending
        })
        .collect()
}

/// Delete this file and its `mod` line, so the command only ever runs once...
fn remove_self(root: &Path) -> laravel::Result<()> {
    let module = read(root, "src/console/mod.rs")?;
    let kept: String = module
        .split_inclusive('\n')
        .filter(|line| line.trim() != "mod rename;")
        .collect();
    write(root, "src/console/mod.rs", &kept)?;

    std::fs::remove_file(root.join("src/console/rename.rs")).context("failed to delete `src/console/rename.rs`")
}

fn read(root: &Path, file: &str) -> laravel::Result<String> {
    std::fs::read_to_string(root.join(file)).with_context(|| format!("failed to read `{file}`"))
}

fn write(root: &Path, file: &str, contents: &str) -> laravel::Result<()> {
    std::fs::write(root.join(file), contents).with_context(|| format!("failed to write `{file}`"))
}
