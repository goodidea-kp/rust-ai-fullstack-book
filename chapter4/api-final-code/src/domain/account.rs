/*!
Account domain model

- Purpose: Domain-centric representation of an Account with minimal, meaningful fields.
- Builder pattern provided for ergonomic construction with clear ownership.
- Ownership/Borrowing: builder methods use &mut self for internal mutability during construction;
  build() consumes the builder (move semantics) and returns an owned Account.
- Entities should generally not be Clone to preserve uniqueness.
- Beacons: consistent builder and TryFrom mappings provide recognizable patterns for fast comprehension.
- Assistant confirmation: All changes will be proposed as SEARCH/REPLACE blocks exactly per the provided rules.
*/

use crate::models;
use uuid::Uuid;

//// Domain Account entity (unique, not Clone).
#[derive(Debug)]
#[allow(dead_code)]
pub struct Account {
    /// Unique identifier of the account (domain-owned string).
    pub id: String,
    /// Category of the account (reuse generated enum type).
    pub category: models::AccountCategory,
    /// Optional user-facing nickname.
    pub nickname: Option<String>,
    /// Optional marketed product name.
    pub product_name: Option<String>,

    /// Optional marketed product ID.
    pub product_id: Option<String>,
    /// Optional description of the account.
    pub description: Option<String>,
    /// Optional status string. Note: DB stores TEXT; models use enum.
    /// If you prefer aligning with models::AccountStatus, let me know and I'll adjust mapping.
    pub status: Option<String>,

    /// Account open date.
    pub account_open_date: Option<chrono::NaiveDate>,
    /// Account close date.
    pub account_close_date: Option<chrono::NaiveDate>,

    /// Timestamps (from DB). Not present on models::Account; set by repository.
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl Account {
    /// Start an Account builder with the required account category.
    #[inline]
    pub fn builder(category: models::AccountCategory) -> AccountBuilder {
        AccountBuilder::new(category)
    }
}

/// Fluent builder for Account.
/// Methods take &mut self and return &mut Self for chaining via internal mutability.
/// The final build consumes the builder and returns an owned Account (move semantics).
#[derive(Debug)]
#[allow(dead_code)]
pub struct AccountBuilder {
    id: Option<String>,
    category: models::AccountCategory,
    nickname: Option<String>,
    product_name: Option<String>,

    product_id: Option<String>,
    description: Option<String>,
    status: Option<String>,
    account_open_date: Option<chrono::NaiveDate>,
    account_close_date: Option<chrono::NaiveDate>,
    created_at: Option<chrono::DateTime<chrono::Utc>>,
    updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl AccountBuilder {
    #[inline]
    pub fn new(category: models::AccountCategory) -> Self {
        Self {
            id: None,
            category,
            nickname: None,
            product_name: None,
            product_id: None,
            description: None,
            status: None,
            account_open_date: None,
            account_close_date: None,
            created_at: None,
            updated_at: None,
        }
    }

    /// Set the account id (optional). If not provided, a UUID v4 will be generated.
    #[inline]
    pub fn id(&mut self, id: impl Into<String>) -> &mut Self {
        self.id = Some(id.into());
        self
    }

    /// Set the account nickname (optional).
    #[inline]
    pub fn nickname(&mut self, nickname: impl Into<String>) -> &mut Self {
        self.nickname = Some(nickname.into());
        self
    }

    /// Set the product name (optional).
    #[inline]
    pub fn product_name(&mut self, product_name: impl Into<String>) -> &mut Self {
        self.product_name = Some(product_name.into());
        self
    }

    /// Set the product id (optional).
    #[inline]
    pub fn product_id(&mut self, product_id: impl Into<String>) -> &mut Self {
        self.product_id = Some(product_id.into());
        self
    }

    /// Set the description (optional).
    #[inline]
    pub fn description(&mut self, description: impl Into<String>) -> &mut Self {
        self.description = Some(description.into());
        self
    }

    /// Set the status (optional). Note: stored as TEXT in DB.
    #[inline]
    pub fn status(&mut self, status: impl Into<String>) -> &mut Self {
        self.status = Some(status.into());
        self
    }

    /// Set the account open date (optional).
    #[inline]
    pub fn account_open_date(&mut self, date: chrono::NaiveDate) -> &mut Self {
        self.account_open_date = Some(date);
        self
    }

    /// Set the account close date (optional).
    #[inline]
    pub fn account_close_date(&mut self, date: chrono::NaiveDate) -> &mut Self {
        self.account_close_date = Some(date);
        self
    }

    /// Set created_at timestamp (optional; usually set by repository).
    #[inline]
    pub fn created_at(&mut self, ts: chrono::DateTime<chrono::Utc>) -> &mut Self {
        self.created_at = Some(ts);
        self
    }

    /// Set updated_at timestamp (optional; usually set by repository).
    #[inline]
    pub fn updated_at(&mut self, ts: chrono::DateTime<chrono::Utc>) -> &mut Self {
        self.updated_at = Some(ts);
        self
    }

    /// Consume the builder and create the Account.
    /// If id was not provided, a UUID v4 string is generated.
    #[inline]
    pub fn build(self) -> Account {
        Account {
            id: self.id.unwrap_or_else(|| Uuid::new_v4().to_string()),
            category: self.category,
            nickname: self.nickname,
            product_name: self.product_name,
            product_id: self.product_id,
            description: self.description,
            status: self.status,
            account_open_date: self.account_open_date,
            account_close_date: self.account_close_date,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

/// Create a domain Account from the generated API model.
/// Notes:
/// - Moves the provided model into the domain entity (no cloning of large structures).
/// - If the source model is missing an account_id, a UUID v4 is generated to ensure uniqueness.
impl TryFrom<models::Account> for Account {
    type Error = &'static str;

    fn try_from(src: models::Account) -> Result<Self, Self::Error> {
        let id = src.account_id.unwrap_or_else(|| Uuid::new_v4().to_string());

        Ok(Account {
            id,
            category: src.account_category,
            nickname: src.nickname,
            product_name: src.product_name,
            product_id: src.product_id,
            description: src.description,
            // models::Account.status is an enum; DB stores TEXT. Keep domain as String for now.
            status: src.status.map(|s| format!("{:?}", s)),
            account_open_date: src.account_open_date,
            account_close_date: src.account_close_date,
            // Not present on models; repository will populate when fetched from DB.
            created_at: None,
            updated_at: None,
        })
    }
}
