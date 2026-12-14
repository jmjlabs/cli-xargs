# cli-xargs

A POSIX-inspired command builder and parallel process executor in Rust. Reads whitespace/quote-aware or NUL-delimited (`-0`) arguments from stdin, batches them with `-n` or substitutes placeholders with `-I`, and runs child processes across a bounded OS thread pool (`-P`).

---

## Architecture

```text
  stdin (bytes) --> [ parse_input_items() ] (NUL -0 or quote/escape-aware)
                            |
                            v
                    [ build_invocations() ] (-n batching or -I placeholder)
                            |
                            v
                    [ execute_batches() ] (bounded OS thread pool -P)
                            |
                            v
                    Exit Code: 0 (all ok) | 123 (child failed) | 127 (not found)
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Quote/NUL tokenizer, batch & placeholder builder, and bounded worker-pool process executor. |
| `src/main.rs` | `clap` CLI options (`-n`, `-P`, `-I`, `-0`, `-t`) with `trailing_var_arg` command capture. |
| `tests/cli.rs` | End-to-end subprocess tests for `-n` batching and `-I` placeholder replacement. |

---

## Design Decisions & Trade-Offs

- **Bounded OS Thread Pool Over Unbounded Spawning:** Spawning `min(max_procs, invocations.len())` worker threads pulling from a shared work queue avoids exhausting file descriptors or process limits on large inputs while requiring zero async runtime dependencies.
- **POSIX Exit Code Conventions:** Returns `0` when all invocations succeed, `123` if any invocation exits non-zero, and `127` if the target command cannot be found.
- **NUL-Delimited Mode (`-0`):** Pairs cleanly with `find -print0` so filenames containing spaces or quotes pass through verbatim.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Tokenize & Batch | `O(N)` | Single pass over stdin bytes. |
| Concurrency | `P` parallel workers | Linear speedup for I/O- or CPU-bound child commands. |

---

## Usage & Testing

```bash
cargo build --release
printf "a b c d\n" | ./target/release/cli-xargs -n 2 echo
printf "file1\nfile2\n" | ./target/release/cli-xargs -P 4 -I {} echo "processing {}"

make test && make lint
```

---

## Key Engineering Learnings

- **`trailing_var_arg = true` in clap:** Prevents flags belonging to the target command (e.g., `cli-xargs -n 2 ls -la`) from being intercepted by `cli-xargs` itself.
- **Pull-Based Work Queue:** Having workers pull the next batch from a shared iterator balances load automatically when child commands have uneven runtimes.
