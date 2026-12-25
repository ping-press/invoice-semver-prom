use std::io::{self, BufRead};
fn main() {
    let mut ok = 0u64;
    let mut bad = 0u64;
    for line in io::stdin().lock().lines().flatten() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') { continue; }
        if trimmed.ends_with(",^1.0") { ok += 1; } else { bad += 1; }
    }
    println!("invoice_semver_valid_total {}\ninvoice_semver_invalid_total {}", ok, bad);
}
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
