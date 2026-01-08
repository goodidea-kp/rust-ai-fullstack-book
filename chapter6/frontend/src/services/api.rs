use serde::Deserialize;

use super::api_client::{ApiClient, ApiError};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AccountSummary {
    #[serde(rename = "accountId")]
    pub account_id: Option<String>,
    #[serde(rename = "nickname")]
    pub nickname: Option<String>,
    #[serde(rename = "categoryId")]
    pub category_id: Option<String>,
    #[serde(rename = "openDate")]
    pub open_date: Option<String>,
    #[serde(rename = "closeDate")]
    pub close_date: Option<String>,
    #[serde(rename = "status")]
    pub status: Option<String>,

    // Additional fields to show in UI when provided by backend
    #[serde(rename = "productName")]
    pub product_name: Option<String>,
    #[serde(rename = "productId")]
    pub product_id: Option<String>,
    #[serde(rename = "description")]
    pub description: Option<String>,

    // Backend may not currently provide these; include for forward compatibility
    #[serde(rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<String>,
}

// UI filter mapped to API category_id values
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountCategoryFilter {
    All,
    LOAN,
    LOC,
    ANNUITY,
}

impl AccountCategoryFilter {
    // Map UI selection to API enum string expected by backend (FDX enum)
    pub fn to_api_value(&self) -> Option<&'static str> {
        match self {
            AccountCategoryFilter::All => None,
            AccountCategoryFilter::LOAN => Some("LOAN_ACCOUNT"),
            AccountCategoryFilter::LOC => Some("LOC_ACCOUNT"),
            AccountCategoryFilter::ANNUITY => Some("ANNUITY_ACCOUNT"),
        }
    }
}

/// Fetch accounts with optional filters
pub async fn get_accounts_filtered(
    category: Option<AccountCategoryFilter>,
    start_date: Option<String>,
    end_date: Option<String>,
) -> Result<Vec<AccountSummary>, ApiError> {
    let client = ApiClient::new();

    let query = build_accounts_query_params(category, start_date, end_date);
    let path = if query.is_empty() {
        "/accounts".to_string()
    } else {
        format!("/accounts{}", query)
    };

    client.get::<Vec<AccountSummary>>(&path).await
}

pub async fn get_accounts() -> Result<Vec<AccountSummary>, ApiError> {
    get_accounts_filtered(None, None, None).await
}

/// Fetch a single account details by id. Returns raw JSON so UI can render available fields.
pub async fn get_account_detail(account_id: &str) -> Result<serde_json::Value, ApiError> {
    let client = ApiClient::new();
    let path = format!("/accounts/{}", account_id);
    client.get::<serde_json::Value>(&path).await
}

/// Lightweight list item for Accounts table (id, status, balance)
#[derive(Debug, Clone, PartialEq)]
pub struct AccountListItem {
    pub account_id: String,
    pub nickname: String,
    pub status: String,
    pub balance: String,
}

/// Fetch accounts and map to lightweight rows with best-available balance.
/// Works with either:
/// - Array of Account objects
/// - { "accounts": [ AccountWithDetails | Account ] }
pub async fn get_accounts_list_rows(
    category: Option<AccountCategoryFilter>,
    start_date: Option<String>,
    end_date: Option<String>,
) -> Result<Vec<AccountListItem>, ApiError> {
    let client = ApiClient::new();
    let query = build_accounts_query_params(category, start_date, end_date);
    let path = if query.is_empty() {
        "/accounts".to_string()
    } else {
        format!("/accounts{}", query)
    };

    let value = client.get::<serde_json::Value>(&path).await?;

    // Resolve list of items from response
    let items: Vec<serde_json::Value> =
        if let Some(arr) = value.get("accounts").and_then(|v| v.as_array()) {
            arr.clone()
        } else if let Some(arr) = value.as_array() {
            arr.clone()
        } else {
            Vec::new()
        };

    let mut rows: Vec<AccountListItem> = Vec::with_capacity(items.len());

    for item in items.into_iter() {
        // Support enum-like variants: {"LoanAccount": {...}}, {"LineOfCreditAccount": {...}}, etc.
        let details = if let Some(obj) = item.get("LoanAccount") {
            obj.clone()
        } else if let Some(obj) = item.get("LineOfCreditAccount") {
            obj.clone()
        } else if let Some(obj) = item.get("AnnuityAccount") {
            obj.clone()
        } else {
            item
        };

        let account_id = details
            .get("accountId")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();

        let status = details
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();

        let nickname = details
            .get("nickname")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();

        // Helper to pick first present value among keys and format if numeric
        let pick_formatted = |obj: &serde_json::Value, keys: &[&str]| -> Option<String> {
            for k in keys {
                if let Some(v) = obj.get(k) {
                    if let Some(n) = v.as_f64() {
                        return Some(format!("{:.2}", n));
                    }
                    if let Some(s) = v.as_str() {
                        if !s.is_empty() && s != "null" {
                            return Some(s.to_string());
                        }
                    }
                }
            }
            None
        };

        // Choose remaining balance for loans first, then other common balances
        let balance = pick_formatted(
            &details,
            &[
                "remainingBalance",
                "remainingPrincipalBalance",
                "currentPrincipalBalance",
                "principalBalance",
                "currentBalance",
                "availableBalance",
                "balance",
            ],
        )
        .unwrap_or_default();

        rows.push(AccountListItem {
            account_id,
            nickname,
            status,
            balance,
        });
    }

    Ok(rows)
}

/// Client-side filter by nickname with case-insensitive, partial match.
/// Returns original list when query is empty.
pub fn filter_accounts_by_nickname(
    list: Vec<AccountListItem>,
    query: String,
) -> Vec<AccountListItem> {
    let query_lowercase = query.to_lowercase();
    if query_lowercase.is_empty() {
        return list;
    }
    list.into_iter()
        .filter(|account| account.nickname.to_lowercase().contains(&query_lowercase))
        .collect()
}

/// Build the query string for accounts filtering. Returns an empty String if no filters provided.
/// Output starts with '?' when non-empty, using camelCase param names expected by backend.
pub(crate) fn build_accounts_query_params(
    category: Option<AccountCategoryFilter>,
    start_date: Option<String>,
    end_date: Option<String>,
) -> String {
    let mut qs: Vec<String> = Vec::new();

    if let Some(cat) = category.and_then(|c| c.to_api_value().map(|s| s.to_string())) {
        qs.push(format!("categoryId={}", cat));
    }
    if let Some(sd) = start_date.filter(|s| !s.is_empty()) {
        let sd_clean: String = sd.chars().take(10).collect();
        qs.push(format!("startDate={}", sd_clean));
    }
    if let Some(ed) = end_date.filter(|s| !s.is_empty()) {
        let ed_clean: String = ed.chars().take(10).collect();
        qs.push(format!("endDate={}", ed_clean));
    }

    if qs.is_empty() {
        String::new()
    } else {
        format!("?{}", qs.join("&"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_category_enums() {
        assert_eq!(
            AccountCategoryFilter::LOAN.to_api_value(),
            Some("LOAN_ACCOUNT")
        );
        assert_eq!(
            AccountCategoryFilter::LOC.to_api_value(),
            Some("LOC_ACCOUNT")
        );
        assert_eq!(
            AccountCategoryFilter::ANNUITY.to_api_value(),
            Some("ANNUITY_ACCOUNT")
        );
        assert_eq!(AccountCategoryFilter::All.to_api_value(), None);
    }

    #[test]
    fn builds_query_with_all_params_and_trims_dates() {
        let q = build_accounts_query_params(
            Some(AccountCategoryFilter::LOC),
            Some("2025-01-02T15:04:05Z".to_string()),
            Some("2025-01-31T23:59:59Z".to_string()),
        );
        assert_eq!(
            q,
            "?categoryId=LOC_ACCOUNT&startDate=2025-01-02&endDate=2025-01-31"
        );
    }

    #[test]
    fn builds_query_with_only_dates() {
        let q = build_accounts_query_params(
            None,
            Some("2025-01-02".to_string()),
            Some("2025-01-31".to_string()),
        );
        assert_eq!(q, "?startDate=2025-01-02&endDate=2025-01-31");
    }

    #[test]
    fn builds_query_empty_when_no_filters() {
        let q = build_accounts_query_params(None, None, None);
        assert_eq!(q, "");
    }

    #[test]
    fn filter_returns_all_when_query_empty() {
        let rows = vec![
            AccountListItem {
                account_id: "1".into(),
                nickname: "Loan A".into(),
                status: "OPEN".into(),
                balance: "10.00".into(),
            },
            AccountListItem {
                account_id: "2".into(),
                nickname: "Checking".into(),
                status: "OPEN".into(),
                balance: "20.00".into(),
            },
        ];
        let filtered = filter_accounts_by_nickname(rows.clone(), "".into());
        assert_eq!(filtered.len(), rows.len());
    }

    #[test]
    fn filter_is_case_insensitive_and_partial() {
        let rows = vec![
            AccountListItem {
                account_id: "1".into(),
                nickname: "Home Loan".into(),
                status: "OPEN".into(),
                balance: "10.00".into(),
            },
            AccountListItem {
                account_id: "2".into(),
                nickname: "Auto-Loan".into(),
                status: "OPEN".into(),
                balance: "20.00".into(),
            },
            AccountListItem {
                account_id: "3".into(),
                nickname: "Savings".into(),
                status: "OPEN".into(),
                balance: "30.00".into(),
            },
        ];
        let filtered = filter_accounts_by_nickname(rows, "loan".into());
        assert_eq!(filtered.len(), 2);
        assert!(
            filtered
                .iter()
                .all(|a| a.nickname.to_lowercase().contains("loan"))
        );
    }

    #[test]
    fn filter_returns_empty_when_no_match() {
        let rows = vec![
            AccountListItem {
                account_id: "1".into(),
                nickname: "Checking".into(),
                status: "OPEN".into(),
                balance: "10.00".into(),
            },
            AccountListItem {
                account_id: "2".into(),
                nickname: "Savings".into(),
                status: "OPEN".into(),
                balance: "20.00".into(),
            },
        ];
        let filtered = filter_accounts_by_nickname(rows, "Loan".into());
        assert!(filtered.is_empty());
    }
}
