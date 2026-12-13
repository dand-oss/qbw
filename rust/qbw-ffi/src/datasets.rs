//! The datasets a caller can ask for, each serialized to JSON.
//!
//! - `company`: who the company is and which QuickBooks wrote the file.
//! - `accounts`, `classes`, `names`: the lists, each entry with its
//!   QuickBooks ListID.
//! - `ledger`: every transaction that posts, with its TxnID and its postings
//!   in the company's currency and the account's.
//!
//! A ListID or TxnID is the record's number in hexadecimal, a dash and the
//! moment the record was made, as QuickBooks writes them (an account's and a
//! class's number is offset by `0x8000_0000`). It is `null` for a record
//! whose file does not keep that moment; a caller keyed on ids must refuse it.

use std::collections::BTreeMap;

use qbw::ledger::PostingSource;
use qbw::sa17::Value;
use qbw::{Company, LeftOut, Origin, UnixTime};
use serde::Serialize;

/// An open company file.
pub struct Opened {
    company: Company,
}

/// Opens the company file at `path`.
pub(crate) fn open(path: &str) -> Result<Opened, String> {
    let company = Company::open(path).map_err(|err| format!("cannot open {path}: {err}"))?;
    Ok(Opened { company })
}

/// The dataset `name` of `opened`, as JSON.
pub(crate) fn json(opened: &Opened, name: &str) -> Result<String, String> {
    let company = &opened.company;
    let text = match name {
        "company" => to_json(&company_info(company)?),
        "accounts" => to_json(&accounts(company)?),
        "classes" => to_json(&classes(company)?),
        "names" => to_json(&names(company)?),
        "ledger" => to_json(&ledger(company)?),
        other => Err(format!("there is no dataset named {other:?}")),
    }?;
    Ok(text)
}

fn to_json(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_string(value).map_err(|err| format!("cannot write JSON: {err}"))
}

fn read_error(what: &str, err: &qbw::Error) -> String {
    format!("cannot read the {what}: {err}")
}

/// Refuses a dataset that the file could not give in full.
fn whole(what: &str, left_out: LeftOut) -> Result<(), String> {
    if left_out.is_nothing() {
        Ok(())
    } else {
        Err(format!(
            "the {what} could not be read in full: {left_out:?}"
        ))
    }
}

/// A list entry's or transaction's QuickBooks id.
/// `None` when the file does not keep the moment the record was made, which
/// no file QuickBooks writes lacks.
fn quickbooks_id(number: i64, created: Option<i64>) -> Option<String> {
    created.map(|created| format!("{number:X}-{created}"))
}

const LIST_OFFSET: i64 = 0x8000_0000;

/// The moment the class at `origin` was made, which its typed record leaves
/// out, or `None` when the file does not keep it.
fn row_created(company: &Company, origin: Origin) -> Result<Option<i64>, String> {
    let row = company
        .stored_row(origin)
        .map_err(|err| read_error("stored row", &err))?
        .ok_or_else(|| format!("there is no row at {origin}"))?;
    let found = row
        .columns()
        .names()
        .zip(row.values())
        .find(|(name, _)| *name == "timestamp_tms")
        .map(|(_, value)| value);
    match found {
        Some(Value::Integer(seconds)) => i64::try_from(*seconds)
            .map(Some)
            .map_err(|_| format!("the row at {origin} has a timestamp out of range")),
        _ => Ok(None),
    }
}

#[derive(Serialize)]
struct CompanyInfo {
    name: String,
    year: Option<i32>,
    update: Option<i32>,
    edition: Option<String>,
}

fn company_info(company: &Company) -> Result<CompanyInfo, String> {
    let info = company
        .info()
        .map_err(|err| read_error("company information", &err))?;
    whole("company information", info.left_out)?;
    Ok(CompanyInfo {
        name: info.name.clone(),
        year: info.version.year,
        update: info.version.update,
        edition: info.version.edition.clone(),
    })
}

#[derive(Serialize)]
struct Account {
    id: i64,
    list_id: Option<String>,
    name: String,
    full_name: String,
    parent_id: Option<i64>,
    number: Option<String>,
    account_type: String,
    currency_id: i64,
    is_active: bool,
}

fn accounts(company: &Company) -> Result<Vec<Account>, String> {
    let list = company
        .accounts()
        .map_err(|err| read_error("accounts", &err))?;
    whole("accounts", list.left_out())?;
    list.iter()
        .map(|account| {
            let id = i64::from(account.id.number());
            let created = account.created.map(UnixTime::seconds);
            Ok(Account {
                id,
                list_id: quickbooks_id(LIST_OFFSET + id, created),
                name: account.name.clone(),
                full_name: list
                    .full_name(account.id)
                    .unwrap_or(&account.name)
                    .to_owned(),
                parent_id: account.parent.map(|parent| i64::from(parent.number())),
                number: account.number.clone(),
                account_type: account.account_type.to_string(),
                currency_id: i64::from(account.currency.number()),
                is_active: account.is_active,
            })
        })
        .collect()
}

#[derive(Serialize)]
struct Class {
    id: i64,
    list_id: Option<String>,
    full_name: String,
    parent_id: Option<i64>,
    is_active: bool,
}

fn classes(company: &Company) -> Result<Vec<Class>, String> {
    let list = company
        .classes()
        .map_err(|err| read_error("classes", &err))?;
    whole("classes", list.left_out())?;
    list.iter()
        .map(|class| {
            let id = i64::from(class.id.number());
            let created = row_created(company, class.origin)?;
            Ok(Class {
                id,
                list_id: quickbooks_id(LIST_OFFSET + id, created),
                full_name: list.full_name(class.id).unwrap_or(&class.name).to_owned(),
                parent_id: class.parent.map(|parent| i64::from(parent.number())),
                is_active: class.is_active,
            })
        })
        .collect()
}

#[derive(Serialize)]
struct Name {
    id: i64,
    list_id: Option<String>,
    kind: &'static str,
    full_name: String,
    is_active: bool,
}

fn names(company: &Company) -> Result<Vec<Name>, String> {
    let directory = company.names().map_err(|err| read_error("names", &err))?;
    whole("names", directory.left_out())?;
    let full = |id: qbw::NameId, own: &str| directory.full_name(id).unwrap_or(own).to_owned();
    let mut found = Vec::with_capacity(directory.len());
    for entry in directory.customers().iter() {
        found.push(Name {
            id: i64::from(entry.id.number()),
            list_id: entry.list_id.clone(),
            kind: "customer",
            full_name: full(entry.id, &entry.name),
            is_active: entry.is_active,
        });
    }
    for entry in directory.vendors().iter() {
        found.push(Name {
            id: i64::from(entry.id.number()),
            list_id: entry.list_id.clone(),
            kind: "vendor",
            full_name: full(entry.id, &entry.name),
            is_active: entry.is_active,
        });
    }
    for entry in directory.employees().iter() {
        found.push(Name {
            id: i64::from(entry.id.number()),
            list_id: entry.list_id.clone(),
            kind: "employee",
            full_name: full(entry.id, &entry.name),
            is_active: entry.is_active,
        });
    }
    for entry in directory.other_names().iter() {
        found.push(Name {
            id: i64::from(entry.id.number()),
            list_id: entry.list_id.clone(),
            kind: "other",
            full_name: full(entry.id, &entry.name),
            is_active: entry.is_active,
        });
    }
    Ok(found)
}

#[derive(Serialize)]
struct Transaction {
    id: i64,
    txn_id: Option<String>,
    kind: String,
    kind_code: i64,
    date: String,
    number: Option<String>,
    name_id: Option<i64>,
    postings: Vec<Posting>,
}

#[derive(Serialize)]
struct Posting {
    line_id: i64,
    source: String,
    account_id: i64,
    home_amount: String,
    amount: String,
    line_role: Option<String>,
    line_name_id: Option<i64>,
    class_id: Option<i64>,
    customer_id: Option<i64>,
    vendor_id: Option<i64>,
    item_id: Option<i64>,
}

/// The name of what a posting comes from, as the Python binding writes it.
fn source_name(source: PostingSource) -> &'static str {
    match source {
        PostingSource::OwnLine => "own_line",
        PostingSource::Line => "line",
        PostingSource::StockValue => "stock_value",
        PostingSource::CostOfGoodsSold => "cost_of_goods_sold",
        _ => "other_stock",
    }
}

fn ledger(company: &Company) -> Result<Vec<Transaction>, String> {
    let ledger = company.ledger().map_err(|err| read_error("ledger", &err))?;
    whole("ledger", ledger.left_out())?;
    let mut by_transaction: BTreeMap<i64, Vec<qbw::ledger::Posting>> = BTreeMap::new();
    for posting in ledger.postings() {
        by_transaction
            .entry(i64::from(posting.transaction.number()))
            .or_default()
            .push(posting);
    }
    by_transaction
        .into_iter()
        .map(|(id, postings)| transaction(company, id, &postings))
        .collect()
}

fn transaction(
    company: &Company,
    id: i64,
    postings: &[qbw::ledger::Posting],
) -> Result<Transaction, String> {
    let first = postings
        .first()
        .ok_or_else(|| format!("transaction {id} has no postings"))?;
    let header = company
        .transaction(first.transaction)
        .map_err(|err| read_error("transaction", &err))?
        .ok_or_else(|| {
            format!("the ledger posts transaction {id}, which the file does not have")
        })?;
    whole(&format!("transaction {id}"), header.left_out())?;
    let created = header.created.map(UnixTime::seconds);
    let postings = postings
        .iter()
        .map(|posting| {
            let line = header.lines.iter().find(|line| line.id == posting.line);
            Posting {
                line_id: i64::from(posting.line.number()),
                source: source_name(posting.source).to_owned(),
                account_id: i64::from(posting.account.number()),
                home_amount: posting.home_amount.amount().to_string(),
                amount: posting.amount.amount().to_string(),
                line_role: line.map(|line| line.role.to_string()),
                line_name_id: line
                    .and_then(|line| line.name)
                    .map(|name| i64::from(name.number())),
                class_id: line
                    .and_then(|line| line.class)
                    .map(|class| i64::from(class.number())),
                customer_id: posting.customer.map(|name| i64::from(name.number())),
                vendor_id: posting.vendor.map(|name| i64::from(name.number())),
                item_id: posting.item.map(|item| i64::from(item.number())),
            }
        })
        .collect();
    Ok(Transaction {
        id,
        txn_id: quickbooks_id(id, created),
        kind: header.kind.to_string(),
        kind_code: header.kind.code(),
        date: header.date.to_string(),
        number: header.number.clone(),
        name_id: header.name.map(|name| i64::from(name.number())),
        postings,
    })
}
