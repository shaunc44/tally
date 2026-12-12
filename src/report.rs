//! Reports. Each function takes transactions and returns a `String`, so the
//! logic is easy to test and `main` decides where the text goes.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::model::Transaction;
use crate::money::Money;

const BAR_WIDTH: usize = 30;

/// Net balance per account. A `BTreeMap` keeps accounts sorted by name,
/// which groups `Assets:*`, `Expenses:*` and so on together.
pub fn balances(transactions: &[Transaction]) -> BTreeMap<&str, Money> {
    let mut totals = BTreeMap::new();
    for posting in transactions.iter().flat_map(|t| &t.postings) {
        *totals
            .entry(posting.account.as_str())
            .or_insert(Money::ZERO) += posting.amount;
    }
    totals
}

pub fn balance(transactions: &[Transaction]) -> String {
    let totals = balances(transactions);
    let mut out = String::new();
    for (account, amount) in &totals {
        writeln!(out, "{amount:>14}  {account}").unwrap();
    }
    let sum: Money = totals.values().copied().sum();
    writeln!(out, "{}", "-".repeat(14)).unwrap();
    writeln!(out, "{sum:>14}").unwrap();
    out
}

/// Every posting to accounts starting with `filter`, with a running total.
pub fn register(transactions: &[Transaction], filter: &str) -> String {
    let mut sorted: Vec<&Transaction> = transactions.iter().collect();
    sorted.sort_by_key(|t| t.date); // stable: same-day entries keep file order

    let mut out = String::new();
    let mut running = Money::ZERO;
    for tx in sorted {
        for posting in tx.postings.iter().filter(|p| p.account.starts_with(filter)) {
            running += posting.amount;
            writeln!(
                out,
                "{}  {:<22.22}  {:<24.24}  {:>12}  {:>12}",
                tx.date, tx.description, posting.account, posting.amount, running
            )
            .unwrap();
        }
    }
    if out.is_empty() {
        writeln!(out, "no postings match '{filter}'").unwrap();
    }
    out
}

/// Horizontal bar chart of accounts starting with `prefix`, largest first.
pub fn chart(transactions: &[Transaction], prefix: &str) -> String {
    let mut rows: Vec<(&str, Money)> = balances(transactions)
        .into_iter()
        .filter(|(account, amount)| account.starts_with(prefix) && !amount.is_zero())
        .collect();
    rows.sort_by_key(|&(_, amount)| std::cmp::Reverse(amount.abs()));

    let Some(largest) = rows.first().map(|&(_, amount)| amount.abs().cents()) else {
        return format!("no balances under '{prefix}'\n");
    };
    let total: i64 = rows.iter().map(|&(_, amount)| amount.abs().cents()).sum();
    let label_width = rows
        .iter()
        .map(|(account, _)| account.len())
        .max()
        .unwrap_or(0);

    let mut out = String::new();
    for (account, amount) in rows {
        let cents = amount.abs().cents();
        // Integer maths, rounding to nearest; any non-zero row gets one block.
        let bar_len = ((cents * BAR_WIDTH as i64 + largest / 2) / largest).max(1) as usize;
        let percent = (cents * 100 + total / 2) / total;
        writeln!(
            out,
            "{account:<label_width$}  {bar:<BAR_WIDTH$}  {amount:>12}  {percent:>3}%",
            bar = "█".repeat(bar_len),
        )
        .unwrap();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    const JOURNAL: &str = "\
2026-01-02 Rent
    Expenses:Housing   1000.00
    Assets:Checking
2026-01-01 Opening
    Assets:Checking    3000.00
    Equity:Opening
2026-01-03 Food
    Expenses:Food       250.00
    Assets:Checking
";

    #[test]
    fn balances_sum_to_zero() {
        let txs = parse(JOURNAL).unwrap();
        let totals = balances(&txs);
        assert_eq!(totals["Assets:Checking"], Money::from_cents(175_000));
        assert_eq!(totals.values().copied().sum::<Money>(), Money::ZERO);
    }

    #[test]
    fn register_is_chronological_with_running_total() {
        let txs = parse(JOURNAL).unwrap();
        let text = register(&txs, "Assets");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("2026-01-01"));
        assert!(lines[2].ends_with("1,750.00"));
    }

    #[test]
    fn chart_scales_bars_to_the_largest_row() {
        let txs = parse(JOURNAL).unwrap();
        let text = chart(&txs, "Expenses");
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines[0].starts_with("Expenses:Housing"));
        assert_eq!(lines[0].matches('█').count(), 30);
        assert_eq!(lines[1].matches('█').count(), 8); // 250/1000 of 30, rounded
        assert!(lines[0].ends_with(" 80%"));
        assert!(lines[1].ends_with(" 20%"));
    }

    #[test]
    fn chart_handles_no_matches() {
        let txs = parse(JOURNAL).unwrap();
        assert!(chart(&txs, "Nope").contains("no balances"));
    }
}
