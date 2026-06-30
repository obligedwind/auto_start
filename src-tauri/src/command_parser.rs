use std::path::Path;

#[derive(Debug, Clone)]
pub struct ParsedCommand {
    pub target_path: String,
    pub args: Vec<String>,
    pub working_directory: String,
}

pub fn parse_startup_command(raw_command: &str) -> ParsedCommand {
    let expanded = expand_environment(raw_command.trim());
    let (target_path, remainder) = split_executable_and_args(&expanded);
    let args = split_args(remainder);
    let working_directory = Path::new(&target_path)
        .parent()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_default();

    ParsedCommand {
        target_path,
        args,
        working_directory,
    }
}

pub fn expand_environment(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();

    while let Some(char) = chars.next() {
        if char != '%' {
            output.push(char);
            continue;
        }

        let mut key = String::new();
        while let Some(next) = chars.next() {
            if next == '%' {
                break;
            }
            key.push(next);
        }

        if key.is_empty() {
            output.push('%');
        } else if let Ok(value) = std::env::var(&key) {
            output.push_str(&value);
        } else {
            output.push('%');
            output.push_str(&key);
            output.push('%');
        }
    }

    output
}

fn split_executable_and_args(command: &str) -> (String, &str) {
    if let Some(stripped) = command.strip_prefix('"') {
        if let Some(end_quote) = stripped.find('"') {
            let target = stripped[..end_quote].to_string();
            let args = stripped[end_quote + 1..].trim();
            return (target, args);
        }
    }

    let lower = command.to_ascii_lowercase();
    if let Some(exe_end) = lower.find(".exe") {
        let end = exe_end + 4;
        return (command[..end].trim().to_string(), command[end..].trim());
    }

    let mut parts = command.splitn(2, char::is_whitespace);
    let target = parts.next().unwrap_or_default().trim().to_string();
    let args = parts.next().unwrap_or_default().trim();
    (target, args)
}

fn split_args(args: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut current = String::new();
    let mut quoted = false;

    for char in args.chars() {
        match char {
            '"' => quoted = !quoted,
            value if value.is_whitespace() && !quoted => {
                if !current.is_empty() {
                    values.push(std::mem::take(&mut current));
                }
            }
            value => current.push(value),
        }
    }

    if !current.is_empty() {
        values.push(current);
    }

    values
}
