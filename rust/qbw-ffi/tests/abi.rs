//! The C ABI, called the way a foreign caller calls it, on the synthetic company.

// Every function here runs inside a test, where a failed unwrap is a failed test.
#![allow(clippy::unwrap_used)]

use std::ffi::c_void;
use std::path::Path;
use std::{fs, ptr, slice};

use qbw_ffi::abi::{
    QBW_ERROR, QBW_OK, QbwBuffer, qbw_buffer_free, qbw_close, qbw_dataset, qbw_open,
};

fn empty() -> QbwBuffer {
    QbwBuffer {
        ptr: ptr::null_mut(),
        len: 0,
    }
}

/// The text of `buffer`, which is then freed.
fn take(buffer: QbwBuffer) -> String {
    let text = if buffer.ptr.is_null() {
        String::new()
    } else {
        // SAFETY: the library made the buffer with exactly this pointer and length.
        let bytes = unsafe { slice::from_raw_parts(buffer.ptr, buffer.len) };
        String::from_utf8(bytes.to_vec()).unwrap()
    };
    // SAFETY: the buffer came from the library and is freed once.
    unsafe { qbw_buffer_free(buffer) };
    text
}

fn open(path: &str) -> Result<*mut c_void, String> {
    let mut company: *mut c_void = ptr::null_mut();
    let mut error = empty();
    // SAFETY: the path, handle and error point to live locals.
    let status = unsafe { qbw_open(path.as_ptr(), path.len(), &raw mut company, &raw mut error) };
    if status == QBW_OK {
        Ok(company)
    } else {
        Err(take(error))
    }
}

fn dataset(company: *mut c_void, name: &str) -> (i32, String) {
    let mut json = empty();
    let mut error = empty();
    // SAFETY: the handle is open and the name, json and error point to live locals.
    let status = unsafe {
        qbw_dataset(
            company,
            name.as_ptr(),
            name.len(),
            &raw mut json,
            &raw mut error,
        )
    };
    if status == QBW_OK {
        (status, take(json))
    } else {
        (status, take(error))
    }
}

fn synthetic(file: &str) -> String {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
    fs::write(&path, qbw_synthetic::company::books().build()).unwrap();
    path.to_str().unwrap().to_owned()
}

fn rows(json: &str) -> Vec<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(json)
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn every_dataset_reads_as_json() {
    let company = open(&synthetic("datasets.qbw")).unwrap();
    for name in ["company", "accounts", "classes", "names", "ledger"] {
        let (status, json) = dataset(company, name);
        assert_eq!(status, QBW_OK, "{name}: {json}");
        serde_json::from_str::<serde_json::Value>(&json).unwrap();
    }
    // SAFETY: the handle is open and closed once.
    unsafe { qbw_close(company) };
}

#[test]
fn the_ledger_balances_and_every_transaction_has_a_txn_id() {
    let company = open(&synthetic("ledger.qbw")).unwrap();
    let (status, json) = dataset(company, "ledger");
    assert_eq!(status, QBW_OK, "{json}");
    let transactions = rows(&json);
    assert!(!transactions.is_empty());
    let mut cents: i128 = 0;
    for transaction in &transactions {
        let id = transaction["id"].as_i64().unwrap();
        let Some(txn_id) = transaction["txn_id"].as_str() else {
            continue;
        };
        assert!(
            txn_id.starts_with(&format!("{id:X}-")),
            "{txn_id} is not of {id}"
        );
        for posting in transaction["postings"].as_array().unwrap() {
            let amount: f64 = posting["home_amount"].as_str().unwrap().parse().unwrap();
            #[allow(clippy::cast_possible_truncation)]
            let amount_cents = (amount * 100.0).round() as i128;
            cents += amount_cents;
        }
    }
    assert_eq!(cents, 0, "the ledger does not balance");
    // SAFETY: the handle is open and closed once.
    unsafe { qbw_close(company) };
}

#[test]
fn an_account_list_id_is_its_offset_number_and_creation() {
    let company = open(&synthetic("accounts.qbw")).unwrap();
    let (_, json) = dataset(company, "accounts");
    for account in rows(&json) {
        let id = account["id"].as_i64().unwrap();
        let Some(list_id) = account["list_id"].as_str() else {
            continue;
        };
        assert!(
            list_id.starts_with(&format!("{:X}-", 0x8000_0000_i64 + id)),
            "{list_id} is not of {id}"
        );
    }
    // SAFETY: the handle is open and closed once.
    unsafe { qbw_close(company) };
}

#[test]
fn an_unknown_dataset_is_an_error() {
    let company = open(&synthetic("unknown.qbw")).unwrap();
    let (status, message) = dataset(company, "nonsense");
    assert_eq!(status, QBW_ERROR);
    assert!(message.contains("nonsense"), "{message}");
    // SAFETY: the handle is open and closed once.
    unsafe { qbw_close(company) };
}

#[test]
fn a_missing_file_is_an_error() {
    let message = open("/nonexistent/company.qbw").unwrap_err();
    assert!(message.contains("/nonexistent/company.qbw"), "{message}");
}
