use std::io;
use std::process::ExitCode;

use clap::Parser;
use cli_xargs::{XargsOptions, build_invocations, execute_batches, parse_input_items};

#[derive(Parser, Debug)]
#[command(
    name = "cli-xargs",
    version,
    about = "Build and execute command lines from standard input"
)]
struct Cli {
    /// Use at most MAX_ARGS arguments per command line
    #[arg(short = 'n', long = "max-args")]
    max_args: Option<usize>,

    /// Run up to MAX_PROCS processes in parallel
    #[arg(short = 'P', long = "max-procs", default_value_t = 1)]
    max_procs: usize,

    /// Replace occurrences of REPLACE_STR in initial arguments with each input item
    #[arg(short = 'I', long = "replace")]
    replace_str: Option<String>,

    /// Input items are terminated by a null character instead of whitespace
    #[arg(short = '0', long = "null")]
    null_delimited: bool,

    /// Print commands on stderr before executing
    #[arg(short = 't', long = "verbose")]
    trace: bool,

    /// Command and initial arguments (defaults to 'echo')
    #[arg(trailing_var_arg = true)]
    command: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let (program, base_args) = if cli.command.is_empty() {
        ("echo".to_string(), Vec::new())
    } else {
        (cli.command[0].clone(), cli.command[1..].to_vec())
    };

    let opts = XargsOptions {
        program,
        base_args,
        max_args: cli.max_args,
        max_procs: cli.max_procs,
        replace_str: cli.replace_str,
        null_delimited: cli.null_delimited,
        trace: cli.trace,
    };

    let stdin = io::stdin();
    let items = match parse_input_items(stdin.lock(), opts.null_delimited) {
        Ok(i) => i,
        Err(err) => {
            eprintln!("cli-xargs: stdin: {err}");
            return ExitCode::FAILURE;
        }
    };

    let invocations = build_invocations(&items, &opts);
    let code = execute_batches(invocations, &opts);
    ExitCode::from(code as u8)
}
