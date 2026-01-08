use super::*;
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<BusinessCustomer> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <BusinessCustomer as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into BusinessCustomer - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Name 1, Name 2
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct BusinessName {
    /// Name line 1
    #[serde(rename = "name1")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name1: Option<String>,
    /// Name line 2
    #[serde(rename = "name2")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name2: Option<String>,
}
impl BusinessName {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> BusinessName {
        BusinessName {
            name1: None,
            name2: None,
        }
    }
}
/// Converts the BusinessName value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for BusinessName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.name1
                .as_ref()
                .map(|name1| ["name1".to_string(), name1.to_string()].join(",")),
            self.name2
                .as_ref()
                .map(|name2| ["name2".to_string(), name2.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a BusinessName value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for BusinessName {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub name1: Vec<String>,
            pub name2: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing BusinessName".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "name1" => intermediate_rep.name1.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "name2" => intermediate_rep.name2.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing BusinessName".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(BusinessName {
            name1: intermediate_rep.name1.into_iter().next(),
            name2: intermediate_rep.name2.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<BusinessName>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<BusinessName>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for BusinessName - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<BusinessName> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <BusinessName as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into BusinessName - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Indicator if parent entity is a consumer or business
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum BusinessOrConsumer {
    #[serde(rename = "BUSINESS")]
    Business,
    #[serde(rename = "CONSUMER")]
    Consumer,
}
impl validator::Validate for BusinessOrConsumer {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for BusinessOrConsumer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            BusinessOrConsumer::Business => write!(f, "BUSINESS"),
            BusinessOrConsumer::Consumer => write!(f, "CONSUMER"),
        }
    }
}
impl std::str::FromStr for BusinessOrConsumer {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BUSINESS" => std::result::Result::Ok(BusinessOrConsumer::Business),
            "CONSUMER" => std::result::Result::Ok(BusinessOrConsumer::Consumer),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// A Buy Now, Pay Later account. Represents a type of credit account where purchases are paid back on independent schedules instead of a standard recurring interval or date, which are commonly used by loan or line of credit accounts.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct BuyNowPayLaterAccount {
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
        regex(path = *RE_BUYNOWPAYLATERACCOUNT_BANK_INSTITUTION_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_institution_id: Option<String>,
    /// The Canadian 5-digit Transit number associated with the account number, including leading zeros
    #[serde(rename = "bankTransitId")]
    #[validate(
        regex(path = *RE_BUYNOWPAYLATERACCOUNT_BANK_TRANSIT_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_transit_id: Option<String>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "balanceAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_as_of: Option<chrono::DateTime<chrono::Utc>>,
    /// Maximum amount the customer can spend using buy now pay later. This is the same as a \"credit limit\" on a Line of Credit account
    #[serde(rename = "creditLine")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_line: Option<f64>,
    /// How much the customer can currently spend on _new_ buy now pay later purchases
    #[serde(rename = "availableCredit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_credit: Option<f64>,
    /// Amount of next payment. If there are multiple buy now pay later purchases, contains the amount of the payment with the soonest due date
    #[serde(rename = "nextPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_amount: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "nextPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_date: Option<chrono::naive::NaiveDate>,
    /// Amount the customer owes excluding fees and interest
    #[serde(rename = "principalBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_balance: Option<f64>,
    /// Current balance of the buy now pay later account
    #[serde(rename = "currentBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<f64>,
    /// Last payment amount
    #[serde(rename = "lastPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_amount: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "lastPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::naive::NaiveDate>,
    /// Past Due Amount
    #[serde(rename = "pastDueAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub past_due_amount: Option<f64>,
    /// Final balance amount at end of last statement
    #[serde(rename = "lastStmtBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_stmt_balance: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "lastStmtDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_stmt_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "statementAmountDueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_amount_due_date: Option<chrono::naive::NaiveDate>,
    /// Finance charges
    #[serde(rename = "financeCharges")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finance_charges: Option<f64>,
    /// Transactions on the buy now pay later account. Deprecated in release V6.3.1 and will be removed in next major release. Provider should return transactions in the Transactions endpoint
    #[serde(rename = "transactions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<Vec<models::BuyNowPayLaterTransaction>>,
}
impl BuyNowPayLaterAccount {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> BuyNowPayLaterAccount {
        BuyNowPayLaterAccount {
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
            balance_as_of: None,
            credit_line: None,
            available_credit: None,
            next_payment_amount: None,
            next_payment_date: None,
            principal_balance: None,
            current_balance: None,
            last_payment_amount: None,
            last_payment_date: None,
            past_due_amount: None,
            last_stmt_balance: None,
            last_stmt_date: None,
            statement_amount_due_date: None,
            finance_charges: None,
            transactions: None,
        }
    }
}
/// Converts the BuyNowPayLaterAccount value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for BuyNowPayLaterAccount {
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
            self.credit_line
                .as_ref()
                .map(|credit_line| ["creditLine".to_string(), credit_line.to_string()].join(",")),
            self.available_credit.as_ref().map(|available_credit| {
                ["availableCredit".to_string(), available_credit.to_string()].join(",")
            }),
            self.next_payment_amount
                .as_ref()
                .map(|next_payment_amount| {
                    [
                        "nextPaymentAmount".to_string(),
                        next_payment_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.principal_balance.as_ref().map(|principal_balance| {
                [
                    "principalBalance".to_string(),
                    principal_balance.to_string(),
                ]
                .join(",")
            }),
            self.current_balance.as_ref().map(|current_balance| {
                ["currentBalance".to_string(), current_balance.to_string()].join(",")
            }),
            self.last_payment_amount
                .as_ref()
                .map(|last_payment_amount| {
                    [
                        "lastPaymentAmount".to_string(),
                        last_payment_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.past_due_amount.as_ref().map(|past_due_amount| {
                ["pastDueAmount".to_string(), past_due_amount.to_string()].join(",")
            }),
            self.last_stmt_balance.as_ref().map(|last_stmt_balance| {
                ["lastStmtBalance".to_string(), last_stmt_balance.to_string()].join(",")
            }),
            self.finance_charges.as_ref().map(|finance_charges| {
                ["financeCharges".to_string(), finance_charges.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a BuyNowPayLaterAccount value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for BuyNowPayLaterAccount {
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
            pub balance_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub credit_line: Vec<f64>,
            pub available_credit: Vec<f64>,
            pub next_payment_amount: Vec<f64>,
            pub next_payment_date: Vec<chrono::naive::NaiveDate>,
            pub principal_balance: Vec<f64>,
            pub current_balance: Vec<f64>,
            pub last_payment_amount: Vec<f64>,
            pub last_payment_date: Vec<chrono::naive::NaiveDate>,
            pub past_due_amount: Vec<f64>,
            pub last_stmt_balance: Vec<f64>,
            pub last_stmt_date: Vec<chrono::naive::NaiveDate>,
            pub statement_amount_due_date: Vec<chrono::naive::NaiveDate>,
            pub finance_charges: Vec<f64>,
            pub transactions: Vec<Vec<models::BuyNowPayLaterTransaction>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing BuyNowPayLaterAccount".to_string(),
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
                            "Parsing a container in this style is not supported in BuyNowPayLaterAccount"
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
                    "balanceAsOf" => intermediate_rep.balance_as_of.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "creditLine" => intermediate_rep.credit_line.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "availableCredit" => intermediate_rep.available_credit.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nextPaymentAmount" => intermediate_rep.next_payment_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nextPaymentDate" => intermediate_rep.next_payment_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "principalBalance" => intermediate_rep.principal_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentBalance" => intermediate_rep.current_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastPaymentAmount" => intermediate_rep.last_payment_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastPaymentDate" => intermediate_rep.last_payment_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "pastDueAmount" => intermediate_rep.past_due_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastStmtBalance" => intermediate_rep.last_stmt_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastStmtDate" => intermediate_rep.last_stmt_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "statementAmountDueDate" => intermediate_rep.statement_amount_due_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "financeCharges" => intermediate_rep.finance_charges.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "transactions" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in BuyNowPayLaterAccount"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing BuyNowPayLaterAccount".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(BuyNowPayLaterAccount {
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in BuyNowPayLaterAccount".to_string())?,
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
            balance_as_of: intermediate_rep.balance_as_of.into_iter().next(),
            credit_line: intermediate_rep.credit_line.into_iter().next(),
            available_credit: intermediate_rep.available_credit.into_iter().next(),
            next_payment_amount: intermediate_rep.next_payment_amount.into_iter().next(),
            next_payment_date: intermediate_rep.next_payment_date.into_iter().next(),
            principal_balance: intermediate_rep.principal_balance.into_iter().next(),
            current_balance: intermediate_rep.current_balance.into_iter().next(),
            last_payment_amount: intermediate_rep.last_payment_amount.into_iter().next(),
            last_payment_date: intermediate_rep.last_payment_date.into_iter().next(),
            past_due_amount: intermediate_rep.past_due_amount.into_iter().next(),
            last_stmt_balance: intermediate_rep.last_stmt_balance.into_iter().next(),
            last_stmt_date: intermediate_rep.last_stmt_date.into_iter().next(),
            statement_amount_due_date: intermediate_rep
                .statement_amount_due_date
                .into_iter()
                .next(),
            finance_charges: intermediate_rep.finance_charges.into_iter().next(),
            transactions: intermediate_rep.transactions.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<BuyNowPayLaterAccount>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<BuyNowPayLaterAccount>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for BuyNowPayLaterAccount - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<BuyNowPayLaterAccount> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <BuyNowPayLaterAccount as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into BuyNowPayLaterAccount - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// A Buy Now Pay Later purchase details
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct BuyNowPayLaterPurchaseDetails {
    /// DAILY, WEEKLY, BIWEEKLY, SEMIMONTHLY, MONTHLY, SEMIANNUALLY, ANNUALLY
    #[serde(rename = "paymentFrequency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_frequency: Option<models::PaymentFrequency>,
    /// If present multiplies the paymentFrequency eg. every 3 weeks, otherwise defaults to 1
    #[serde(rename = "paymentFrequencyMultiplier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_frequency_multiplier: Option<f64>,
    /// The number of payments expected
    #[serde(rename = "numberOfPayments")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_payments: Option<f64>,
    /// The buy now pay later purchase price
    #[serde(rename = "originalPrincipal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_principal: Option<f64>,
    /// The payee for the buy now pay later item
    #[serde(rename = "transactionPayee")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_payee: Option<models::TransactionPayee>,
    /// The APR on the buy now pay later purchase, if the purchase is interest-bearing
    #[serde(rename = "purchaseApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_apr: Option<f64>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "purchaseTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_timestamp: Option<chrono::DateTime<chrono::Utc>>,
}
impl BuyNowPayLaterPurchaseDetails {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> BuyNowPayLaterPurchaseDetails {
        BuyNowPayLaterPurchaseDetails {
            payment_frequency: None,
            payment_frequency_multiplier: None,
            number_of_payments: None,
            original_principal: None,
            transaction_payee: None,
            purchase_apr: None,
            purchase_timestamp: None,
        }
    }
}
/// Converts the BuyNowPayLaterPurchaseDetails value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for BuyNowPayLaterPurchaseDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.payment_frequency_multiplier
                .as_ref()
                .map(|payment_frequency_multiplier| {
                    [
                        "paymentFrequencyMultiplier".to_string(),
                        payment_frequency_multiplier.to_string(),
                    ]
                    .join(",")
                }),
            self.number_of_payments.as_ref().map(|number_of_payments| {
                [
                    "numberOfPayments".to_string(),
                    number_of_payments.to_string(),
                ]
                .join(",")
            }),
            self.original_principal.as_ref().map(|original_principal| {
                [
                    "originalPrincipal".to_string(),
                    original_principal.to_string(),
                ]
                .join(",")
            }),
            self.purchase_apr.as_ref().map(|purchase_apr| {
                ["purchaseApr".to_string(), purchase_apr.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a BuyNowPayLaterPurchaseDetails value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for BuyNowPayLaterPurchaseDetails {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub payment_frequency: Vec<models::PaymentFrequency>,
            pub payment_frequency_multiplier: Vec<f64>,
            pub number_of_payments: Vec<f64>,
            pub original_principal: Vec<f64>,
            pub transaction_payee: Vec<models::TransactionPayee>,
            pub purchase_apr: Vec<f64>,
            pub purchase_timestamp: Vec<chrono::DateTime<chrono::Utc>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing BuyNowPayLaterPurchaseDetails".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "paymentFrequency" => intermediate_rep.payment_frequency.push(
                        <models::PaymentFrequency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "paymentFrequencyMultiplier" => {
                        intermediate_rep.payment_frequency_multiplier.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "numberOfPayments" => intermediate_rep.number_of_payments.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "originalPrincipal" => intermediate_rep.original_principal.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionPayee" => intermediate_rep.transaction_payee.push(
                        <models::TransactionPayee as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "purchaseApr" => intermediate_rep.purchase_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "purchaseTimestamp" => intermediate_rep.purchase_timestamp.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing BuyNowPayLaterPurchaseDetails"
                                .to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(BuyNowPayLaterPurchaseDetails {
            payment_frequency: intermediate_rep.payment_frequency.into_iter().next(),
            payment_frequency_multiplier: intermediate_rep
                .payment_frequency_multiplier
                .into_iter()
                .next(),
            number_of_payments: intermediate_rep.number_of_payments.into_iter().next(),
            original_principal: intermediate_rep.original_principal.into_iter().next(),
            transaction_payee: intermediate_rep.transaction_payee.into_iter().next(),
            purchase_apr: intermediate_rep.purchase_apr.into_iter().next(),
            purchase_timestamp: intermediate_rep.purchase_timestamp.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<BuyNowPayLaterPurchaseDetails>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<BuyNowPayLaterPurchaseDetails>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for BuyNowPayLaterPurchaseDetails - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<BuyNowPayLaterPurchaseDetails> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <BuyNowPayLaterPurchaseDetails as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into BuyNowPayLaterPurchaseDetails - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// A buy now pay later transaction
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct BuyNowPayLaterTransaction {
    /// Value for a unique identifier
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Value for a unique identifier
    #[serde(rename = "transactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "postedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "transactionTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    /// The description of the transaction, such as information about a merchant's name or place of business in a manner that is user friendly and accessible to the customer. Detailed information on a payee, such as address, can be sent in `transactionPayee`
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The merchant or individual payee who was involved in the transaction
    #[serde(rename = "transactionPayee")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_payee: Option<models::TransactionPayee>,
    /// DEBIT, CREDIT, MEMO
    #[serde(rename = "debitCreditMemo")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debit_credit_memo: Option<models::DebitCreditMemo>,
    /// PENDING, MEMO, POSTED, AUTHORIZATION
    #[serde(rename = "status")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<models::TransactionStatus>,
    /// The amount of money in the account currency
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Rewards earned with this transaction. If data provider does not have rewards data available alongside full Transaction details, instead of including in full `/transactions` response this can be returned as part of `/reward-transactions` endpoint
    #[serde(rename = "reward")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward: Option<models::TransactionReward>,
    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
    /// Links relative to this containing entity
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink>>,
    #[serde(rename = "accountCategory")]
    pub account_category: crate::types::Object,
    /// Value for a unique identifier
    #[serde(rename = "referenceTransactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_transaction_id: Option<String>,
    /// The payment card number (e.g. debit, credit or digital), suitably masked, used to originate the transaction. May differ from primary account number as a secondary or employee card or a one-time use number. This is an optional field and won't be returned for certain types of transactions such as cash or check deposits
    #[serde(rename = "cardNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_number_display: Option<String>,
    /// String of maximum length 255
    #[serde(rename = "memo")]
    #[validate(length(max = 255), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    /// Transaction category, preferably MCC or SIC.
    #[serde(rename = "category")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Transaction category detail specifying the standard of the transaction category. For example, \"MCC\"
    #[serde(rename = "subCategory")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_category: Option<String>,
    /// A tracking reference identifier
    #[serde(rename = "reference")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// The amount of money in the foreign currency
    #[serde(rename = "foreignAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_amount: Option<f64>,
    /// The ISO 4217 code of the foreign currency
    #[serde(rename = "foreignCurrency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_currency: Option<models::Iso4217CurrencyCode>,
    /// Array of Image Identifiers (unique to this transaction) used to retrieve Images of check or transaction receipt
    #[serde(rename = "imageIds")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_ids: Option<Vec<String>>,
    /// Breakdown of the transaction details
    #[serde(rename = "lineItem")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_item: Option<Vec<models::LineItem>>,
    /// Buy Now, Pay Later item status. One of: `OPEN`, `CLOSED`, `PENDINGOPEN`, `PENDINGCLOSE`, `PAID`, `DELINQUENT`, `NEGATIVECURRENTBALANCE`, `RESTRICTED`
    #[serde(rename = "bnplStatus")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bnpl_status: Option<models::AccountStatus>,
    /// Fees charged on the buy now pay later purchase
    #[serde(rename = "fees")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fees: Option<f64>,
    /// Amount of next payment
    #[serde(rename = "nextPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_amount: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "nextPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_date: Option<chrono::naive::NaiveDate>,
    /// Buy now pay later details
    #[serde(rename = "purchaseDetails")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_details: Option<models::BuyNowPayLaterPurchaseDetails>,
    /// Breakdown of payment details
    #[serde(rename = "paymentDetails")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_details: Option<models::PaymentDetails>,
    /// The outstanding balance on the buy now pay later purchase
    #[serde(rename = "outstandingBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outstanding_balance: Option<f64>,
    /// The transaction type; one of `CHECK`, `PAYMENT`, `FEE`, `ADJUSTMENT`, `INTEREST`, `PURCHASE`
    #[serde(rename = "transactionType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<models::BuyNowPayLaterTransactionType>,
}
impl BuyNowPayLaterTransaction {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> BuyNowPayLaterTransaction {
        BuyNowPayLaterTransaction {
            account_id: None,
            transaction_id: None,
            posted_timestamp: None,
            transaction_timestamp: None,
            description: None,
            transaction_payee: None,
            debit_credit_memo: None,
            status: None,
            amount: None,
            reward: None,
            fi_attributes: None,
            links: None,
            account_category,
            reference_transaction_id: None,
            card_number_display: None,
            memo: None,
            category: None,
            sub_category: None,
            reference: None,
            foreign_amount: None,
            foreign_currency: None,
            image_ids: None,
            line_item: None,
            bnpl_status: None,
            fees: None,
            next_payment_amount: None,
            next_payment_date: None,
            purchase_details: None,
            payment_details: None,
            outstanding_balance: None,
            transaction_type: None,
        }
    }
}
/// Converts the BuyNowPayLaterTransaction value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for BuyNowPayLaterTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            self.transaction_id.as_ref().map(|transaction_id| {
                ["transactionId".to_string(), transaction_id.to_string()].join(",")
            }),
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            self.reference_transaction_id
                .as_ref()
                .map(|reference_transaction_id| {
                    [
                        "referenceTransactionId".to_string(),
                        reference_transaction_id.to_string(),
                    ]
                    .join(",")
                }),
            self.card_number_display
                .as_ref()
                .map(|card_number_display| {
                    [
                        "cardNumberDisplay".to_string(),
                        card_number_display.to_string(),
                    ]
                    .join(",")
                }),
            self.memo
                .as_ref()
                .map(|memo| ["memo".to_string(), memo.to_string()].join(",")),
            self.category
                .as_ref()
                .map(|category| ["category".to_string(), category.to_string()].join(",")),
            self.sub_category.as_ref().map(|sub_category| {
                ["subCategory".to_string(), sub_category.to_string()].join(",")
            }),
            self.reference
                .as_ref()
                .map(|reference| ["reference".to_string(), reference.to_string()].join(",")),
            self.foreign_amount.as_ref().map(|foreign_amount| {
                ["foreignAmount".to_string(), foreign_amount.to_string()].join(",")
            }),
            self.image_ids.as_ref().map(|image_ids| {
                [
                    "imageIds".to_string(),
                    image_ids
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                ]
                .join(",")
            }),
            self.fees
                .as_ref()
                .map(|fees| ["fees".to_string(), fees.to_string()].join(",")),
            self.next_payment_amount
                .as_ref()
                .map(|next_payment_amount| {
                    [
                        "nextPaymentAmount".to_string(),
                        next_payment_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.outstanding_balance
                .as_ref()
                .map(|outstanding_balance| {
                    [
                        "outstandingBalance".to_string(),
                        outstanding_balance.to_string(),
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
/// Converts Query Parameters representation (style=form, explode=false) to a BuyNowPayLaterTransaction value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for BuyNowPayLaterTransaction {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_id: Vec<String>,
            pub transaction_id: Vec<String>,
            pub posted_timestamp: Vec<chrono::DateTime<chrono::Utc>>,
            pub transaction_timestamp: Vec<chrono::DateTime<chrono::Utc>>,
            pub description: Vec<String>,
            pub transaction_payee: Vec<models::TransactionPayee>,
            pub debit_credit_memo: Vec<models::DebitCreditMemo>,
            pub status: Vec<models::TransactionStatus>,
            pub amount: Vec<f64>,
            pub reward: Vec<models::TransactionReward>,
            pub fi_attributes: Vec<Vec<models::FiAttribute>>,
            pub links: Vec<Vec<models::HateoasLink>>,
            pub account_category: Vec<crate::types::Object>,
            pub reference_transaction_id: Vec<String>,
            pub card_number_display: Vec<String>,
            pub memo: Vec<String>,
            pub category: Vec<String>,
            pub sub_category: Vec<String>,
            pub reference: Vec<String>,
            pub foreign_amount: Vec<f64>,
            pub foreign_currency: Vec<models::Iso4217CurrencyCode>,
            pub image_ids: Vec<Vec<String>>,
            pub line_item: Vec<Vec<models::LineItem>>,
            pub bnpl_status: Vec<models::AccountStatus>,
            pub fees: Vec<f64>,
            pub next_payment_amount: Vec<f64>,
            pub next_payment_date: Vec<chrono::naive::NaiveDate>,
            pub purchase_details: Vec<models::BuyNowPayLaterPurchaseDetails>,
            pub payment_details: Vec<models::PaymentDetails>,
            pub outstanding_balance: Vec<f64>,
            pub transaction_type: Vec<models::BuyNowPayLaterTransactionType>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing BuyNowPayLaterTransaction".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "accountId" => intermediate_rep.account_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionId" => intermediate_rep.transaction_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "postedTimestamp" => intermediate_rep.posted_timestamp.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionTimestamp" => intermediate_rep.transaction_timestamp.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionPayee" => intermediate_rep.transaction_payee.push(
                        <models::TransactionPayee as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "debitCreditMemo" => intermediate_rep.debit_credit_memo.push(
                        <models::DebitCreditMemo as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "status" => intermediate_rep.status.push(
                        <models::TransactionStatus as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "reward" => intermediate_rep.reward.push(
                        <models::TransactionReward as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in BuyNowPayLaterTransaction"
                                .to_string(),
                        );
                    }
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in BuyNowPayLaterTransaction"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "referenceTransactionId" => intermediate_rep.reference_transaction_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cardNumberDisplay" => intermediate_rep.card_number_display.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "memo" => intermediate_rep.memo.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "category" => intermediate_rep.category.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "subCategory" => intermediate_rep.sub_category.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "reference" => intermediate_rep.reference.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "foreignAmount" => intermediate_rep.foreign_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "foreignCurrency" => intermediate_rep.foreign_currency.push(
                        <models::Iso4217CurrencyCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "imageIds" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in BuyNowPayLaterTransaction"
                                .to_string(),
                        );
                    }
                    "lineItem" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in BuyNowPayLaterTransaction"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "bnplStatus" => intermediate_rep.bnpl_status.push(
                        <models::AccountStatus as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "fees" => intermediate_rep.fees.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nextPaymentAmount" => intermediate_rep.next_payment_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nextPaymentDate" => intermediate_rep.next_payment_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "purchaseDetails" => intermediate_rep.purchase_details.push(
                        <models::BuyNowPayLaterPurchaseDetails as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "paymentDetails" => intermediate_rep.payment_details.push(
                        <models::PaymentDetails as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "outstandingBalance" => intermediate_rep.outstanding_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionType" => intermediate_rep.transaction_type.push(
                        <models::BuyNowPayLaterTransactionType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing BuyNowPayLaterTransaction".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(BuyNowPayLaterTransaction {
            account_id: intermediate_rep.account_id.into_iter().next(),
            transaction_id: intermediate_rep.transaction_id.into_iter().next(),
            posted_timestamp: intermediate_rep.posted_timestamp.into_iter().next(),
            transaction_timestamp: intermediate_rep.transaction_timestamp.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            transaction_payee: intermediate_rep.transaction_payee.into_iter().next(),
            debit_credit_memo: intermediate_rep.debit_credit_memo.into_iter().next(),
            status: intermediate_rep.status.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            reward: intermediate_rep.reward.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| {
                    "accountCategory missing in BuyNowPayLaterTransaction".to_string()
                })?,
            reference_transaction_id: intermediate_rep.reference_transaction_id.into_iter().next(),
            card_number_display: intermediate_rep.card_number_display.into_iter().next(),
            memo: intermediate_rep.memo.into_iter().next(),
            category: intermediate_rep.category.into_iter().next(),
            sub_category: intermediate_rep.sub_category.into_iter().next(),
            reference: intermediate_rep.reference.into_iter().next(),
            foreign_amount: intermediate_rep.foreign_amount.into_iter().next(),
            foreign_currency: intermediate_rep.foreign_currency.into_iter().next(),
            image_ids: intermediate_rep.image_ids.into_iter().next(),
            line_item: intermediate_rep.line_item.into_iter().next(),
            bnpl_status: intermediate_rep.bnpl_status.into_iter().next(),
            fees: intermediate_rep.fees.into_iter().next(),
            next_payment_amount: intermediate_rep.next_payment_amount.into_iter().next(),
            next_payment_date: intermediate_rep.next_payment_date.into_iter().next(),
            purchase_details: intermediate_rep.purchase_details.into_iter().next(),
            payment_details: intermediate_rep.payment_details.into_iter().next(),
            outstanding_balance: intermediate_rep.outstanding_balance.into_iter().next(),
            transaction_type: intermediate_rep.transaction_type.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<BuyNowPayLaterTransaction>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<BuyNowPayLaterTransaction>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for BuyNowPayLaterTransaction - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<BuyNowPayLaterTransaction> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <BuyNowPayLaterTransaction as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into BuyNowPayLaterTransaction - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The type of a buy now pay later transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum BuyNowPayLaterTransactionType {
    #[serde(rename = "ADJUSTMENT")]
    Adjustment,
    #[serde(rename = "FEE")]
    Fee,
    #[serde(rename = "INTEREST")]
    Interest,
    #[serde(rename = "PAYMENT")]
    Payment,
    #[serde(rename = "PURCHASE")]
    Purchase,
}
