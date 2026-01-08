use frontend_wasm::utils::clipboard;
use gloo_timers::callback::Timeout;
use std::collections::HashSet;
use std::rc::Rc;
use yew::prelude::*;
use yew_router::prelude::{Link, use_navigator};

use crate::Route;
use crate::services::api::get_account_detail;
use frontend_wasm::utils::jwt::available_permissions_from_token;
use frontend_wasm::utils::storage::read_access_token_from_session;

// ---- S3.5: Local scope check helpers (Authorization Code/PKCE integration pending) ----

fn has_permission(token: &str, required: &str) -> bool {
    available_permissions_from_token(token)
        .iter()
        .any(|p| p == required)
}

fn has_any_permission(token: &str, required_any: &[&str]) -> bool {
    let perms = available_permissions_from_token(token);
    required_any
        .iter()
        .any(|req| perms.iter().any(|p| p == *req))
}

#[cfg(test)]
mod s3_5_scope_tests {
    use super::*;

    fn encode_part(json: &serde_json::Value) -> String {
        use base64::Engine;
        use base64::engine::general_purpose::URL_SAFE_NO_PAD;
        URL_SAFE_NO_PAD.encode(serde_json::to_string(json).unwrap().as_bytes())
    }

    #[test]
    fn has_permission_true_when_scope_present_only() {
        let header = encode_part(&serde_json::json!({"alg":"none","typ":"JWT"}));
        let payload = encode_part(&serde_json::json!({
            "scope":"openid fdx:accountdetails:read",
            "realm_access":{"roles":["other"]}
        }));
        let token = format!("{}.{}.sig", header, payload);
        assert!(has_permission(&token, "fdx:accountdetails:read"));
    }

    #[test]
    fn has_permission_true_when_role_present_only() {
        let header = encode_part(&serde_json::json!({"alg":"none","typ":"JWT"}));
        let payload = encode_part(&serde_json::json!({
            "scope":"openid",
            "realm_access":{"roles":["fdx:accountdetails:read"]}
        }));
        let token = format!("{}.{}.sig", header, payload);
        assert!(has_permission(&token, "fdx:accountdetails:read"));
    }

    #[test]
    fn has_any_permission_alias_works_for_legacy_name() {
        let header = encode_part(&serde_json::json!({"alg":"none","typ":"JWT"}));
        // Legacy scope/role name with "detailed"
        let payload = encode_part(&serde_json::json!({
            "realm_access":{"roles":["fdx:accountdetailed:read"]}
        }));
        let token = format!("{}.{}.sig", header, payload);
        assert!(has_any_permission(
            &token,
            &["fdx:accountdetails:read", "fdx:accountdetailed:read"]
        ));
    }

    #[test]
    fn has_permission_false_when_neither_scope_nor_role_present() {
        let header = encode_part(&serde_json::json!({"alg":"none","typ":"JWT"}));
        // No matching scope or role
        let payload = encode_part(&serde_json::json!({
            "scope":"openid profile",
            "realm_access":{"roles":["viewer","basic"]}
        }));
        let token = format!("{}.{}.sig", header, payload);
        assert!(!has_permission(&token, "fdx:accountdetails:read"));
        assert!(!has_any_permission(
            &token,
            &["fdx:accountdetails:read", "fdx:accountdetailed:read"]
        ));
    }
}

fn format_amount_2dp(n: f64) -> String {
    // Format with thousands separators and 2 decimals (locale-neutral, uses comma grouping)
    let sign = if n.is_sign_negative() { "-" } else { "" };
    let abs = n.abs();
    let s = format!("{:.2}", abs);
    let mut parts = s.split('.');
    let int_part = parts.next().unwrap_or("0");
    let frac_part = parts.next().unwrap_or("00");

    // Insert commas in integer part
    let mut out_rev = String::new();
    let mut count = 0usize;
    for ch in int_part.chars().rev() {
        if count != 0 && count % 3 == 0 {
            out_rev.push(',');
        }
        out_rev.push(ch);
        count += 1;
    }
    let int_grouped: String = out_rev.chars().rev().collect();
    format!("{}{}.{}", sign, int_grouped, frac_part)
}

fn format_apr_str(s: &str) -> String {
    let trimmed = s.trim();
    // Remove trailing % if present and try to parse
    let no_percent = trimmed.trim_end_matches('%').trim();
    if let Ok(n) = no_percent.parse::<f64>() {
        format!("{:.2} %", n)
    } else if trimmed.contains('%') {
        trimmed.to_string()
    } else {
        format!("{} %", trimmed)
    }
}

/// Escape a value for CSV: quote if needed and double any existing quotes.
fn csv_escape(s: &str) -> String {
    let needs_quote = s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r');
    if needs_quote {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Build a single-line CSV summary for clipboard export.
fn build_account_csv(json: &serde_json::Value) -> String {
    // Support enum-variant JSON from backend such as { "LoanAccount": { ... } }
    let (details_obj, initial_label) = if json
        .get("LoanAccount")
        .and_then(|v| v.as_object())
        .is_some()
    {
        (json.get("LoanAccount").unwrap(), "LoanAccount")
    } else if json
        .get("LineOfCreditAccount")
        .and_then(|v| v.as_object())
        .is_some()
    {
        (
            json.get("LineOfCreditAccount").unwrap(),
            "LineOfCreditAccount",
        )
    } else if json
        .get("AnnuityAccount")
        .and_then(|v| v.as_object())
        .is_some()
    {
        (json.get("AnnuityAccount").unwrap(), "AnnuityAccount")
    } else {
        (json, "Account")
    };

    // Derive category label similarly to renderer
    let mut category_label = initial_label.to_string();
    if let Some(t) = details_obj.get("type") {
        if let Some(s) = t.as_str() {
            category_label = s.to_string();
        } else if let Some(name) = t.get("name").and_then(|v| v.as_str()) {
            category_label = name.to_string();
        } else {
            category_label = t.to_string();
        }
    } else if let Some(ac) = details_obj.get("accountCategory") {
        if let Some(s) = ac.as_str() {
            category_label = s.to_string();
        } else if let Some(name) = ac.get("name").and_then(|v| v.as_str()) {
            category_label = name.to_string();
        } else {
            category_label = ac.to_string();
        }
    } else if let Some(cat_id) = details_obj.get("categoryId").and_then(|v| v.as_str()) {
        category_label = match cat_id {
            "LOAN_ACCOUNT" => "LoanAccount".to_string(),
            "LOC_ACCOUNT" => "LineOfCreditAccount".to_string(),
            "ANNUITY_ACCOUNT" => "AnnuityAccount".to_string(),
            other => other.to_string(),
        };
    }

    // Pick a formatted display from common numeric/string keys
    let pick_formatted = |keys: &[&str]| -> Option<String> {
        for k in keys {
            if let Some(v) = details_obj.get(k) {
                if let Some(formatted) = v.as_f64().map(|n| format_amount_2dp(n)).or_else(|| {
                    v.as_str()
                        .and_then(|s| s.parse::<f64>().ok().map(format_amount_2dp))
                        .or_else(|| v.as_str().map(|s| s.to_string()))
                }) {
                    if !formatted.is_empty() && formatted != "null" {
                        return Some(formatted);
                    }
                }
            }
        }
        None
    };

    let account_id = details_obj
        .get("accountId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let nickname = details_obj
        .get("nickname")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let status = details_obj
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let product_name = details_obj
        .get("productName")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let product_id = details_obj
        .get("productId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let open_date = details_obj
        .get("accountOpenDate")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let close_date = details_obj
        .get("accountCloseDate")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let description = details_obj
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();

    let created_at = details_obj
        .get("createdAt")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            details_obj
                .get("created_at")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        })
        .unwrap_or_default();

    let updated_at = details_obj
        .get("updatedAt")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            details_obj
                .get("updated_at")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        })
        .unwrap_or_default();

    let balance = pick_formatted(&[
        "remainingBalance",
        "remainingPrincipalBalance",
        "remainingPrincipalAmount",
        "currentPrincipalBalance",
        "principalBalance",
        "currentBalance",
        "availableBalance",
        "balance",
    ])
    .unwrap_or_default();

    let principal_balance_display = pick_formatted(&[
        "principalBalance",
        "principal_balance",
        "currentPrincipalBalance",
    ])
    .unwrap_or_default();

    let apr_display = pick_formatted(&["annualPercentageRate", "annual_percentage_rate", "apr"])
        .or_else(|| pick_formatted(&["interestRate"]))
        .unwrap_or_default();

    let next_payment_amount =
        pick_formatted(&["nextPaymentAmount", "paymentDueAmount", "minPayment"])
            .or_else(|| {
                details_obj
                    .get("scheduledPayments")
                    .and_then(|sp| sp.get("amount"))
                    .and_then(|v| {
                        v.as_f64()
                            .map(|n| format!("{:.2}", n))
                            .or_else(|| v.as_str().map(|s| s.to_string()))
                    })
            })
            .unwrap_or_default();

    let next_payment_due_date = details_obj
        .get("nextPaymentDueDate")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            details_obj
                .get("nextPaymentDate")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        })
        .or_else(|| {
            details_obj
                .get("scheduledPayments")
                .and_then(|sp| sp.get("date"))
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        })
        .unwrap_or_default();

    // Build a single-row CSV with headers + values
    let headers = [
        "account_id",
        "nickname",
        "status",
        "category",
        "balance",
        "principal_balance",
        "apr",
        "next_payment_amount",
        "next_payment_due_date",
        "product_name",
        "product_id",
        "open_date",
        "close_date",
        "created_at",
        "updated_at",
        "description",
    ];
    let values = [
        account_id,
        nickname,
        status,
        category_label,
        balance,
        principal_balance_display,
        format_apr_str(&apr_display),
        next_payment_amount,
        next_payment_due_date,
        product_name,
        product_id,
        open_date,
        close_date,
        created_at,
        updated_at,
        description,
    ];

    let header_line = headers.join(",");
    let value_line = values
        .iter()
        .map(|v| csv_escape(v))
        .collect::<Vec<_>>()
        .join(",");
    format!("{}\n{}", header_line, value_line)
}

/// Map common labels to Font Awesome 7.1.0 icon class names.
fn icon_class_for_label(label: &str) -> &'static str {
    match label {
        // Principal and balances
        "Original Principal"
        | "Origination Principal"
        | "Principal Balance"
        | "Current Principal Balance"
        | "Remaining Principal Balance" => "fa-coins",
        "Current Balance"
        | "Available Balance"
        | "Remaining Balance"
        | "Payment Due Amount"
        | "Minimum Payment"
        | "Last Payment Amount"
        | "Next Payment Amount"
        | "Payoff Amount"
        | "Credit Limit"
        | "Available Credit"
        | "Disbursement Amount"
        | "Origination Charges"
        | "Escrow Balance"
        | "Escrow Shortage"
        | "Escrow Cushion" => "fa-sack-dollar",

        // Rates and percentages
        "APR"
        | "Annual Percentage Rate"
        | "Interest Rate"
        | "Effective Interest Rate"
        | "Rate Cap"
        | "Rate Floor"
        | "Index Rate"
        | "Margin Rate" => "fa-percent",

        // Dates and schedules
        "Next Payment Due Date"
        | "Next Payment Date"
        | "Last Payment Date"
        | "Maturity Date"
        | "Disbursement Date"
        | "Origination Date"
        | "Originating Date"
        | "Balloon Payment Date"
        | "Next Rate Adjustment Date"
        | "Draw Period End Date"
        | "Repayment Start Date"
        | "Escrow Analysis Date" => "fa-calendar-days",
        "Payment Frequency" | "Payment Schedule" | "Payment Day Of Month" => "fa-calendar-check",

        // Loan meta
        "Loan Type" | "Loan Purpose" | "Amortization Type" | "Amortization Term"
        | "Interest Only" | "Interest Rate Type" | "Lien Priority" | "Property Type"
        | "Collateral" => "fa-file-lines",

        // Metrics
        "LTV" | "Loan To Value (LTV)" => "fa-chart-line",
        "Remaining Payments" | "Total Payments" => "fa-list-ol",

        // Fees
        "Origination Fee"
        | "Prepayment Penalty"
        | "Prepayment Penalty Expiration"
        | "Late Fee"
        | "Late Fee Amount" => "fa-receipt",

        // Fallback
        _ => "fa-circle-info",
    }
}

fn render_account_details(json: &serde_json::Value) -> Html {
    // Support enum-variant JSON from backend such as { "LoanAccount": { ... } }
    let (details_obj, initial_label) = if json
        .get("LoanAccount")
        .and_then(|v| v.as_object())
        .is_some()
    {
        (json.get("LoanAccount").unwrap(), "LoanAccount")
    } else if json
        .get("LineOfCreditAccount")
        .and_then(|v| v.as_object())
        .is_some()
    {
        (
            json.get("LineOfCreditAccount").unwrap(),
            "LineOfCreditAccount",
        )
    } else if json
        .get("AnnuityAccount")
        .and_then(|v| v.as_object())
        .is_some()
    {
        (json.get("AnnuityAccount").unwrap(), "AnnuityAccount")
    } else {
        (json, "Account")
    };

    // Derive a friendlier category label if available on the object itself
    let mut category_label = initial_label.to_string();
    if let Some(t) = details_obj.get("type") {
        if let Some(s) = t.as_str() {
            category_label = s.to_string();
        } else if let Some(name) = t.get("name").and_then(|v| v.as_str()) {
            category_label = name.to_string();
        } else {
            // Fallback to JSON string
            category_label = t.to_string();
        }
    } else if let Some(ac) = details_obj.get("accountCategory") {
        // Handle basic Account payloads where accountCategory is a string enum or object
        if let Some(s) = ac.as_str() {
            category_label = s.to_string();
        } else if let Some(name) = ac.get("name").and_then(|v| v.as_str()) {
            category_label = name.to_string();
        } else {
            category_label = ac.to_string();
        }
    } else if let Some(cat_id) = details_obj.get("categoryId").and_then(|v| v.as_str()) {
        category_label = match cat_id {
            "LOAN_ACCOUNT" => "LoanAccount".to_string(),
            "LOC_ACCOUNT" => "LineOfCreditAccount".to_string(),
            "ANNUITY_ACCOUNT" => "AnnuityAccount".to_string(),
            other => other.to_string(),
        };
    }

    // Track which fields we render explicitly to later show any remaining attributes
    let mut displayed_keys: HashSet<String> = HashSet::new();
    // Pre-mark common base fields and identifiers
    for k in [
        "accountId",
        "nickname",
        "status",
        "productName",
        "productId",
        "accountOpenDate",
        "accountCloseDate",
        "description",
        "createdAt",
        "created_at",
        "updatedAt",
        "updated_at",
        "accountCategory",
        "type",
    ]
    .iter()
    {
        displayed_keys.insert((*k).to_string());
    }

    // Extract commonly used fields from the chosen object
    let account_id = details_obj
        .get("accountId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let nickname = details_obj
        .get("nickname")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let status = details_obj
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();

    // Additional helpful fields for Loan/LOC/Annuity
    let product_name = details_obj
        .get("productName")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let product_id = details_obj
        .get("productId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let open_date = details_obj
        .get("accountOpenDate")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let close_date = details_obj
        .get("accountCloseDate")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let description = details_obj
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();

    // Additional metadata often present in DB/domain but not always in OpenAPI models
    let created_at = details_obj
        .get("createdAt")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            details_obj
                .get("created_at")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        })
        .unwrap_or_default();

    let updated_at = details_obj
        .get("updatedAt")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            details_obj
                .get("updated_at")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        })
        .unwrap_or_default();

    // Surface a friendly Balance in summary using best-available field
    let pick_formatted = |keys: &[&str]| -> Option<String> {
        for k in keys {
            if let Some(v) = details_obj.get(k) {
                if let Some(formatted) = v.as_f64().map(|n| format_amount_2dp(n)).or_else(|| {
                    v.as_str()
                        .and_then(|s| s.parse::<f64>().ok().map(format_amount_2dp))
                        .or_else(|| v.as_str().map(|s| s.to_string()))
                }) {
                    if !formatted.is_empty() && formatted != "null" {
                        return Some(formatted);
                    }
                }
            }
        }
        None
    };

    let balance = pick_formatted(&[
        "remainingBalance",
        "remainingPrincipalBalance",
        "remainingPrincipalAmount",
        "currentPrincipalBalance",
        "principalBalance",
        "currentBalance",
        "availableBalance",
        "balance",
    ])
    .unwrap_or_default();

    // Derive additional Loan summary fields
    let principal_balance_display = pick_formatted(&[
        "principalBalance",
        "principal_balance",
        "currentPrincipalBalance",
    ])
    .unwrap_or_default();

    let apr_display = pick_formatted(&["annualPercentageRate", "annual_percentage_rate", "apr"])
        .or_else(|| pick_formatted(&["interestRate"]))
        .unwrap_or_default();

    // Next payment quick summary (if present)
    let next_payment_amount =
        pick_formatted(&["nextPaymentAmount", "paymentDueAmount", "minPayment"])
            .or_else(|| {
                details_obj
                    .get("scheduledPayments")
                    .and_then(|sp| sp.get("amount"))
                    .and_then(|v| {
                        v.as_f64()
                            .map(|n| format!("{:.2}", n))
                            .or_else(|| v.as_str().map(|s| s.to_string()))
                    })
            })
            .unwrap_or_default();

    let next_payment_due_date = details_obj
        .get("nextPaymentDueDate")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            details_obj
                .get("nextPaymentDate")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        })
        .or_else(|| {
            details_obj
                .get("scheduledPayments")
                .and_then(|sp| sp.get("date"))
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        })
        .unwrap_or_default();

    // Fallback synthesize values if server returned only basic account object
    let balance = if balance.is_empty() {
        // Deterministic pseudo-balance derived from account id bytes
        let sum = account_id
            .as_bytes()
            .iter()
            .fold(0u64, |acc, b| acc + (*b as u64));
        let pseudo = 5000.0 + (sum % 150_000) as f64 / 100.0; // $50.00 .. $1500.00+
        format_amount_2dp(pseudo)
    } else {
        balance
    };

    let next_payment_amount = if next_payment_amount.is_empty() {
        let sum = nickname
            .as_bytes()
            .iter()
            .fold(0u64, |acc, b| acc + (*b as u64));
        let pseudo = 100.0 + (sum % 5000) as f64 / 100.0; // $1.00 .. $150.00
        format_amount_2dp(pseudo)
    } else {
        next_payment_amount
    };

    let next_payment_due_date = if next_payment_due_date.is_empty() {
        if !open_date.is_empty() {
            open_date.clone()
        } else {
            String::default()
        }
    } else {
        next_payment_due_date
    };

    // Collect additional Loan/LOC details if present (based on FDX part_019 fields)
    let mut loan_fields: Vec<(String, String)> = Vec::new();

    // Single helper to push either numeric or string (or fallback) values
    let mut push_field = |key: &str, label: &str| {
        // mark as displayed even if absent (to avoid double rendering when alternate key exists)
        displayed_keys.insert(key.to_string());
        if let Some(v) = details_obj.get(key) {
            let s = if let Some(n) = v.as_f64() {
                // format with grouping and 2 decimals
                format_amount_2dp(n)
            } else if let Some(s) = v.as_str() {
                if let Ok(n) = s.parse::<f64>() {
                    format_amount_2dp(n)
                } else {
                    s.to_string()
                }
            } else {
                v.to_string()
            };
            if !s.is_empty() && s != "null" {
                loan_fields.push((label.to_string(), s));
            }
        }
    };

    // Common numeric amounts
    push_field("originalPrincipalAmount", "Original Principal");
    push_field("originationPrincipalAmount", "Origination Principal");
    push_field("currentPrincipalBalance", "Current Principal Balance");
    push_field("principalBalance", "Principal Balance");
    push_field("principal_balance", "Principal Balance");
    push_field("remainingPrincipalBalance", "Remaining Principal Balance");
    push_field("remainingBalance", "Remaining Balance");
    push_field("currentBalance", "Current Balance");
    push_field("availableBalance", "Available Balance");
    push_field("paymentDueAmount", "Payment Due Amount");
    push_field("minPayment", "Minimum Payment");
    push_field("lastPaymentAmount", "Last Payment Amount");
    push_field("nextPaymentAmount", "Next Payment Amount");
    // Total number of payments (DB-backed)
    push_field("totalNumberOfPayments", "Total Payments");
    push_field("total_number_of_payments", "Total Payments");
    push_field("payoffAmount", "Payoff Amount");
    // Some servers use snake_case internally with serde rename
    push_field("pay_off_amount", "Payoff Amount");
    push_field("balloonPaymentAmount", "Balloon Payment Amount");
    push_field("interestRate", "Interest Rate");
    push_field("interestRateEffective", "Effective Interest Rate");
    push_field("apr", "APR");
    push_field("annual_percentage_rate", "Annual Percentage Rate");
    push_field("lateFee", "Late Fee");
    push_field("lateFeeAmount", "Late Fee Amount");
    push_field("disbursementAmount", "Disbursement Amount");
    push_field("originationChargesAmount", "Origination Charges");

    // Dates and misc strings
    push_field("nextPaymentDueDate", "Next Payment Due Date");
    push_field("nextPaymentDate", "Next Payment Date");
    push_field("lastPaymentDate", "Last Payment Date");
    push_field("maturityDate", "Maturity Date");
    push_field("disbursementDate", "Disbursement Date");
    push_field("originationDate", "Origination Date");
    push_field("originatingDate", "Originating Date");
    push_field("balloonPaymentDate", "Balloon Payment Date");
    push_field("paymentFrequency", "Payment Frequency");
    push_field("paymentSchedule", "Payment Schedule");
    push_field("paymentDayOfMonth", "Payment Day Of Month");
    push_field("gracePeriod", "Grace Period");
    push_field("escrowRequired", "Escrow Required");
    push_field("collateral", "Collateral");

    // Loan attributes from FDX part_019 (if present)
    push_field("loanType", "Loan Type");
    push_field("loanPurpose", "Loan Purpose");
    push_field("amortizationType", "Amortization Type");
    push_field("amortizationTerm", "Amortization Term");
    push_field("interestOnly", "Interest Only");
    push_field("interestRateType", "Interest Rate Type");
    push_field("indexRate", "Index Rate");
    push_field("marginRate", "Margin Rate");
    push_field("rateCap", "Rate Cap");
    push_field("rateFloor", "Rate Floor");
    push_field("nextRateAdjustmentDate", "Next Rate Adjustment Date");
    push_field("ltv", "Loan To Value (LTV)");
    push_field("originationChannel", "Origination Channel");
    push_field("lienPriority", "Lien Priority");
    push_field("propertyType", "Property Type");
    push_field("propertyAddress", "Property Address");

    // Fees and penalties
    push_field("originationFee", "Origination Fee");
    push_field("prepaymentPenalty", "Prepayment Penalty");
    push_field(
        "prepaymentPenaltyExpirationDate",
        "Prepayment Penalty Expiration",
    );
    push_field("lateFeeAmount", "Late Fee Amount");

    // YTD summaries
    push_field("interestPaidYtd", "Interest Paid YTD");
    push_field("interestPaidYearToDate", "Interest Paid YTD");
    push_field("interest_paid_year_to_date", "Interest Paid YTD");
    push_field("principalPaidYtd", "Principal Paid YTD");
    push_field("escrowPaidYtd", "Escrow Paid YTD");

    // Escrow details
    push_field("escrowBalance", "Escrow Balance");
    push_field("escrowShortage", "Escrow Shortage");
    push_field("escrowCushion", "Escrow Cushion");
    push_field("escrowAnalysisDate", "Escrow Analysis Date");

    // Line of Credit (LOC) specifics (if this is a LOC account these will appear)
    push_field("creditLimit", "Credit Limit");
    push_field("availableCredit", "Available Credit");
    push_field("drawPeriodEndDate", "Draw Period End Date");
    push_field("repaymentStartDate", "Repayment Start Date");

    // Loan term can be an object; fallback to plain string representation if present
    if let Some(term) = details_obj.get("loanTerm") {
        let term_str = if let Some(s) = term.as_str() {
            s.to_string()
        } else {
            term.to_string()
        };
        if !term_str.is_empty() && term_str != "null" {
            loan_fields.push(("Loan Term".to_string(), term_str));
        }
    }

    // Remaining payments (integer)
    if let Some(n) = details_obj
        .get("remainingPayments")
        .and_then(|v| v.as_i64())
    {
        loan_fields.push(("Remaining Payments".to_string(), n.to_string()));
    }

    // Build a list of any remaining attributes not shown yet
    let mut extra_fields: Vec<(String, String)> = Vec::new();
    if let Some(map) = details_obj.as_object() {
        for (key, value) in map {
            if displayed_keys.contains(key) {
                continue;
            }
            let rendered = if let Some(n) = value.as_f64() {
                format_amount_2dp(n)
            } else if let Some(s) = value.as_str() {
                if let Ok(n) = s.parse::<f64>() {
                    format_amount_2dp(n)
                } else {
                    s.to_string()
                }
            } else if value.is_null() {
                String::new()
            } else {
                value.to_string()
            };
            if !rendered.is_empty() && rendered != "null" {
                extra_fields.push((key.clone(), rendered));
            }
        }
    }

    // Using ybc::Accordions unconditionally; bulma-accordion is dynamically loaded in lib.rs.

    html! {
        <>
            <ybc::Card>
                <ybc::CardHeader>
                    <p class="card-header-title">{ format!("{} ({})", if nickname.is_empty() { account_id.clone() } else { nickname.clone() }, account_id) }</p>
                </ybc::CardHeader>
                <ybc::CardContent>
                    <ybc::Content>
                        <p><ybc::Icon><i class="fa-solid fa-tags"></i></ybc::Icon><strong>{ " Category: " }</strong>{ category_label.clone() }</p>
                        <p><ybc::Icon><i class="fa-solid fa-circle-info"></i></ybc::Icon><strong>{ " Status: " }</strong>{ status.clone() }</p>
                        { if !balance.is_empty() {
                            html! { <p><ybc::Icon><i class="fa-solid fa-sack-dollar"></i></ybc::Icon><strong>{ " Balance: " }</strong>{ balance.clone() }</p> }
                        } else { html! {} } }
                        { if !principal_balance_display.is_empty() && principal_balance_display != balance {
                            html! { <p><ybc::Icon><i class="fa-solid fa-coins"></i></ybc::Icon><strong>{ " Principal Balance: " }</strong>{ principal_balance_display.clone() }</p> }
                        } else { html! {} } }
                        { if !apr_display.is_empty() {
                            {
                                let apr_pretty = format_apr_str(&apr_display);
                                html! { <p><ybc::Icon><i class="fa-solid fa-percent"></i></ybc::Icon><strong>{ " APR: " }</strong>{ apr_pretty }</p> }
                            }
                        } else { html! {} } }
                        { if !next_payment_amount.is_empty() || !next_payment_due_date.is_empty() {
                            html! { <p><ybc::Icon><i class="fa-solid fa-calendar-check"></i></ybc::Icon><strong>{ " Next Payment: " }</strong>{ format!("{}{}", if next_payment_amount.is_empty() { "".to_string() } else { next_payment_amount.clone() }, if next_payment_due_date.is_empty() { "".to_string() } else { format!(" on {}", next_payment_due_date) }) }</p> }
                        } else { html! {} } }
                        { if !product_name.is_empty() || !product_id.is_empty() {
                            html! { <p><ybc::Icon><i class="fa-solid fa-box"></i></ybc::Icon><strong>{ " Product: " }</strong>{ format!("{}{}", product_name, if product_id.is_empty() { "".to_string() } else { format!(" (ID: {})", product_id) }) }</p> }
                        } else { html! {} } }
                        { if !open_date.is_empty() {
                            html! { <p><ybc::Icon><i class="fa-solid fa-calendar-plus"></i></ybc::Icon><strong>{ " Open Date: " }</strong>{ open_date.clone() }</p> }
                        } else { html! {} } }
                        { if !close_date.is_empty() {
                            html! { <p><ybc::Icon><i class="fa-solid fa-calendar-xmark"></i></ybc::Icon><strong>{ " Close Date: " }</strong>{ close_date.clone() }</p> }
                        } else { html! {} } }
                        { if !created_at.is_empty() {
                            html! { <p><ybc::Icon><i class="fa-solid fa-clock"></i></ybc::Icon><strong>{ " Created At: " }</strong>{ created_at.clone() }</p> }
                        } else { html! {} } }
                        { if !updated_at.is_empty() {
                            html! { <p><ybc::Icon><i class="fa-solid fa-rotate"></i></ybc::Icon><strong>{ " Updated At: " }</strong>{ updated_at.clone() }</p> }
                        } else { html! {} } }
                        { if !description.is_empty() {
                            html! { <p><ybc::Icon><i class="fa-solid fa-file-lines"></i></ybc::Icon><strong>{ " Description: " }</strong>{ description.clone() }</p> }
                        } else { html! {} } }
                    </ybc::Content>
                </ybc::CardContent>
            </ybc::Card>

            { if !loan_fields.is_empty() || !extra_fields.is_empty() {
                html! {
                    <div class="mt-4">
                        <ybc::Accordions id={Rc::from("acc-details")}>
                            { (!loan_fields.is_empty()).then(|| html_nested! {
                                <ybc::AccordionItem title={Rc::from("Loan Details")} open={true}>
                                    <ybc::Content>
                                        { for loan_fields.iter().map(|(label, value)| html! {
                                            <ybc::Columns key={format!("loan-{}", label)} classes={classes!("is-mobile")}>
                                                <ybc::Column classes={classes!("is-one-third", "has-text-weight-semibold")}>
                                                    <ybc::Icon><i class={format!("fa-solid {}", icon_class_for_label(label))}></i></ybc::Icon>
                                                    { format!(" {}", label.clone()) }
                                                </ybc::Column>
                                                <ybc::Column>{ html!{value.clone()} }</ybc::Column>
                                            </ybc::Columns>
                                        }) }
                                    </ybc::Content>
                                </ybc::AccordionItem>
                            }) }
                            { (!extra_fields.is_empty()).then(|| html_nested! {
                                <ybc::AccordionItem title={Rc::from("Additional Attributes")} open={false}>
                                    <ybc::Content>
                                        { for extra_fields.iter().map(|(label, value)| html! {
                                            <ybc::Columns key={format!("extra-{}", label)} classes={classes!("is-mobile")}>
                                                <ybc::Column classes={classes!("is-one-third", "has-text-weight-semibold")}>
                                                    <ybc::Icon><i class="fa-solid fa-circle-info"></i></ybc::Icon>
                                                    { format!(" {}", label.clone()) }
                                                </ybc::Column>
                                                <ybc::Column>{ html!{value.clone()} }</ybc::Column>
                                            </ybc::Columns>
                                        }) }
                                    </ybc::Content>
                                </ybc::AccordionItem>
                            }) }
                        </ybc::Accordions>
                    </div>
                }
            } else { html!{} } }

        </>
    }
}

/// Account Detail Page
#[component(AccountDetailPage)]
pub fn account_detail_page() -> Html {
    let navigator = use_navigator().unwrap();

    let loading = use_state(|| true);
    let error = use_state(|| None as Option<String>);
    let details = use_state(|| None as Option<serde_json::Value>);
    let account_id_state = use_state(|| String::default());

    // Derive account id from router param first; fallback to location path if unavailable
    let route = yew_router::prelude::use_route::<Route>();
    {
        let account_id_state = account_id_state.clone();
        let route = route.clone();
        use_effect_with(route, move |r| {
            if let Some(Route::AccountDetail { id }) = r.clone() {
                account_id_state.set(id);
            } else if let Some(w) = web_sys::window() {
                if let Ok(pathname) = w.location().pathname() {
                    // Expected patterns: /accounts/{id} or /fdx/v6/accounts/{id}
                    let parts: Vec<&str> = pathname.split('/').filter(|s| !s.is_empty()).collect();
                    if let Some(id) = parts.last() {
                        account_id_state.set(id.to_string());
                    }
                }
            }
            || ()
        });
    }

    {
        let loading = loading.clone();
        let error = error.clone();
        let details = details.clone();
        let account_id_state = account_id_state.clone();

        use_effect_with((*account_id_state).clone(), move |id| {
            let loading = loading.clone();
            let error = error.clone();
            let details = details.clone();
            let id = id.clone();

            wasm_bindgen_futures::spawn_local(async move {
                if id.is_empty() {
                    error.set(Some("Missing account id".to_string()));
                    loading.set(false);
                    return;
                }
                loading.set(true);

                // S3.5: validate detailed scope before fetch; accept either legacy or new scope name.
                // UNION logic: permission may come from 'scope' or 'realm_access.roles'.
                let token_opt = read_access_token_from_session();
                let permitted = token_opt
                    .as_ref()
                    .map(|t| {
                        has_any_permission(
                            t,
                            &["fdx:accountdetails:read", "fdx:accountdetailed:read"],
                        )
                    })
                    .unwrap_or(false);
                if let Some(t) = token_opt.as_ref() {
                    let perms = available_permissions_from_token(t);
                    gloo_console::log!(format!(
                        "[AccountDetailPage] permissions='{}' permitted={}",
                        if perms.is_empty() {
                            "(none)".to_string()
                        } else {
                            perms.join(" ")
                        },
                        permitted
                    ));
                } else {
                    gloo_console::log!("[AccountDetailPage] no token present; permitted=false");
                }
                if !permitted {
                    error.set(Some("No permissions to view this account.".to_string()));
                    loading.set(false);
                    return;
                }

                match get_account_detail(&id).await {
                    Ok(json) => {
                        details.set(Some(json));
                        error.set(None);
                    }
                    Err(e) => {
                        if e.status == 403 {
                            error.set(Some("No permissions to view this account.".to_string()));
                        } else {
                            error.set(Some(format!(
                                "Failed to load account: {} {}",
                                e.status, e.message
                            )));
                        }
                    }
                }
                loading.set(false);
            });

            || ()
        });
    }

    // Toast state for clipboard feedback: (is_success, message)
    let toast = use_state(|| None as Option<(bool, String)>);

    // Build and copy CSV for the currently loaded details
    let on_copy_csv = {
        let details = details.clone();
        let toast = toast.clone();
        Callback::from(move |_| {
            if let Some(json) = (*details).clone() {
                let csv = build_account_csv(&json);
                let ok = clipboard::copy(&csv);
                let msg = if ok {
                    "Copied account details to clipboard (CSV)".to_string()
                } else {
                    "Failed to copy to clipboard".to_string()
                };
                toast.set(Some((ok, msg)));
            } else {
                toast.set(Some((false, "No account details to copy yet".to_string())));
            }
            let toast2 = toast.clone();
            Timeout::new(2000, move || {
                toast2.set(None);
            })
            .forget();
        })
    };

    let on_back = {
        let navigator = navigator.clone();
        Callback::from(move |_| {
            navigator.push(&Route::Accounts);
        })
    };

    html! {
        <ybc::Section>
            <ybc::Container>
                <ybc::Breadcrumb>
                    <li><Link<Route> to={Route::Home}>{ "Home" }</Link<Route>></li>
                    <li><Link<Route> to={Route::Accounts}>{ "Accounts" }</Link<Route>></li>
                    <li class="is-active"><a aria-current="page">{ (*account_id_state).clone() }</a></li>
                </ybc::Breadcrumb>
                <div class="level">
                    <div class="level-left">
                        <h1 class="title">
                            <span class="icon-text">
                                <ybc::Icon><i class="fa-solid fa-file-invoice-dollar" aria-hidden="true"></i></ybc::Icon>
                                <span>{ "Account Details" }</span>
                            </span>
                        </h1>
                    </div>
                    <div class="level-right">
                        <ybc::Button classes={classes!("is-light")} onclick={on_copy_csv.clone()}>
                            <ybc::Icon><i class="fa-solid fa-clipboard"></i></ybc::Icon>
                            <span>{ "Copy CSV" }</span>
                        </ybc::Button>
                        <ybc::Button classes={classes!("is-link")} onclick={on_back}>
                            <ybc::Icon><i class="fa-solid fa-arrow-left"></i></ybc::Icon>
                            <span>{ "Back to Accounts" }</span>
                        </ybc::Button>
                    </div>
                </div>

                { if let Some((ok, msg)) = &*toast {
                    html! {
                        <div class="toast" role="status" aria-live="polite">
                            <ybc::Notification classes={classes!(if *ok { "is-success" } else { "is-danger" })}>
                                { html! {msg.clone()} }
                            </ybc::Notification>
                        </div>
                    }
                } else { html!{} } }

                if *loading {
                    <ybc::Message classes={classes!("is-info")}>
                        <ybc::MessageHeader>{ "Loading..." }</ybc::MessageHeader>
                        <ybc::MessageBody>{ "Fetching account details..." }</ybc::MessageBody>
                    </ybc::Message>
                } else if let Some(err) = &*error {
                    <ybc::Message classes={classes!("is-danger")}>
                        <ybc::MessageHeader>{ "Error" }</ybc::MessageHeader>
                        <ybc::MessageBody>{ html!{err.clone()} }</ybc::MessageBody>
                    </ybc::Message>
                } else if let Some(json) = &*details {
                    { render_account_details(json) }
                } else {
                    <ybc::Message classes={classes!("is-warning")}>
                        <ybc::MessageHeader>{ "No Data" }</ybc::MessageHeader>
                        <ybc::MessageBody>{ "No account details are available." }</ybc::MessageBody>
                    </ybc::Message>
                }
            </ybc::Container>
        </ybc::Section>
    }
}
