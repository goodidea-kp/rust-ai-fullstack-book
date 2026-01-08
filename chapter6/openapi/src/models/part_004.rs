use super::*;
impl std::str::FromStr for ActorType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BATCH" => std::result::Result::Ok(ActorType::Batch),
            "USER" => std::result::Result::Ok(ActorType::User),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// U.S. domestic address or a foreign address with country other than 'US'
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Address {
    /// String of maximum length 64
    #[serde(rename = "line1")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line1: Option<String>,
    /// String of maximum length 64
    #[serde(rename = "line2")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,
    /// String of maximum length 64
    #[serde(rename = "line3")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line3: Option<String>,
    /// String of maximum length 64
    #[serde(rename = "city")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// String of maximum length 64
    #[serde(rename = "region")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Postal code
    #[serde(rename = "postalCode")]
    #[validate(length(max = 16), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Country code
    #[serde(rename = "country")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<models::Iso3166CountryCode>,
}
impl Address {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Address {
        Address {
            line1: None,
            line2: None,
            line3: None,
            city: None,
            region: None,
            postal_code: None,
            country: None,
        }
    }
}
/// Converts the Address value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.line1
                .as_ref()
                .map(|line1| ["line1".to_string(), line1.to_string()].join(",")),
            self.line2
                .as_ref()
                .map(|line2| ["line2".to_string(), line2.to_string()].join(",")),
            self.line3
                .as_ref()
                .map(|line3| ["line3".to_string(), line3.to_string()].join(",")),
            self.city
                .as_ref()
                .map(|city| ["city".to_string(), city.to_string()].join(",")),
            self.region
                .as_ref()
                .map(|region| ["region".to_string(), region.to_string()].join(",")),
            self.postal_code
                .as_ref()
                .map(|postal_code| ["postalCode".to_string(), postal_code.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Address value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Address {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub line1: Vec<String>,
            pub line2: Vec<String>,
            pub line3: Vec<String>,
            pub city: Vec<String>,
            pub region: Vec<String>,
            pub postal_code: Vec<String>,
            pub country: Vec<models::Iso3166CountryCode>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Address".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "line1" => intermediate_rep.line1.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "line2" => intermediate_rep.line2.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "line3" => intermediate_rep.line3.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "city" => intermediate_rep.city.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "region" => intermediate_rep.region.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "postalCode" => intermediate_rep.postal_code.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "country" => intermediate_rep.country.push(
                        <models::Iso3166CountryCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Address".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Address {
            line1: intermediate_rep.line1.into_iter().next(),
            line2: intermediate_rep.line2.into_iter().next(),
            line3: intermediate_rep.line3.into_iter().next(),
            city: intermediate_rep.city.into_iter().next(),
            region: intermediate_rep.region.into_iter().next(),
            postal_code: intermediate_rep.postal_code.into_iter().next(),
            country: intermediate_rep.country.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Address>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Address>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Address - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Address> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Address as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Address - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The categories of balance transfers and cash advances. One of:   * `BALANCE_TRANSFER`: Balance transfers   * `CASH_ADVANCE`: Other cash advance   * `CHECK_CASH_ADVANCE`: Cash advance in the form of a check   * `DIRECT_DEPOSIT_CASH_ADVANCE`: Cash advance in the form of direct deposit to an account   * `OTC_CASH_ADVANCE`: Over the counter (OTC) cash advance at a bank or financial institution branch
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AdvanceType {
    #[serde(rename = "BALANCE_TRANSFER")]
    BalanceTransfer,
    #[serde(rename = "CASH_ADVANCE")]
    CashAdvance,
    #[serde(rename = "CHECK_CASH_ADVANCE")]
    CheckCashAdvance,
    #[serde(rename = "DIRECT_DEPOSIT_CASH_ADVANCE")]
    DirectDepositCashAdvance,
    #[serde(rename = "OTC_CASH_ADVANCE")]
    OtcCashAdvance,
}
impl validator::Validate for AdvanceType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for AdvanceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AdvanceType::BalanceTransfer => write!(f, "BALANCE_TRANSFER"),
            AdvanceType::CashAdvance => write!(f, "CASH_ADVANCE"),
            AdvanceType::CheckCashAdvance => write!(f, "CHECK_CASH_ADVANCE"),
            AdvanceType::DirectDepositCashAdvance => {
                write!(f, "DIRECT_DEPOSIT_CASH_ADVANCE")
            }
            AdvanceType::OtcCashAdvance => write!(f, "OTC_CASH_ADVANCE"),
        }
    }
}
impl std::str::FromStr for AdvanceType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BALANCE_TRANSFER" => std::result::Result::Ok(AdvanceType::BalanceTransfer),
            "CASH_ADVANCE" => std::result::Result::Ok(AdvanceType::CashAdvance),
            "CHECK_CASH_ADVANCE" => std::result::Result::Ok(AdvanceType::CheckCashAdvance),
            "DIRECT_DEPOSIT_CASH_ADVANCE" => {
                std::result::Result::Ok(AdvanceType::DirectDepositCashAdvance)
            }
            "OTC_CASH_ADVANCE" => std::result::Result::Ok(AdvanceType::OtcCashAdvance),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// An annuity account type
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct AnnuityAccount {
    #[serde(rename = "accountCategory")]
    pub account_category: crate::types::Object,
    /// Value for a unique identifier
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Present if an error was encountered while retrieving this account
    #[serde(rename = "error")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<models::Error>,
    /// Account type
    #[serde(rename = "accountType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<models::AccountType>,
    /// Full account number for the end user for this account at the owning institution. If not masked this is sensitive data which should only be exchanged if encrypted. Deprecated with FDX v6.4, instead return through the `getAccountPaymentNetworks` operation as either `identifier` of `TOKENIZED_ACCOUNT_NUMBER` or as encrypted payload with `identifier` of `ACCOUNT_NUMBER`
    #[serde(rename = "accountNumber")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_number: Option<String>,
    /// Account display number for the end user's handle at the owning institution. This is to be displayed by the Interface Provider
    #[serde(rename = "accountNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_number_display: Option<String>,
    /// Value for a unique identifier
    #[serde(rename = "productId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Marketed product name for this account. Used in UIs to assist in account selection
    #[serde(rename = "productName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_name: Option<String>,
    /// Name given by the user. Used in UIs to assist in account selection
    #[serde(rename = "nickname")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// Account status. Suggested values are: OPEN, CLOSED, PENDINGOPEN, PENDINGCLOSE, PAID, DELINQUENT, NEGATIVECURRENTBALANCE, RESTRICTED
    #[serde(rename = "status")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<models::AccountStatus>,
    /// Description of account
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "accountOpenDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_open_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "accountCloseDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_close_date: Option<chrono::naive::NaiveDate>,
    /// Account currency
    #[serde(rename = "currency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<models::Currency>,
    /// Array of Financial institution-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
    /// Value for a unique identifier
    #[serde(rename = "parentAccountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_account_id: Option<String>,
    /// The name of the line of business of this account, when type is OTHER
    #[serde(rename = "lineOfBusiness")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_of_business: Option<String>,
    /// The enumerated line of business of this account, one of COMMERCIAL, CONSUMER, SMALL_BUSINESS, OTHER. For type OTHER, add your other line of business name in property `lineOfBusiness`
    #[serde(rename = "lineOfBusinessType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_of_business_type: Option<models::LineOfBusinessType>,
    /// The routing transit number (RTN) associated with the account number at the owning institution. FDX v6.3 adds separate bankInstitutionId and bankTransitId properties and deprecates the prior approach to use this field for concatenated Canadian institution IDs. Deprecated with FDX v6.4, instead return through the `getAccountPaymentNetworks` operation as `bankId` for U.S. institutions or `bankInstitutionId` and `bankTransitId` for Canadian institutions
    #[serde(rename = "routingTransitNumber")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing_transit_number: Option<String>,
    /// ASSET (positive transaction amount increases balance), LIABILITY (positive transaction amount decreases balance)
    #[serde(rename = "balanceType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_type: Option<models::BalanceType>,
    /// Contact information associated with this account. Deprecated in release V6.3.1 and will be removed in next major release. Provider should return contact in the getAccountContact operation
    #[serde(rename = "contact")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<models::AccountContact>,
    /// Interest Rate of Account Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "interestRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_rate: Option<f64>,
    /// FIXED or VARIABLE Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "interestRateType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_rate_type: Option<models::InterestRateType>,
    /// Date of account's interest rate Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "interestRateAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_rate_as_of: Option<chrono::DateTime<chrono::Utc>>,
    /// Previous Interest Rate of Account Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "priorInterestRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_interest_rate: Option<f64>,
    /// Variable rate index name such as EONIA, EURIBOR, EURREPO, FEFUND, LIBOR, PRIME, SOFR, SONIA, etc. Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "interestRateIndex")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_rate_index: Option<String>,
    /// Flag that indicates if there is an early penalty for withdrawal/payoff
    #[serde(rename = "earlyPenaltyFlag")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub early_penalty_flag: Option<bool>,
    /// Account is eligible for incoming transfers from accounts at the same institution
    #[serde(rename = "transferIn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_in: Option<bool>,
    /// Account is eligible for outgoing transfers to accounts at the same institution
    #[serde(rename = "transferOut")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_out: Option<bool>,
    /// Defines account's ability to participate in bill payments
    #[serde(rename = "billPayStatus")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_pay_status: Option<models::AccountBillPayStatus>,
    /// String of maximum length 64
    #[serde(rename = "micrNumber")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub micr_number: Option<String>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "lastActivityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity_date: Option<chrono::naive::NaiveDate>,
    /// Value for a unique identifier
    #[serde(rename = "rewardProgramId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_program_id: Option<String>,
    /// Default is false. If present and true, a call to retrieve transactions will not return any further details about this account. This is an optimization that allows an FDX API server to return transactions and account details in a single call
    #[serde(rename = "transactionsIncluded")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions_included: Option<bool>,
    /// The country and region of the account's legal jurisdiction
    #[serde(rename = "domicile")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domicile: Option<models::Domicile>,
    /// The Canadian 3-digit Institution (FID) associated with the account number, including leading zeros
    #[serde(rename = "bankInstitutionId")]
    #[validate(
        regex(path = *RE_ANNUITYACCOUNT_BANK_INSTITUTION_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_institution_id: Option<String>,
    /// The Canadian 5-digit Transit number associated with the account number, including leading zeros
    #[serde(rename = "bankTransitId")]
    #[validate(
        regex(path = *RE_ANNUITYACCOUNT_BANK_TRANSIT_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_transit_id: Option<String>,
    /// The periodic (usually monthly) interest rate earned on the account
    #[serde(rename = "earnedInterest")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earned_interest: Option<models::InterestRate>,
    /// Indicates type of payout such as immediate or deferred
    #[serde(rename = "payoutType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_type: Option<models::PayoutType>,
    /// The type of annuity product, e.g. Fixed or Variable
    #[serde(rename = "policyProductType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_product_type: Option<models::PolicyProductType>,
    /// Amount paid out, based on mode frequency
    #[serde(rename = "payoutAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_amount: Option<f64>,
    /// Frequency of annuity payments
    #[serde(rename = "payoutMode")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_mode: Option<models::PayoutMode>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "payoutStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_start_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "payoutEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_end_date: Option<chrono::naive::NaiveDate>,
    /// Total number of payouts
    #[serde(rename = "numberModalPayouts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_modal_payouts: Option<i32>,
    /// Cash surrender value (net) available if contract is surrendered
    #[serde(rename = "surrenderValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surrender_value: Option<f64>,
    /// Percentage of the accumulated value to be paid to the payee each year; used exclusive of payoutChangeAmount
    #[serde(rename = "payoutChangePercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_change_percentage: Option<f64>,
    /// Incremental modal amount (positive or negative) by which the payout amount will be changed; used exclusive of payoutPercentage
    #[serde(rename = "payoutChangeAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_change_amount: Option<f64>,
    /// The number of modal periods comprising the duration of the certain period of an annuity payout
    #[serde(rename = "periodCertainType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_certain_type: Option<models::PeriodCertainType>,
}
impl AnnuityAccount {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> AnnuityAccount {
        AnnuityAccount {
            account_category,
            account_id: None,
            error: None,
            account_type: None,
            account_number: None,
            account_number_display: None,
            product_id: None,
            product_name: None,
            nickname: None,
            status: None,
            description: None,
            account_open_date: None,
            account_close_date: None,
            currency: None,
            fi_attributes: None,
            parent_account_id: None,
            line_of_business: None,
            line_of_business_type: None,
            routing_transit_number: None,
            balance_type: None,
            contact: None,
            interest_rate: None,
            interest_rate_type: None,
            interest_rate_as_of: None,
            prior_interest_rate: None,
            interest_rate_index: None,
            early_penalty_flag: None,
            transfer_in: None,
            transfer_out: None,
            bill_pay_status: None,
            micr_number: None,
            last_activity_date: None,
            reward_program_id: None,
            transactions_included: None,
            domicile: None,
            bank_institution_id: None,
            bank_transit_id: None,
            earned_interest: None,
            payout_type: None,
            policy_product_type: None,
            payout_amount: None,
            payout_mode: None,
            payout_start_date: None,
            payout_end_date: None,
            number_modal_payouts: None,
            surrender_value: None,
            payout_change_percentage: None,
            payout_change_amount: None,
            period_certain_type: None,
        }
    }
}
/// Converts the AnnuityAccount value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for AnnuityAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            self.account_number.as_ref().map(|account_number| {
                ["accountNumber".to_string(), account_number.to_string()].join(",")
            }),
            self.account_number_display
                .as_ref()
                .map(|account_number_display| {
                    [
                        "accountNumberDisplay".to_string(),
                        account_number_display.to_string(),
                    ]
                    .join(",")
                }),
            self.product_id
                .as_ref()
                .map(|product_id| ["productId".to_string(), product_id.to_string()].join(",")),
            self.product_name.as_ref().map(|product_name| {
                ["productName".to_string(), product_name.to_string()].join(",")
            }),
            self.nickname
                .as_ref()
                .map(|nickname| ["nickname".to_string(), nickname.to_string()].join(",")),
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.parent_account_id.as_ref().map(|parent_account_id| {
                ["parentAccountId".to_string(), parent_account_id.to_string()].join(",")
            }),
            self.line_of_business.as_ref().map(|line_of_business| {
                ["lineOfBusiness".to_string(), line_of_business.to_string()].join(",")
            }),
            self.routing_transit_number
                .as_ref()
                .map(|routing_transit_number| {
                    [
                        "routingTransitNumber".to_string(),
                        routing_transit_number.to_string(),
                    ]
                    .join(",")
                }),
            self.interest_rate.as_ref().map(|interest_rate| {
                ["interestRate".to_string(), interest_rate.to_string()].join(",")
            }),
            self.prior_interest_rate
                .as_ref()
                .map(|prior_interest_rate| {
                    [
                        "priorInterestRate".to_string(),
                        prior_interest_rate.to_string(),
                    ]
                    .join(",")
                }),
            self.interest_rate_index
                .as_ref()
                .map(|interest_rate_index| {
                    [
                        "interestRateIndex".to_string(),
                        interest_rate_index.to_string(),
                    ]
                    .join(",")
                }),
            self.early_penalty_flag.as_ref().map(|early_penalty_flag| {
                [
                    "earlyPenaltyFlag".to_string(),
                    early_penalty_flag.to_string(),
                ]
                .join(",")
            }),
            self.transfer_in
                .as_ref()
                .map(|transfer_in| ["transferIn".to_string(), transfer_in.to_string()].join(",")),
            self.transfer_out.as_ref().map(|transfer_out| {
                ["transferOut".to_string(), transfer_out.to_string()].join(",")
            }),
            self.micr_number
                .as_ref()
                .map(|micr_number| ["micrNumber".to_string(), micr_number.to_string()].join(",")),
            self.reward_program_id.as_ref().map(|reward_program_id| {
                ["rewardProgramId".to_string(), reward_program_id.to_string()].join(",")
            }),
            self.transactions_included
                .as_ref()
                .map(|transactions_included| {
                    [
                        "transactionsIncluded".to_string(),
                        transactions_included.to_string(),
                    ]
                    .join(",")
                }),
            self.bank_institution_id
                .as_ref()
                .map(|bank_institution_id| {
                    [
                        "bankInstitutionId".to_string(),
                        bank_institution_id.to_string(),
                    ]
                    .join(",")
                }),
            self.bank_transit_id.as_ref().map(|bank_transit_id| {
                ["bankTransitId".to_string(), bank_transit_id.to_string()].join(",")
            }),
            self.payout_amount.as_ref().map(|payout_amount| {
                ["payoutAmount".to_string(), payout_amount.to_string()].join(",")
            }),
            self.number_modal_payouts
                .as_ref()
                .map(|number_modal_payouts| {
                    [
                        "numberModalPayouts".to_string(),
                        number_modal_payouts.to_string(),
                    ]
                    .join(",")
                }),
            self.surrender_value.as_ref().map(|surrender_value| {
                ["surrenderValue".to_string(), surrender_value.to_string()].join(",")
            }),
            self.payout_change_percentage
                .as_ref()
                .map(|payout_change_percentage| {
                    [
                        "payoutChangePercentage".to_string(),
                        payout_change_percentage.to_string(),
                    ]
                    .join(",")
                }),
            self.payout_change_amount
                .as_ref()
                .map(|payout_change_amount| {
                    [
                        "payoutChangeAmount".to_string(),
                        payout_change_amount.to_string(),
                    ]
                    .join(",")
                }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a AnnuityAccount value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AnnuityAccount {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_category: Vec<crate::types::Object>,
            pub account_id: Vec<String>,
            pub error: Vec<models::Error>,
            pub account_type: Vec<models::AccountType>,
            pub account_number: Vec<String>,
            pub account_number_display: Vec<String>,
            pub product_id: Vec<String>,
            pub product_name: Vec<String>,
            pub nickname: Vec<String>,
            pub status: Vec<models::AccountStatus>,
            pub description: Vec<String>,
            pub account_open_date: Vec<chrono::naive::NaiveDate>,
            pub account_close_date: Vec<chrono::naive::NaiveDate>,
            pub currency: Vec<models::Currency>,
            pub fi_attributes: Vec<Vec<models::FiAttribute>>,
            pub parent_account_id: Vec<String>,
            pub line_of_business: Vec<String>,
            pub line_of_business_type: Vec<models::LineOfBusinessType>,
            pub routing_transit_number: Vec<String>,
            pub balance_type: Vec<models::BalanceType>,
            pub contact: Vec<models::AccountContact>,
            pub interest_rate: Vec<f64>,
            pub interest_rate_type: Vec<models::InterestRateType>,
            pub interest_rate_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub prior_interest_rate: Vec<f64>,
            pub interest_rate_index: Vec<String>,
            pub early_penalty_flag: Vec<bool>,
            pub transfer_in: Vec<bool>,
            pub transfer_out: Vec<bool>,
            pub bill_pay_status: Vec<models::AccountBillPayStatus>,
            pub micr_number: Vec<String>,
            pub last_activity_date: Vec<chrono::naive::NaiveDate>,
            pub reward_program_id: Vec<String>,
            pub transactions_included: Vec<bool>,
            pub domicile: Vec<models::Domicile>,
            pub bank_institution_id: Vec<String>,
            pub bank_transit_id: Vec<String>,
            pub earned_interest: Vec<models::InterestRate>,
            pub payout_type: Vec<models::PayoutType>,
            pub policy_product_type: Vec<models::PolicyProductType>,
            pub payout_amount: Vec<f64>,
            pub payout_mode: Vec<models::PayoutMode>,
            pub payout_start_date: Vec<chrono::naive::NaiveDate>,
            pub payout_end_date: Vec<chrono::naive::NaiveDate>,
            pub number_modal_payouts: Vec<i32>,
            pub surrender_value: Vec<f64>,
            pub payout_change_percentage: Vec<f64>,
            pub payout_change_amount: Vec<f64>,
            pub period_certain_type: Vec<models::PeriodCertainType>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing AnnuityAccount".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountId" => intermediate_rep.account_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "error" => intermediate_rep.error.push(
                        <models::Error as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountType" => intermediate_rep.account_type.push(
                        <models::AccountType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountNumber" => intermediate_rep.account_number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountNumberDisplay" => intermediate_rep.account_number_display.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "productId" => intermediate_rep.product_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "productName" => intermediate_rep.product_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nickname" => intermediate_rep.nickname.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "status" => intermediate_rep.status.push(
                        <models::AccountStatus as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountOpenDate" => intermediate_rep.account_open_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountCloseDate" => intermediate_rep.account_close_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currency" => intermediate_rep.currency.push(
                        <models::Currency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AnnuityAccount"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "parentAccountId" => intermediate_rep.parent_account_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lineOfBusiness" => intermediate_rep.line_of_business.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lineOfBusinessType" => intermediate_rep.line_of_business_type.push(
                        <models::LineOfBusinessType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "routingTransitNumber" => intermediate_rep.routing_transit_number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceType" => intermediate_rep.balance_type.push(
                        <models::BalanceType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "contact" => intermediate_rep.contact.push(
                        <models::AccountContact as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestRate" => intermediate_rep.interest_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestRateType" => intermediate_rep.interest_rate_type.push(
                        <models::InterestRateType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestRateAsOf" => intermediate_rep.interest_rate_as_of.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "priorInterestRate" => intermediate_rep.prior_interest_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestRateIndex" => intermediate_rep.interest_rate_index.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "earlyPenaltyFlag" => intermediate_rep.early_penalty_flag.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferIn" => intermediate_rep.transfer_in.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferOut" => intermediate_rep.transfer_out.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "billPayStatus" => intermediate_rep.bill_pay_status.push(
                        <models::AccountBillPayStatus as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "micrNumber" => intermediate_rep.micr_number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastActivityDate" => intermediate_rep.last_activity_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "rewardProgramId" => intermediate_rep.reward_program_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionsIncluded" => intermediate_rep.transactions_included.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "domicile" => intermediate_rep.domicile.push(
                        <models::Domicile as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "bankInstitutionId" => intermediate_rep.bank_institution_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "bankTransitId" => intermediate_rep.bank_transit_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "earnedInterest" => intermediate_rep.earned_interest.push(
                        <models::InterestRate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payoutType" => intermediate_rep.payout_type.push(
                        <models::PayoutType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "policyProductType" => intermediate_rep.policy_product_type.push(
                        <models::PolicyProductType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payoutAmount" => intermediate_rep.payout_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payoutMode" => intermediate_rep.payout_mode.push(
                        <models::PayoutMode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payoutStartDate" => intermediate_rep.payout_start_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payoutEndDate" => intermediate_rep.payout_end_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "numberModalPayouts" => intermediate_rep.number_modal_payouts.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "surrenderValue" => intermediate_rep.surrender_value.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payoutChangePercentage" => intermediate_rep.payout_change_percentage.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payoutChangeAmount" => intermediate_rep.payout_change_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "periodCertainType" => intermediate_rep.period_certain_type.push(
                        <models::PeriodCertainType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing AnnuityAccount".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(AnnuityAccount {
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in AnnuityAccount".to_string())?,
            account_id: intermediate_rep.account_id.into_iter().next(),
            error: intermediate_rep.error.into_iter().next(),
            account_type: intermediate_rep.account_type.into_iter().next(),
            account_number: intermediate_rep.account_number.into_iter().next(),
            account_number_display: intermediate_rep.account_number_display.into_iter().next(),
            product_id: intermediate_rep.product_id.into_iter().next(),
            product_name: intermediate_rep.product_name.into_iter().next(),
            nickname: intermediate_rep.nickname.into_iter().next(),
            status: intermediate_rep.status.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            account_open_date: intermediate_rep.account_open_date.into_iter().next(),
            account_close_date: intermediate_rep.account_close_date.into_iter().next(),
            currency: intermediate_rep.currency.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
            parent_account_id: intermediate_rep.parent_account_id.into_iter().next(),
            line_of_business: intermediate_rep.line_of_business.into_iter().next(),
            line_of_business_type: intermediate_rep.line_of_business_type.into_iter().next(),
            routing_transit_number: intermediate_rep.routing_transit_number.into_iter().next(),
            balance_type: intermediate_rep.balance_type.into_iter().next(),
            contact: intermediate_rep.contact.into_iter().next(),
            interest_rate: intermediate_rep.interest_rate.into_iter().next(),
            interest_rate_type: intermediate_rep.interest_rate_type.into_iter().next(),
            interest_rate_as_of: intermediate_rep.interest_rate_as_of.into_iter().next(),
            prior_interest_rate: intermediate_rep.prior_interest_rate.into_iter().next(),
            interest_rate_index: intermediate_rep.interest_rate_index.into_iter().next(),
            early_penalty_flag: intermediate_rep.early_penalty_flag.into_iter().next(),
            transfer_in: intermediate_rep.transfer_in.into_iter().next(),
            transfer_out: intermediate_rep.transfer_out.into_iter().next(),
            bill_pay_status: intermediate_rep.bill_pay_status.into_iter().next(),
            micr_number: intermediate_rep.micr_number.into_iter().next(),
            last_activity_date: intermediate_rep.last_activity_date.into_iter().next(),
            reward_program_id: intermediate_rep.reward_program_id.into_iter().next(),
            transactions_included: intermediate_rep.transactions_included.into_iter().next(),
            domicile: intermediate_rep.domicile.into_iter().next(),
            bank_institution_id: intermediate_rep.bank_institution_id.into_iter().next(),
            bank_transit_id: intermediate_rep.bank_transit_id.into_iter().next(),
            earned_interest: intermediate_rep.earned_interest.into_iter().next(),
            payout_type: intermediate_rep.payout_type.into_iter().next(),
            policy_product_type: intermediate_rep.policy_product_type.into_iter().next(),
            payout_amount: intermediate_rep.payout_amount.into_iter().next(),
            payout_mode: intermediate_rep.payout_mode.into_iter().next(),
            payout_start_date: intermediate_rep.payout_start_date.into_iter().next(),
            payout_end_date: intermediate_rep.payout_end_date.into_iter().next(),
            number_modal_payouts: intermediate_rep.number_modal_payouts.into_iter().next(),
            surrender_value: intermediate_rep.surrender_value.into_iter().next(),
            payout_change_percentage: intermediate_rep.payout_change_percentage.into_iter().next(),
            payout_change_amount: intermediate_rep.payout_change_amount.into_iter().next(),
            period_certain_type: intermediate_rep.period_certain_type.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<AnnuityAccount>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<AnnuityAccount>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for AnnuityAccount - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<AnnuityAccount> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <AnnuityAccount as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into AnnuityAccount - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The class of an investment asset
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AssetClass {
    #[serde(rename = "DOMESTICBOND")]
    Domesticbond,
    #[serde(rename = "INTLBOND")]
    Intlbond,
    #[serde(rename = "INTLSTOCK")]
    Intlstock,
    #[serde(rename = "LARGESTOCK")]
    Largestock,
    #[serde(rename = "MONEYMARKET")]
    Moneymarket,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "SMALLSTOCK")]
    Smallstock,
}
impl validator::Validate for AssetClass {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for AssetClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AssetClass::Domesticbond => write!(f, "DOMESTICBOND"),
            AssetClass::Intlbond => write!(f, "INTLBOND"),
            AssetClass::Intlstock => write!(f, "INTLSTOCK"),
            AssetClass::Largestock => write!(f, "LARGESTOCK"),
            AssetClass::Moneymarket => write!(f, "MONEYMARKET"),
            AssetClass::Other => write!(f, "OTHER"),
            AssetClass::Smallstock => write!(f, "SMALLSTOCK"),
        }
    }
}
impl std::str::FromStr for AssetClass {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "DOMESTICBOND" => std::result::Result::Ok(AssetClass::Domesticbond),
            "INTLBOND" => std::result::Result::Ok(AssetClass::Intlbond),
            "INTLSTOCK" => std::result::Result::Ok(AssetClass::Intlstock),
            "LARGESTOCK" => std::result::Result::Ok(AssetClass::Largestock),
            "MONEYMARKET" => std::result::Result::Ok(AssetClass::Moneymarket),
            "OTHER" => std::result::Result::Ok(AssetClass::Other),
            "SMALLSTOCK" => std::result::Result::Ok(AssetClass::Smallstock),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// A single balance transfer or cash advance category on the account and its associated annual percentage rate (APR) and fee
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct BalanceTransferOrCashAdvance {
    /// The type of transfer or advance, `BALANCE_TRANSFER`, `CASH_ADVANCE`, `DIRECT_DEPOSIT_CASH_ADVANCE`, `CHECK_CASH_ADVANCE`, `OTC_CASH_ADVANCE`
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::AdvanceType>,
    /// The annual percentage rate (APR) charged for this type of transfer or advance
    #[serde(rename = "apr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apr: Option<f64>,
    /// The minimum fee charged for this type of transfer or advance. The value is zero if not charged on this type
    #[serde(rename = "fee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee: Option<f64>,
    /// The fee charged as a percentage of the transfer or advance. If percentage result is smaller than `fee`, the `fee` amount is charged
    #[serde(rename = "feePercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_percentage: Option<f64>,
}
impl BalanceTransferOrCashAdvance {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> BalanceTransferOrCashAdvance {
        BalanceTransferOrCashAdvance {
            r_type: None,
            apr: None,
            fee: Some(0.0),
            fee_percentage: None,
        }
    }
}
/// Converts the BalanceTransferOrCashAdvance value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for BalanceTransferOrCashAdvance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.apr
                .as_ref()
                .map(|apr| ["apr".to_string(), apr.to_string()].join(",")),
            self.fee
                .as_ref()
                .map(|fee| ["fee".to_string(), fee.to_string()].join(",")),
            self.fee_percentage.as_ref().map(|fee_percentage| {
                ["feePercentage".to_string(), fee_percentage.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a BalanceTransferOrCashAdvance value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for BalanceTransferOrCashAdvance {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub r_type: Vec<models::AdvanceType>,
            pub apr: Vec<f64>,
            pub fee: Vec<f64>,
            pub fee_percentage: Vec<f64>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing BalanceTransferOrCashAdvance".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::AdvanceType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "apr" => intermediate_rep.apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "fee" => intermediate_rep.fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "feePercentage" => intermediate_rep.fee_percentage.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing BalanceTransferOrCashAdvance".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(BalanceTransferOrCashAdvance {
            r_type: intermediate_rep.r_type.into_iter().next(),
            apr: intermediate_rep.apr.into_iter().next(),
            fee: intermediate_rep.fee.into_iter().next(),
            fee_percentage: intermediate_rep.fee_percentage.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<BalanceTransferOrCashAdvance>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<BalanceTransferOrCashAdvance>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for BalanceTransferOrCashAdvance - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<BalanceTransferOrCashAdvance> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <BalanceTransferOrCashAdvance as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into BalanceTransferOrCashAdvance - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Type of balance for the account.   * `ASSET`: Positive transaction amount increases balance   * `LIABILITY`: Positive transaction amount decreases balance
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum BalanceType {
    #[serde(rename = "ASSET")]
    Asset,
    #[serde(rename = "LIABILITY")]
    Liability,
}
impl validator::Validate for BalanceType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for BalanceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            BalanceType::Asset => write!(f, "ASSET"),
            BalanceType::Liability => write!(f, "LIABILITY"),
        }
    }
}
