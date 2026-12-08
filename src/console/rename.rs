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

    if root.join("README.md").exists() {
        let readme = read(root, "README.md")?;
        write(
            root,
            "README.md",
            &replace_line(&readme, "# Zeroxide", &format!("# {title}"), 1),
        )?;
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
