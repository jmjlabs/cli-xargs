use std::io::{self, Read};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone)]
pub struct XargsOptions {
    pub program: String,
    pub base_args: Vec<String>,
    pub max_args: Option<usize>,
    pub max_procs: usize,
    pub replace_str: Option<String>,
    pub null_delimited: bool,
    pub trace: bool,
}

/// Parses stdin into argument tokens (NUL-delimited with -0, or whitespace/quote-aware).
pub fn parse_input_items<R: Read>(mut reader: R, null_delimited: bool) -> io::Result<Vec<String>> {
    let mut raw = Vec::new();
    reader.read_to_end(&mut raw)?;

    if null_delimited {
        let items = raw
            .split(|&b| b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).into_owned())
            .collect();
        return Ok(items);
    }

    let text = String::from_utf8_lossy(&raw);
    let mut items = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    let mut quote: Option<char> = None;

    while let Some(ch) = chars.next() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else {
                current.push(ch);
            }
            continue;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            '\\' => {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    items.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        items.push(current);
    }
    Ok(items)
}

/// Builds the list of concrete argument vectors to invoke.
pub fn build_invocations(items: &[String], opts: &XargsOptions) -> Vec<Vec<String>> {
    if items.is_empty() {
        return Vec::new();
    }

    if let Some(placeholder) = &opts.replace_str {
        return items
            .iter()
            .map(|item| {
                opts.base_args
                    .iter()
                    .map(|arg| arg.replace(placeholder, item))
                    .collect()
            })
            .collect();
    }

    let chunk_size = opts.max_args.unwrap_or(items.len()).max(1);
    items
        .chunks(chunk_size)
        .map(|chunk| {
            let mut args = opts.base_args.clone();
            args.extend(chunk.iter().cloned());
            args
        })
        .collect()
}

/// Executes command batches using a bounded worker thread pool (`-P`).
pub fn execute_batches(invocations: Vec<Vec<String>>, opts: &XargsOptions) -> i32 {
    if invocations.is_empty() {
        return 0;
    }

    let workers = opts.max_procs.max(1).min(invocations.len());
    let queue = Arc::new(Mutex::new(invocations.into_iter()));
    let exit_code = Arc::new(Mutex::new(0i32));

    let mut handles = Vec::with_capacity(workers);
    for _ in 0..workers {
        let q = Arc::clone(&queue);
        let code_lock = Arc::clone(&exit_code);
        let program = opts.program.clone();
        let trace = opts.trace;

        handles.push(thread::spawn(move || {
            loop {
                let next_args = {
                    let mut guard = q.lock().unwrap();
                    guard.next()
                };
                let Some(args) = next_args else { break };

                if trace {
                    eprintln!("{} {}", program, args.join(" "));
                }

                match Command::new(&program).args(&args).status() {
                    Ok(status) => {
                        if !status.success() {
                            let mut c = code_lock.lock().unwrap();
                            *c = 123;
                        }
                    }
                    Err(err) => {
                        eprintln!("cli-xargs: {program}: {err}");
                        let mut c = code_lock.lock().unwrap();
                        *c = 127;
                    }
                }
            }
        }));
    }

    for h in handles {
        let _ = h.join();
    }

    *exit_code.lock().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parses_whitespace_quoted_and_nul_inputs() {
        let items = parse_input_items(Cursor::new("a \"b c\" d\n"), false).unwrap();
        assert_eq!(items, vec!["a", "b c", "d"]);

        let nul_items = parse_input_items(Cursor::new(b"one two\0three\0"), true).unwrap();
        assert_eq!(nul_items, vec!["one two", "three"]);
    }

    #[test]
    fn builds_batched_and_replaced_invocations() {
        let items = vec!["f1".into(), "f2".into(), "f3".into()];
        let batched = build_invocations(
            &items,
            &XargsOptions {
                program: "echo".into(),
                base_args: vec!["-n".into()],
                max_args: Some(2),
                max_procs: 1,
                replace_str: None,
                null_delimited: false,
                trace: false,
            },
        );
        assert_eq!(batched, vec![vec!["-n", "f1", "f2"], vec!["-n", "f3"]]);

        let replaced = build_invocations(
            &items[..2],
            &XargsOptions {
                program: "cp".into(),
                base_args: vec!["{}".into(), "{}.bak".into()],
                max_args: None,
                max_procs: 1,
                replace_str: Some("{}".into()),
                null_delimited: false,
                trace: false,
            },
        );
        assert_eq!(replaced, vec![vec!["f1", "f1.bak"], vec!["f2", "f2.bak"]]);
    }
}
