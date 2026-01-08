use openapi::domain::account::Account;
use openapi::models;

#[test]
fn account_builder_generates_id_and_sets_fields() {
    // Given
    let category = models::AccountCategory::DepositAccount;

    // When
    let mut builder = Account::builder(category);
    let open_date = chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
    let close_date = chrono::NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
    let created_at = chrono::Utc::now();
    let updated_at = created_at;
    builder
        .nickname("My Checking")
        .product_name("Everyday Checking")
        .product_id("pid-001")
        .description("Everyday Checking account")
        .status("OPEN")
        .account_open_date(open_date)
        .account_close_date(close_date)
        .created_at(created_at)
        .updated_at(updated_at);
    let account = builder.build();

    // Then
    assert_eq!(account.category, models::AccountCategory::DepositAccount);
    assert_eq!(account.nickname.as_deref(), Some("My Checking"));
    assert_eq!(account.product_name.as_deref(), Some("Everyday Checking"));
    assert_eq!(account.product_id.as_deref(), Some("pid-001"));
    assert_eq!(
        account.description.as_deref(),
        Some("Everyday Checking account")
    );
    assert_eq!(account.status.as_deref(), Some("OPEN"));
    assert_eq!(account.account_open_date, Some(open_date));
    assert_eq!(account.account_close_date, Some(close_date));
    assert_eq!(account.created_at, Some(created_at));
    assert_eq!(account.updated_at, Some(updated_at));

    // ID should be a non-empty string by default (do not assume UUID format)
    assert!(!account.id.is_empty());
}

#[test]
fn try_from_models_account_uses_existing_id_or_generates_one() {
    // Case 1: Source has no account_id -> generated
    let src1 = models::Account::new(models::AccountCategory::LoanAccount);
    let acc1 = Account::try_from(src1).expect("convert");
    assert!(!acc1.id.is_empty());

    // Case 2: Source provides an account_id -> preserved
    let mut src2 = models::Account::new(models::AccountCategory::AnnuityAccount);
    src2.account_id = Some("custom-id-123".to_string());
    let acc2 = Account::try_from(src2).expect("convert");
    assert_eq!(acc2.id, "custom-id-123");
}
