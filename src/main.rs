use std::env;
use std::fs;
use std::process::ExitCode;

use tally::error::LedgerError;
use tally::{parser, report};

const USAGE: &str = "\
tally - a tiny plain-text double-entry ledger

USAGE:
    tally check    <journal>            validate the journal
    tally balance  <journal>            balance of every account
    tally register <journal> [account]  postings with a running total
    tally chart    <journal> [prefix]   bar chart (default prefix: Expenses)";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<String, LedgerError> {
    // Slice patterns: match on the shape of the argument list.
    let (command, path, extra) = match args {
        [command, path] => (command.as_str(), path, None),
        [command, path, extra] => (command.as_str(), path, Some(extra.as_str())),
        _ => return Err(LedgerError::Usage(USAGE.to_string())),
    };

    let text = fs::read_to_string(path).map_err(|source| LedgerError::Io {
        path: path.clone(),
        source,
    })?;
    let transactions = parser::parse(&text)?;

    match command {
        "check" => Ok(format!(
            "ok: {} transactions, all balanced\n",
            transactions.len()
        )),
        "balance" => Ok(report::balance(&transactions)),
        "register" => Ok(report::register(&transactions, extra.unwrap_or(""))),
        "chart" => Ok(report::chart(&transactions, extra.unwrap_or("Expenses"))),
        other => Err(LedgerError::Usage(format!(
            "unknown command '{other}'\n\n{USAGE}"
        ))),
    }
}
