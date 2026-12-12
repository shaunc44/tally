//! Turns journal text into validated transactions.
//!
//! The format:
//!
//! ```text
//! 2026-01-06 Groceries        ; a line starting at column 0 opens a transaction
//!     Expenses:Food   142.37  ; indented lines are postings
//!     Assets:Checking         ; one amount may be left blank
//! ```
//!
//! The core rule of double-entry bookkeeping is enforced here: every
//! transaction must sum to zero. Because bad data is rejected at the door,
//! the report code never has to wonder whether its input is sane.

use crate::error::LedgerError;
use crate::model::{Date, Posting, Transaction};
use crate::money::Money;

/// A transaction still being read. Amounts are `Option` because one posting
/// is allowed to leave its amount blank.
struct Draft {
    date: Date,
    description: String,
    line: usize,
    postings: Vec<(String, Option<Money>)>,
}

pub fn parse(input: &str) -> Result<Vec<Transaction>, LedgerError> {
    let mut transactions = Vec::new();
    let mut draft: Option<Draft> = None;

    for (index, raw) in input.lines().enumerate() {
        let line_no = index + 1;
        let line = strip_comment(raw);

        if line.trim().is_empty() {
            continue;
        }

        let indented = line.starts_with([' ', '\t']);
        if indented {
            let current = draft.as_mut().ok_or_else(|| {
                LedgerError::parse(line_no, "posting found before any transaction")
            })?;
            current.postings.push(parse_posting(line, line_no)?);
        } else {
            // A new header closes the transaction before it.
            if let Some(done) = draft.take() {
                transactions.push(finish(done)?);
            }
            draft = Some(parse_header(line, line_no)?);
        }
    }

    if let Some(done) = draft {
        transactions.push(finish(done)?);
    }
    Ok(transactions)
}

fn strip_comment(line: &str) -> &str {
    match line.find([';', '#']) {
        Some(i) => &line[..i],
        None => line,
    }
}

fn parse_header(line: &str, line_no: usize) -> Result<Draft, LedgerError> {
    let line = line.trim();
    let (date_text, description) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let date = date_text
        .parse()
        .map_err(|message: String| LedgerError::parse(line_no, message))?;
    Ok(Draft {
        date,
        description: description.trim().to_string(),
        line: line_no,
        postings: Vec::new(),
    })
}

fn parse_posting(line: &str, line_no: usize) -> Result<(String, Option<Money>), LedgerError> {
    let mut parts = line.split_whitespace();
    // The caller only passes non-blank lines, so there is always a first token.
    let account = parts.next().unwrap_or_default().to_string();
    let amount = match parts.next() {
        None => None,
        Some(text) => Some(
            text.parse::<Money>()
                .map_err(|e| LedgerError::parse(line_no, format!("bad amount '{text}': {e}")))?,
        ),
    };
    if let Some(extra) = parts.next() {
        return Err(LedgerError::parse(
            line_no,
            format!("unexpected '{extra}' after amount (account names cannot contain spaces)"),
        ));
    }
    Ok((account, amount))
}

/// Fill in the blank amount, if any, and check the transaction balances.
fn finish(draft: Draft) -> Result<Transaction, LedgerError> {
    if draft.postings.len() < 2 {
        return Err(LedgerError::parse(
            draft.line,
            format!(
                "transaction '{}' needs at least two postings",
                draft.description
            ),
        ));
    }

    let blanks = draft
        .postings
        .iter()
        .filter(|(_, amount)| amount.is_none())
        .count();
    if blanks > 1 {
        return Err(LedgerError::parse(
            draft.line,
            format!(
                "transaction '{}' has more than one blank amount",
                draft.description
            ),
        ));
    }

    let known_total: Money = draft
        .postings
        .iter()
        .filter_map(|(_, amount)| *amount)
        .sum();
    if blanks == 0 && !known_total.is_zero() {
        return Err(LedgerError::Unbalanced {
            line: draft.line,
            description: draft.description,
            off_by: known_total,
        });
    }

    let postings = draft
        .postings
        .into_iter()
        .map(|(account, amount)| Posting {
            account,
            amount: amount.unwrap_or(-known_total),
        })
        .collect();

    Ok(Transaction {
        date: draft.date,
        description: draft.description,
        postings,
        line: draft.line,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_simple_transaction() {
        let txs = parse("2026-01-06 Groceries\n  Expenses:Food 42.00\n  Assets:Checking -42.00\n")
            .unwrap();
        assert_eq!(txs.len(), 1);
        assert_eq!(txs[0].description, "Groceries");
        assert_eq!(txs[0].postings[1].amount, Money::from_cents(-4200));
    }

    #[test]
    fn infers_the_blank_amount() {
        let txs = parse("2026-01-06 Split\n  A 10.00\n  B 5.50\n  C\n").unwrap();
        assert_eq!(txs[0].postings[2].amount, Money::from_cents(-1550));
    }

    #[test]
    fn ignores_comments_and_blank_lines() {
        let txs = parse("; note\n\n2026-01-06 X ; why\n  A 1 # inline\n  B\n\n").unwrap();
        assert_eq!(txs.len(), 1);
        assert_eq!(txs[0].description, "X");
    }

    #[test]
    fn rejects_unbalanced_transactions() {
        let err = parse("2026-01-06 Oops\n  A 10.00\n  B -9.00\n").unwrap_err();
        match err {
            LedgerError::Unbalanced { line, off_by, .. } => {
                assert_eq!(line, 1);
                assert_eq!(off_by, Money::from_cents(100));
            }
            other => panic!("expected Unbalanced, got {other:?}"),
        }
    }

    #[test]
    fn rejects_two_blank_amounts() {
        assert!(parse("2026-01-06 X\n  A\n  B\n").is_err());
    }

    #[test]
    fn rejects_orphan_postings_and_single_postings() {
        assert!(parse("  A 1.00\n").is_err());
        assert!(parse("2026-01-06 X\n  A 0.00\n").is_err());
    }

    #[test]
    fn reports_the_line_of_a_bad_amount() {
        let err = parse("2026-01-06 X\n  A 1.00\n  B abc\n").unwrap_err();
        assert!(err.to_string().starts_with("line 3:"), "{err}");
    }
}
