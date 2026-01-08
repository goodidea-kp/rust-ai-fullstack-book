use super::*;
impl validator::Validate for BuyNowPayLaterTransactionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for BuyNowPayLaterTransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            BuyNowPayLaterTransactionType::Adjustment => write!(f, "ADJUSTMENT"),
            BuyNowPayLaterTransactionType::Fee => write!(f, "FEE"),
            BuyNowPayLaterTransactionType::Interest => write!(f, "INTEREST"),
            BuyNowPayLaterTransactionType::Payment => write!(f, "PAYMENT"),
            BuyNowPayLaterTransactionType::Purchase => write!(f, "PURCHASE"),
        }
    }
}
impl std::str::FromStr for BuyNowPayLaterTransactionType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ADJUSTMENT" => std::result::Result::Ok(BuyNowPayLaterTransactionType::Adjustment),
            "FEE" => std::result::Result::Ok(BuyNowPayLaterTransactionType::Fee),
            "INTEREST" => std::result::Result::Ok(BuyNowPayLaterTransactionType::Interest),
            "PAYMENT" => std::result::Result::Ok(BuyNowPayLaterTransactionType::Payment),
            "PURCHASE" => std::result::Result::Ok(BuyNowPayLaterTransactionType::Purchase),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// The call type for a stock option
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum CallType {
    #[serde(rename = "CALL")]
    Call,
    #[serde(rename = "MATURITY")]
    Maturity,
    #[serde(rename = "PREFUND")]
    Prefund,
    #[serde(rename = "PUT")]
    Put,
}
impl validator::Validate for CallType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for CallType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            CallType::Call => write!(f, "CALL"),
            CallType::Maturity => write!(f, "MATURITY"),
            CallType::Prefund => write!(f, "PREFUND"),
            CallType::Put => write!(f, "PUT"),
        }
    }
}
impl std::str::FromStr for CallType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CALL" => std::result::Result::Ok(CallType::Call),
            "MATURITY" => std::result::Result::Ok(CallType::Maturity),
            "PREFUND" => std::result::Result::Ok(CallType::Prefund),
            "PUT" => std::result::Result::Ok(CallType::Put),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Art associated with the card
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct CardArt {
    /// Display label for the specific image
    #[serde(rename = "label")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The [URI](https://datatracker.ietf.org/doc/html/rfc2397) link of a PNG, JPG or GIF image with proportions defined by [ISO 8710 ID-1](https://en.wikipedia.org/wiki/ISO/IEC_7810) with 340x210 ratio and width no greater than 512 pixels. The image at this URI must be accessible at all times, with no additional authentication headers. Typically this is an image resource located in the data provider's public web site or Content Delivery Network
    #[serde(rename = "imageUri")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_uri: Option<String>,
}
impl CardArt {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> CardArt {
        CardArt {
            label: None,
            image_uri: None,
        }
    }
}
/// Converts the CardArt value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for CardArt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.label
                .as_ref()
                .map(|label| ["label".to_string(), label.to_string()].join(",")),
            self.image_uri
                .as_ref()
                .map(|image_uri| ["imageUri".to_string(), image_uri.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a CardArt value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for CardArt {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub label: Vec<String>,
            pub image_uri: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing CardArt".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "label" => intermediate_rep.label.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "imageUri" => intermediate_rep.image_uri.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing CardArt".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(CardArt {
            label: intermediate_rep.label.into_iter().next(),
            image_uri: intermediate_rep.image_uri.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<CardArt>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<CardArt>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for CardArt - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<CardArt> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <CardArt as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into CardArt - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Information for a commercial account type
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct CommercialAccount {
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
        regex(path = *RE_COMMERCIALACCOUNT_BANK_INSTITUTION_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_institution_id: Option<String>,
    /// The Canadian 5-digit Transit number associated with the account number, including leading zeros
    #[serde(rename = "bankTransitId")]
    #[validate(
        regex(path = *RE_COMMERCIALACCOUNT_BANK_TRANSIT_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_transit_id: Option<String>,
    /// The periodic (usually monthly) interest rate earned on account balances
    #[serde(rename = "earnedInterest")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earned_interest: Option<models::InterestRate>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "balanceAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_as_of: Option<chrono::DateTime<chrono::Utc>>,
    /// Opening ledger balance
    #[serde(rename = "openingLedgerBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_ledger_balance: Option<f64>,
    /// Closing ledger balance
    #[serde(rename = "closingLedgerBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing_ledger_balance: Option<f64>,
    /// Current ledger balance
    #[serde(rename = "currentLedgerBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_ledger_balance: Option<f64>,
    /// Opening available balance
    #[serde(rename = "openingAvailableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_available_balance: Option<f64>,
    /// Current available balance
    #[serde(rename = "currentAvailableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_available_balance: Option<f64>,
    /// Closing available balance
    #[serde(rename = "closingAvailableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing_available_balance: Option<f64>,
    /// Next day's available balance
    #[serde(rename = "nextDayAvailableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_day_available_balance: Option<f64>,
    /// Two days out's available balance
    #[serde(rename = "twoDaysPlusAvailableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_days_plus_available_balance: Option<f64>,
    /// Number of outstanding credit transactions
    #[serde(rename = "numberOfOutstandingCredits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_outstanding_credits: Option<i32>,
    /// Total amount of outstanding credits
    #[serde(rename = "outstandingCreditsAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outstanding_credits_amount: Option<f64>,
    /// Number of outstanding debit transactions
    #[serde(rename = "numberOfOutstandingDebits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_outstanding_debits: Option<i32>,
    /// Total amount of outstanding debits
    #[serde(rename = "outstandingDebitsAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outstanding_debits_amount: Option<f64>,
    /// Transactions on the commercial account. Deprecated in release V6.3.1 and will be removed in next major release. Transactions are returned in the `searchForAccountTransactions` operation response
    #[serde(rename = "transactions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<Vec<models::CommercialTransaction>>,
    /// A list of specific treasury management defined balances
    #[serde(rename = "commercialBalances")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commercial_balances: Option<Vec<models::CommercialBalance>>,
}
impl CommercialAccount {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> CommercialAccount {
        CommercialAccount {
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
            balance_as_of: None,
            opening_ledger_balance: None,
            closing_ledger_balance: None,
            current_ledger_balance: None,
            opening_available_balance: None,
            current_available_balance: None,
            closing_available_balance: None,
            next_day_available_balance: None,
            two_days_plus_available_balance: None,
            number_of_outstanding_credits: None,
            outstanding_credits_amount: None,
            number_of_outstanding_debits: None,
            outstanding_debits_amount: None,
            transactions: None,
            commercial_balances: None,
        }
    }
}
/// Converts the CommercialAccount value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for CommercialAccount {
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
            self.opening_ledger_balance
                .as_ref()
                .map(|opening_ledger_balance| {
                    [
                        "openingLedgerBalance".to_string(),
                        opening_ledger_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.closing_ledger_balance
                .as_ref()
                .map(|closing_ledger_balance| {
                    [
                        "closingLedgerBalance".to_string(),
                        closing_ledger_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.current_ledger_balance
                .as_ref()
                .map(|current_ledger_balance| {
                    [
                        "currentLedgerBalance".to_string(),
                        current_ledger_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.opening_available_balance
                .as_ref()
                .map(|opening_available_balance| {
                    [
                        "openingAvailableBalance".to_string(),
                        opening_available_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.current_available_balance
                .as_ref()
                .map(|current_available_balance| {
                    [
                        "currentAvailableBalance".to_string(),
                        current_available_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.closing_available_balance
                .as_ref()
                .map(|closing_available_balance| {
                    [
                        "closingAvailableBalance".to_string(),
                        closing_available_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.next_day_available_balance
                .as_ref()
                .map(|next_day_available_balance| {
                    [
                        "nextDayAvailableBalance".to_string(),
                        next_day_available_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.two_days_plus_available_balance
                .as_ref()
                .map(|two_days_plus_available_balance| {
                    [
                        "twoDaysPlusAvailableBalance".to_string(),
                        two_days_plus_available_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.number_of_outstanding_credits
                .as_ref()
                .map(|number_of_outstanding_credits| {
                    [
                        "numberOfOutstandingCredits".to_string(),
                        number_of_outstanding_credits.to_string(),
                    ]
                    .join(",")
                }),
            self.outstanding_credits_amount
                .as_ref()
                .map(|outstanding_credits_amount| {
                    [
                        "outstandingCreditsAmount".to_string(),
                        outstanding_credits_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.number_of_outstanding_debits
                .as_ref()
                .map(|number_of_outstanding_debits| {
                    [
                        "numberOfOutstandingDebits".to_string(),
                        number_of_outstanding_debits.to_string(),
                    ]
                    .join(",")
                }),
            self.outstanding_debits_amount
                .as_ref()
                .map(|outstanding_debits_amount| {
                    [
                        "outstandingDebitsAmount".to_string(),
                        outstanding_debits_amount.to_string(),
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
/// Converts Query Parameters representation (style=form, explode=false) to a CommercialAccount value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for CommercialAccount {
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
            pub balance_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub opening_ledger_balance: Vec<f64>,
            pub closing_ledger_balance: Vec<f64>,
            pub current_ledger_balance: Vec<f64>,
            pub opening_available_balance: Vec<f64>,
            pub current_available_balance: Vec<f64>,
            pub closing_available_balance: Vec<f64>,
            pub next_day_available_balance: Vec<f64>,
            pub two_days_plus_available_balance: Vec<f64>,
            pub number_of_outstanding_credits: Vec<i32>,
            pub outstanding_credits_amount: Vec<f64>,
            pub number_of_outstanding_debits: Vec<i32>,
            pub outstanding_debits_amount: Vec<f64>,
            pub transactions: Vec<Vec<models::CommercialTransaction>>,
            pub commercial_balances: Vec<Vec<models::CommercialBalance>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing CommercialAccount".to_string(),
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
                            "Parsing a container in this style is not supported in CommercialAccount"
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
                    "balanceAsOf" => intermediate_rep.balance_as_of.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "openingLedgerBalance" => intermediate_rep.opening_ledger_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "closingLedgerBalance" => intermediate_rep.closing_ledger_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentLedgerBalance" => intermediate_rep.current_ledger_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "openingAvailableBalance" => intermediate_rep.opening_available_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentAvailableBalance" => intermediate_rep.current_available_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "closingAvailableBalance" => intermediate_rep.closing_available_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nextDayAvailableBalance" => intermediate_rep.next_day_available_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "twoDaysPlusAvailableBalance" => {
                        intermediate_rep.two_days_plus_available_balance.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "numberOfOutstandingCredits" => {
                        intermediate_rep.number_of_outstanding_credits.push(
                            <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "outstandingCreditsAmount" => intermediate_rep.outstanding_credits_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "numberOfOutstandingDebits" => {
                        intermediate_rep.number_of_outstanding_debits.push(
                            <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "outstandingDebitsAmount" => intermediate_rep.outstanding_debits_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "transactions" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in CommercialAccount"
                                .to_string(),
                        );
                    }
                    "commercialBalances" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in CommercialAccount"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing CommercialAccount".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(CommercialAccount {
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in CommercialAccount".to_string())?,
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
            balance_as_of: intermediate_rep.balance_as_of.into_iter().next(),
            opening_ledger_balance: intermediate_rep.opening_ledger_balance.into_iter().next(),
            closing_ledger_balance: intermediate_rep.closing_ledger_balance.into_iter().next(),
            current_ledger_balance: intermediate_rep.current_ledger_balance.into_iter().next(),
            opening_available_balance: intermediate_rep
                .opening_available_balance
                .into_iter()
                .next(),
            current_available_balance: intermediate_rep
                .current_available_balance
                .into_iter()
                .next(),
            closing_available_balance: intermediate_rep
                .closing_available_balance
                .into_iter()
                .next(),
            next_day_available_balance: intermediate_rep
                .next_day_available_balance
                .into_iter()
                .next(),
            two_days_plus_available_balance: intermediate_rep
                .two_days_plus_available_balance
                .into_iter()
                .next(),
            number_of_outstanding_credits: intermediate_rep
                .number_of_outstanding_credits
                .into_iter()
                .next(),
            outstanding_credits_amount: intermediate_rep
                .outstanding_credits_amount
                .into_iter()
                .next(),
            number_of_outstanding_debits: intermediate_rep
                .number_of_outstanding_debits
                .into_iter()
                .next(),
            outstanding_debits_amount: intermediate_rep
                .outstanding_debits_amount
                .into_iter()
                .next(),
            transactions: intermediate_rep.transactions.into_iter().next(),
            commercial_balances: intermediate_rep.commercial_balances.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<CommercialAccount>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<CommercialAccount>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for CommercialAccount - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<CommercialAccount> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <CommercialAccount as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into CommercialAccount - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// A specific treasury management defined balance
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct CommercialBalance {
    /// The code for a specific treasury management defined field
    #[serde(rename = "commercialCode")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commercial_code: Option<models::CommercialCode>,
    /// The treasury management balance amount
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Memo field for the treasury management balance amount
    #[serde(rename = "memo")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
}
impl CommercialBalance {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> CommercialBalance {
        CommercialBalance {
            commercial_code: None,
            amount: None,
            memo: None,
        }
    }
}
/// Converts the CommercialBalance value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for CommercialBalance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            self.memo
                .as_ref()
                .map(|memo| ["memo".to_string(), memo.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a CommercialBalance value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for CommercialBalance {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub commercial_code: Vec<models::CommercialCode>,
            pub amount: Vec<f64>,
            pub memo: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing CommercialBalance".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "commercialCode" => intermediate_rep.commercial_code.push(
                        <models::CommercialCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "memo" => intermediate_rep.memo.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing CommercialBalance".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(CommercialBalance {
            commercial_code: intermediate_rep.commercial_code.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            memo: intermediate_rep.memo.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<CommercialBalance>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<CommercialBalance>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for CommercialBalance - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<CommercialBalance> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <CommercialBalance as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into CommercialBalance - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The code for a specific treasury management defined field. The [X9 BTRS/BTR3 standard](https://x9.org/standards/btrs/) (formerly named BAI2) for corporate and treasury data elements is proposed to provide the basis of (or starting point for) representing summary, account, and transaction codes for the Corp/Treasury Entity, subject to any necessary modifications useful to the members of the FDX consortium and users of the API specification
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct CommercialCode {
    /// The source of Treasury Management account definition; one of BAI, BTRS, ISO, SWIFT
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::TreasuryManagementType>,
    /// The code of the Treasury Management defined field
    #[serde(rename = "code")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}
impl CommercialCode {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> CommercialCode {
        CommercialCode {
            r_type: None,
            code: None,
        }
    }
}
/// Converts the CommercialCode value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for CommercialCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.code
                .as_ref()
                .map(|code| ["code".to_string(), code.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a CommercialCode value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for CommercialCode {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub r_type: Vec<models::TreasuryManagementType>,
            pub code: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing CommercialCode".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::TreasuryManagementType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "code" => intermediate_rep.code.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing CommercialCode".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(CommercialCode {
            r_type: intermediate_rep.r_type.into_iter().next(),
            code: intermediate_rep.code.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<CommercialCode>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<CommercialCode>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for CommercialCode - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
