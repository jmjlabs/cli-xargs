use std::io::Cursor;

use wasm_bindgen::prelude::*;

use crate::{XargsOptions, build_invocations, parse_input_items};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Parses stdin items and builds concrete batched/replaced `cli-xargs` command invocations with simulated `-P` worker assignment.
#[wasm_bindgen]
pub fn plan_xargs(
    stdin_text: &str,
    command: &str,
    max_args: usize,
    max_procs: usize,
    replace_str: &str,
    null_delimited: bool,
    trace: bool,
) -> String {
    let normalized = if null_delimited {
        stdin_text.replace("\\0", "\0")
    } else {
        stdin_text.to_string()
    };
    let items =
        parse_input_items(Cursor::new(normalized.as_bytes()), null_delimited).unwrap_or_default();

    let mut parts: Vec<String> = command.split_whitespace().map(String::from).collect();
    let program = if parts.is_empty() {
        "echo".to_string()
    } else {
        parts.remove(0)
    };

    let opts = XargsOptions {
        program: program.clone(),
        base_args: parts,
        max_args: if max_args > 0 { Some(max_args) } else { None },
        max_procs: max_procs.max(1),
        replace_str: if replace_str.is_empty() {
            None
        } else {
            Some(replace_str.to_string())
        },
        null_delimited,
        trace,
    };

    let invocations = build_invocations(&items, &opts);
    let workers = opts.max_procs.min(invocations.len().max(1));
    let mut lines = Vec::new();
    for (idx, args) in invocations.iter().enumerate() {
        let worker_id = (idx % workers) + 1;
        let cmd_str = if args.is_empty() {
            program.clone()
        } else {
            format!("{program} {}", args.join(" "))
        };
        if trace {
            lines.push(format!("[worker #{worker_id}] + {cmd_str}"));
        } else {
            lines.push(cmd_str);
        }
    }

    let report = if lines.is_empty() {
        "(no input items)".to_string()
    } else {
        lines.join("\n")
    };

    format!(
        "{{\"items\":{},\"batches\":{},\"workers\":{},\"report\":\"{}\"}}",
        items.len(),
        invocations.len(),
        workers,
        escape_json(&report)
    )
}
