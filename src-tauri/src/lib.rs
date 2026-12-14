use csv::ReaderBuilder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Product {
    pub name: String,
    pub keywords: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Wl {
    pub name: String,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Row {
    pub campaign: String,
    pub spending: i64,
    pub row_number: usize,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct ImportResult {
    pub rows: Vec<Row>,
    pub delimiter: String,
    pub campaign_header: String,
    pub spending_header: String,
    pub warnings: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct ProductTotal {
    pub product: String,
    pub values: Vec<i64>,
    pub total: i64,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Report {
    pub products: Vec<ProductTotal>,
    pub unmatched: Vec<Row>,
    pub empty: Vec<Row>,
    pub invalid: Vec<String>,
}
fn norm(s: &str) -> String {
    s.trim().trim_start_matches('\u{feff}').to_lowercase()
}
fn parse_spending(raw: &str) -> Result<i64, String> {
    let value = raw
        .trim()
        .replace("Rp", "")
        .replace("IDR", "")
        .replace(' ', "");
    if value.is_empty() {
        return Err("nilai spending kosong".into());
    }
    let normalized = if value.contains('.') && value.contains(',') {
        if value.rfind(',') > value.rfind('.') {
            value.replace('.', "").replace(',', ".")
        } else {
            value.replace(',', "")
        }
    } else if value.matches(',').count() == 1
        && value.split(',').nth(1).map(|x| x.len()).unwrap_or(0) <= 2
    {
        value.replace(',', ".")
    } else {
        value.replace(',', "").replace('.', "")
    };
    let numeric: f64 = normalized
        .parse()
        .map_err(|_| format!("nilai spending tidak valid: {}", raw))?;
    if !numeric.is_finite() || numeric < i64::MIN as f64 || numeric > i64::MAX as f64 {
        return Err(format!("nilai spending di luar batas: {}", raw));
    }
    Ok(numeric.round() as i64)
}
fn delimiter(bytes: &[u8]) -> Result<u8, String> {
    let s = String::from_utf8(bytes.to_vec())
        .map_err(|_| "File bukan UTF-8 yang didukung".to_string())?;
    let lines = s.lines().take(10).collect::<Vec<_>>();
    let scores = [b',', b';', b'\t', b'|'].map(|d| {
        (
            d,
            lines
                .iter()
                .map(|l| l.as_bytes().iter().filter(|c| **c == d).count())
                .sum::<usize>(),
        )
    });
    let best = scores
        .into_iter()
        .max_by_key(|x| x.1)
        .ok_or("Delimiter tidak ditemukan")?;
    if best.1 == 0 {
        return Err("Delimiter tidak dapat dideteksi".into());
    }
    Ok(best.0)
}
#[tauri::command]
fn preview_csv(path: String) -> Result<ImportResult, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let d = delimiter(&bytes)?;
    let mut rdr = ReaderBuilder::new()
        .delimiter(d)
        .flexible(true)
        .from_reader(bytes.as_slice());
    let headers = rdr.headers().map_err(|e| e.to_string())?.clone();
    let find = |aliases: &[&str]| {
        let xs: Vec<_> = headers
            .iter()
            .enumerate()
            .filter(|(_, h)| aliases.iter().any(|a| norm(h) == norm(a)))
            .collect::<Vec<_>>();
        if xs.len() != 1 {
            None
        } else {
            Some(xs[0].0)
        }
    };
    let ci = find(&[
        "Campaign name",
        "campaign_name",
        "campaign",
        "Nama kampanye",
    ])
    .ok_or("Kolom Campaign name tidak ditemukan atau ambigu")?;
    let si = find(&[
        "Amount spent (IDR)",
        "Amount Spend",
        "Amount spent",
        "Jumlah yang dibelanjakan (IDR)",
        "Jumlah dibelanjakan (IDR)",
        "spend",
        "spending",
    ])
    .ok_or("Kolom spending tidak ditemukan atau ambigu")?;
    let mut rows = Vec::new();
    let mut warnings = Vec::new();
    for (n, r) in rdr.records().enumerate() {
        let rec = r.map_err(|e| e.to_string())?;
        let c = rec.get(ci).unwrap_or("").trim().to_string();
        let raw = rec.get(si).unwrap_or("").trim();
        if c.is_empty() {
            warnings.push(format!("Baris {}: campaign kosong", n + 2));
        }
        let amount =
            parse_spending(raw).map_err(|reason| format!("Baris {}: {}", n + 2, reason))?;
        rows.push(Row {
            campaign: c,
            spending: amount,
            row_number: n + 2,
        });
    }
    Ok(ImportResult {
        rows,
        delimiter: String::from_utf8(vec![d]).unwrap(),
        campaign_header: headers[ci].to_string(),
        spending_header: headers[si].to_string(),
        warnings,
    })
}
#[tauri::command]
fn build_report(imports: Vec<ImportResult>, wls: Vec<Wl>, products: Vec<Product>) -> Report {
    let mut p = products
        .iter()
        .map(|p| (p.name.clone(), vec![0; wls.len()]))
        .collect::<HashMap<_, _>>();
    let mut unmatched = Vec::new();
    let mut empty = Vec::new();
    let mut invalid = Vec::new();
    for (wi, imp) in imports.iter().enumerate() {
        for r in &imp.rows {
            if r.campaign.trim().is_empty() {
                empty.push(r.clone());
                continue;
            }
            let mut matched = false;
            for prod in &products {
                let mut keys = std::iter::once(prod.name.as_str())
                    .chain(prod.keywords.iter().map(String::as_str));
                if keys.any(|k| !k.trim().is_empty() && norm(&r.campaign).contains(&norm(k))) {
                    matched = true;
                    if let Some(v) = p.get_mut(&prod.name) {
                        v[wi] += r.spending;
                    }
                }
            }
            if !matched {
                unmatched.push(r.clone())
            }
        }
        invalid.extend(imp.warnings.clone());
    }
    let products = p
        .into_iter()
        .map(|(product, values)| ProductTotal {
            total: values.iter().sum(),
            product,
            values,
        })
        .collect();
    Report {
        products,
        unmatched,
        empty,
        invalid,
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OrderRow {
    pub row_number: usize,
    pub product: String,
    pub payment_status: String,
    pub province: String,
    pub matched_product: Option<String>,
    pub matched_wl: Option<String>,
    pub status: String,
    pub reasons: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OrderReport {
    pub rows: Vec<OrderRow>,
    pub product_metrics: HashMap<String, Vec<(i64, i64)>>,
    pub regional: Vec<(String, i64, i64)>,
    pub valid_count: usize,
    pub unmatched_count: usize,
    pub invalid_count: usize,
}
const PROVINCES: [&str; 34] = [
    "BALI",
    "BANGKA BELITUNG",
    "BANTEN",
    "BENGKULU",
    "DI YOGYAKARTA",
    "DKI JAKARTA",
    "GORONTALO",
    "JAMBI",
    "JAWA BARAT",
    "JAWA TENGAH",
    "JAWA TIMUR",
    "KALIMANTAN BARAT",
    "KALIMANTAN SELATAN",
    "KALIMANTAN TENGAH",
    "KALIMANTAN TIMUR",
    "KALIMANTAN UTARA",
    "KEPULAUAN RIAU",
    "LAMPUNG",
    "MALUKU",
    "MALUKU UTARA",
    "NANGGROE ACEH DARUSALAM (NAD)",
    "NUSA TENGGARA BARAT (NTB)",
    "NUSA TENGGARA TIMUR (NTT)",
    "PAPUA",
    "PAPUA BARAT",
    "RIAU",
    "SULAWESI BARAT",
    "SULAWESI SELATAN",
    "SULAWESI TENGAH",
    "SULAWESI TENGGARA",
    "SULAWESI UTARA",
    "SUMATRA BARAT",
    "SUMATRA SELATAN",
    "SUMATRA UTARA",
];
fn canonical_province(s: &str) -> Option<String> {
    let mut n = norm(s)
        .to_uppercase()
        .replace("SUMATERA", "SUMATRA")
        .replace("DARUSSALAM", "DARUSALAM");
    if n == "ACEH"
        || n == "NANGGROE ACEH DARUSSALAM"
        || n == "NANGGROE ACEH DARUSALAM"
        || n == "NANGGROE ACEH DARUSALAM (NAD)"
    {
        n = "NANGGROE ACEH DARUSALAM (NAD)".to_string();
    }
    PROVINCES
        .iter()
        .find(|p| norm(p).to_uppercase() == n)
        .map(|p| p.to_string())
}
fn token_contains(text: &str, token: &str) -> bool {
    let t = text.to_lowercase();
    let k = token.trim().to_lowercase();
    if k.is_empty() {
        return false;
    }
    let mut start = 0;
    while let Some(i) = t[start..].find(&k) {
        let a = start + i;
        let b = a + k.len();
        let left = t[..a].chars().last();
        let right = t[b..].chars().next();
        if !left.map(|c| c.is_alphanumeric()).unwrap_or(false)
            && !right.map(|c| c.is_alphanumeric()).unwrap_or(false)
        {
            return true;
        }
        start = b;
    }
    false
}
#[tauri::command]
fn preview_orderonline(
    path: String,
    products: Vec<Product>,
    wls: Vec<Wl>,
) -> Result<OrderReport, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let d = delimiter(&bytes)?;
    let mut rdr = ReaderBuilder::new()
        .delimiter(d)
        .flexible(true)
        .from_reader(bytes.as_slice());
    let headers = rdr.headers().map_err(|e| e.to_string())?.clone();
    let find = |name: &str| {
        let xs: Vec<_> = headers
            .iter()
            .enumerate()
            .filter(|(_, h)| norm(h) == norm(name))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        if xs.len() == 1 {
            Some(xs[0])
        } else {
            None
        }
    };
    let pi = find("product").ok_or("Kolom wajib product tidak ditemukan atau ambigu")?;
    let si =
        find("payment_status").ok_or("Kolom wajib payment_status tidak ditemukan atau ambigu")?;
    let vi = find("province").ok_or("Kolom wajib province tidak ditemukan atau ambigu")?;
    let mut rows = Vec::new();
    let mut metrics: HashMap<String, Vec<(i64, i64)>> = products
        .iter()
        .map(|p| (p.name.clone(), vec![(0, 0); wls.len()]))
        .collect();
    let mut regional = PROVINCES
        .iter()
        .map(|p| (p.to_string(), 0i64, 0i64))
        .collect::<Vec<_>>();
    let mut valid = 0;
    let mut unmatched = 0;
    let mut invalid = 0;
    for (n, rec) in rdr.records().enumerate() {
        let r = rec.map_err(|e| e.to_string())?;
        let product = r.get(pi).unwrap_or("").trim().to_string();
        let payment = norm(r.get(si).unwrap_or(""));
        let province = r.get(vi).unwrap_or("").trim().to_string();
        let matched_products = products
            .iter()
            .filter(|p| {
                std::iter::once(p.name.as_str())
                    .chain(p.keywords.iter().map(String::as_str))
                    .any(|k| norm(&product).contains(&norm(k)))
            })
            .collect::<Vec<_>>();
        let matched_wls = wls
            .iter()
            .filter(|w| token_contains(&product, &w.name))
            .collect::<Vec<_>>();
        let mut reasons: Vec<String> = Vec::new();
        if matched_products.len() != 1 {
            reasons.push(if matched_products.is_empty() {
                "Product Not Matched".into()
            } else {
                "Product/WL Ambiguous".into()
            })
        }
        if matched_wls.len() != 1 {
            reasons.push("WL Not Matched".into())
        }
        if payment != "paid" && payment != "unpaid" {
            reasons.push("Invalid payment_status".into())
        }
        let canon = canonical_province(&province);
        if canon.is_none() {
            reasons.push("Invalid Province".into())
        }
        let is_valid = reasons.is_empty();
        if is_valid {
            valid += 1;
            let pi2 = matched_products[0].name.clone();
            let wi = wls
                .iter()
                .position(|w| w.name == matched_wls[0].name)
                .unwrap();
            if let Some(v) = metrics.get_mut(&pi2) {
                v[wi].0 += 1;
                if payment == "paid" {
                    v[wi].1 += 1
                }
            }
            if let Some(c) = canon {
                if let Some(x) = regional.iter_mut().find(|x| x.0 == c) {
                    x.1 += 1;
                    if payment == "paid" {
                        x.2 += 1
                    }
                }
            }
        } else if reasons.iter().any(|x| x.contains("Invalid")) {
            invalid += 1
        } else {
            unmatched += 1
        }
        rows.push(OrderRow {
            row_number: n + 2,
            product,
            payment_status: payment,
            province,
            matched_product: matched_products.first().map(|p| p.name.clone()),
            matched_wl: matched_wls.first().map(|w| w.name.clone()),
            status: if is_valid {
                "valid".into()
            } else {
                "invalid/unmatched".into()
            },
            reasons,
        });
    }
    Ok(OrderReport {
        rows,
        product_metrics: metrics,
        regional,
        valid_count: valid,
        unmatched_count: unmatched,
        invalid_count: invalid,
    })
}
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            preview_csv,
            build_report,
            preview_orderonline
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
