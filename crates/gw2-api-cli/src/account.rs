//! `wallet` and `materials`: account data joined with its static names, through
//! the typed client.

use std::collections::HashMap;

use anyhow::Result;
use tabled::settings::object::Columns;
use tabled::settings::{Alignment, Style};
use tabled::{Table, Tabled};

use gw2_api::Coin;
use gw2_api::client::Gw2Client;
use gw2_api::client::auth::Authenticated;

/// The wallet currency that holds coins (copper).
const COIN: u32 = 1;

#[derive(Tabled)]
struct WalletRow {
    #[tabled(rename = "Currency")]
    name: String,
    #[tabled(rename = "Amount")]
    amount: String,
}

/// Every wallet currency with its name, in the game's order. Coins show as gold,
/// silver and copper.
pub async fn print_wallet(client: &Gw2Client<Authenticated>) -> Result<()> {
    let (account, currencies) = (client.account(), client.currencies());
    let wallet = account.wallet();
    let (wallet, currencies) = tokio::try_join!(wallet.get(), currencies.all())?;
    let currencies: HashMap<_, _> = currencies.into_iter().map(|c| (c.id.clone(), c)).collect();

    let mut rows: Vec<(u32, WalletRow)> = wallet
        .into_iter()
        .map(|entry| {
            let currency = currencies.get(&entry.id);
            let amount = match entry.id.0 {
                COIN => Coin(entry.value).to_string(),
                _ => entry.value.to_string(),
            };
            let row = WalletRow {
                name: currency.map_or_else(|| format!("#{}", entry.id.0), |c| c.name.clone()),
                amount,
            };
            (currency.map_or(u32::MAX, |c| c.order), row)
        })
        .collect();
    rows.sort_by_key(|(order, _)| *order);

    let mut table = Table::new(rows.into_iter().map(|(_, row)| row));
    table
        .with(Style::sharp())
        .modify(Columns::single(1), Alignment::right());
    println!("{table}");
    Ok(())
}

#[derive(Tabled)]
struct MaterialRow {
    #[tabled(rename = "Material")]
    name: String,
    #[tabled(rename = "Count")]
    count: u32,
}

/// Material storage by category, in the game's order, with item names. Empty
/// slots only with `include_empty`.
pub async fn print_materials(client: &Gw2Client<Authenticated>, include_empty: bool) -> Result<()> {
    let (account, materials) = (client.account(), client.materials());
    let storage = account.materials();
    let (stored, categories) = tokio::try_join!(storage.get(), materials.all())?;
    let stored: Vec<_> = stored
        .into_iter()
        .filter(|m| include_empty || m.count > 0)
        .collect();
    let items: HashMap<_, _> = client
        .items()
        .get_many(stored.iter().map(|m| m.id.clone()))
        .await?
        .into_iter()
        .map(|item| (item.id, item.name))
        .collect();
    let counts: HashMap<_, _> = stored.iter().map(|m| (m.id.clone(), m.count)).collect();

    let mut categories = categories;
    categories.sort_by_key(|c| c.order);
    let mut total = 0u64;
    for category in &categories {
        // The category lists its items in storage order.
        let rows: Vec<MaterialRow> = category
            .items
            .iter()
            .filter_map(|id| {
                Some(MaterialRow {
                    name: items
                        .get(id)
                        .cloned()
                        .unwrap_or_else(|| format!("#{}", id.0)),
                    count: *counts.get(id)?,
                })
            })
            .collect();
        if rows.is_empty() {
            continue;
        }
        total += rows.iter().map(|r| u64::from(r.count)).sum::<u64>();
        let mut table = Table::new(rows);
        table
            .with(Style::sharp())
            .modify(Columns::single(1), Alignment::right());
        println!("{}\n{table}\n", category.name);
    }
    let held = counts.values().filter(|&&count| count > 0).count();
    println!("{held} materials, {total} items in material storage");
    Ok(())
}
