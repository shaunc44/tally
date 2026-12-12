# tally

A tiny plain-text double-entry ledger for the terminal, written in Rust with
zero dependencies.

You keep your books in a text file. `tally` checks that every transaction
balances, then reports on it.

```text
$ tally chart examples/sample.journal
Expenses:Housing    ██████████████████████████████      1,850.00   83%
Expenses:Food       ███                                   203.87    9%
Expenses:Utilities  ██                                     96.10    4%
Expenses:Transport  █                                      48.75    2%
Expenses:Fun        █                                      18.00    1%
```

## Why I built it

I came to software from accounting and wanted a Rust-first project in a
domain I know well. Bookkeeping maps neatly onto what Rust is good at:
the rules are strict, and the compiler helps enforce them.

## Usage

```text
cargo run -- check    examples/sample.journal            # validate
cargo run -- balance  examples/sample.journal            # every account
cargo run -- register examples/sample.journal Assets     # running total
cargo run -- chart    examples/sample.journal Expenses   # bar chart
```

## Journal format

```text
2026-01-12 Dinner out         ; comments start with ; or #
    Expenses:Food       61.50
    Expenses:Fun        18.00
    Liabilities:CreditCard    ; one amount may be blank; tally infers it
```

Positive amounts are debits, negative amounts are credits, and every
transaction must sum to zero. If one does not, you get the line number and
how far off it is:

```text
error: line 14: transaction 'Groceries' does not balance (off by 1.00)
```

## Design decisions

- **Money is integer cents, never floats.** `0.1 + 0.2 != 0.3` in floating
  point. `Money` wraps an `i64` so sums are exact and money cannot be mixed
  up with other integers.
- **Validate at the boundary.** The parser rejects unbalanced or malformed
  transactions, so report code can assume its input is correct.
- **One error enum.** Every failure is a `LedgerError` variant, passed up
  with `?` and printed in exactly one place.
- **Logic in a library, I/O at the edge.** Reports return `String`s, which
  keeps them easy to test. `main.rs` only reads the file and prints.
- **No dependencies.** Argument parsing, dates and number formatting are
  done by hand, to learn the standard library first.

## Code map

| File | What it does | Rust ideas it exercises |
|------|--------------|-------------------------|
| `src/money.rs` | Exact money type | newtype, `FromStr`, `Display`, operator traits, closures |
| `src/model.rs` | `Date`, `Posting`, `Transaction` | structs, derived `Ord`, `let ... else` |
| `src/error.rs` | `LedgerError` | enums with data, `std::error::Error` |
| `src/parser.rs` | Text to validated transactions | `Option`/`Result`, `?`, borrowing (`&str`), ownership moves |
| `src/report.rs` | Balance, register, chart | iterators, `BTreeMap`, lifetimes, format specs |
| `src/main.rs` | CLI shell | slice patterns, `ExitCode` |

## Development

```text
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Roadmap

- [ ] `--from` / `--to` date filters on every report
- [ ] `tally income` : an income statement (Income minus Expenses)
- [ ] Monthly spending chart, one bar per month
- [ ] Collapse sub-accounts (`Expenses:Food:Groceries` rolls up into `Expenses:Food`)
- [ ] CSV import from a bank export
- [ ] Swap hand-rolled argument parsing for `clap` and compare
