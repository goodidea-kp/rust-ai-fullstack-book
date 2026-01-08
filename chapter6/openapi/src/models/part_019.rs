use super::*;
/// Converts the LineOfCreditTransaction value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for LineOfCreditTransaction {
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
            self.check_number.as_ref().map(|check_number| {
                ["checkNumber".to_string(), check_number.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a LineOfCreditTransaction value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for LineOfCreditTransaction {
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
            pub transaction_type: Vec<models::LineOfCreditTransactionType>,
            pub check_number: Vec<i32>,
            pub payment_details: Vec<models::PaymentDetails>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing LineOfCreditTransaction".to_string(),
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
                            "Parsing a container in this style is not supported in LineOfCreditTransaction"
                                .to_string(),
                        );
                    }
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditTransaction"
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
                            "Parsing a container in this style is not supported in LineOfCreditTransaction"
                                .to_string(),
                        );
                    }
                    "lineItem" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditTransaction"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "transactionType" => intermediate_rep.transaction_type.push(
                        <models::LineOfCreditTransactionType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "checkNumber" => intermediate_rep.check_number.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "paymentDetails" => intermediate_rep.payment_details.push(
                        <models::PaymentDetails as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing LineOfCreditTransaction".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(LineOfCreditTransaction {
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
                .ok_or_else(|| "accountCategory missing in LineOfCreditTransaction".to_string())?,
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
            transaction_type: intermediate_rep.transaction_type.into_iter().next(),
            check_number: intermediate_rep.check_number.into_iter().next(),
            payment_details: intermediate_rep.payment_details.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<LineOfCreditTransaction>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<LineOfCreditTransaction>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for LineOfCreditTransaction - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<LineOfCreditTransaction> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <LineOfCreditTransaction as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into LineOfCreditTransaction - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The type of a line of credit transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum LineOfCreditTransactionType {
    #[serde(rename = "ADJUSTMENT")]
    Adjustment,
    #[serde(rename = "CHECK")]
    Check,
    #[serde(rename = "FEE")]
    Fee,
    #[serde(rename = "INTEREST")]
    Interest,
    #[serde(rename = "PAYMENT")]
    Payment,
    #[serde(rename = "PURCHASE")]
    Purchase,
    #[serde(rename = "WITHDRAWAL")]
    Withdrawal,
}
impl validator::Validate for LineOfCreditTransactionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for LineOfCreditTransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LineOfCreditTransactionType::Adjustment => write!(f, "ADJUSTMENT"),
            LineOfCreditTransactionType::Check => write!(f, "CHECK"),
            LineOfCreditTransactionType::Fee => write!(f, "FEE"),
            LineOfCreditTransactionType::Interest => write!(f, "INTEREST"),
            LineOfCreditTransactionType::Payment => write!(f, "PAYMENT"),
            LineOfCreditTransactionType::Purchase => write!(f, "PURCHASE"),
            LineOfCreditTransactionType::Withdrawal => write!(f, "WITHDRAWAL"),
        }
    }
}
impl std::str::FromStr for LineOfCreditTransactionType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ADJUSTMENT" => std::result::Result::Ok(LineOfCreditTransactionType::Adjustment),
            "CHECK" => std::result::Result::Ok(LineOfCreditTransactionType::Check),
            "FEE" => std::result::Result::Ok(LineOfCreditTransactionType::Fee),
            "INTEREST" => std::result::Result::Ok(LineOfCreditTransactionType::Interest),
            "PAYMENT" => std::result::Result::Ok(LineOfCreditTransactionType::Payment),
            "PURCHASE" => std::result::Result::Ok(LineOfCreditTransactionType::Purchase),
            "WITHDRAWAL" => std::result::Result::Ok(LineOfCreditTransactionType::Withdrawal),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// A loan account type
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LoanAccount {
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
    /// Created timestamp (server)
    #[serde(rename = "created_at")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Updated timestamp (server)
    #[serde(rename = "updated_at")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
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
        regex(path = *RE_LOANACCOUNT_BANK_INSTITUTION_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_institution_id: Option<String>,
    /// The Canadian 5-digit Transit number associated with the account number, including leading zeros
    #[serde(rename = "bankTransitId")]
    #[validate(
        regex(path = *RE_LOANACCOUNT_BANK_TRANSIT_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_transit_id: Option<String>,
    /// The periodic interest rate on the loan
    #[serde(rename = "chargedInterest")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charged_interest: Option<models::InterestRate>,
    /// The Annual Percentage Rate on the loan
    #[serde(rename = "annualPercentageRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annual_percentage_rate: Option<f64>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "balanceAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_as_of: Option<chrono::DateTime<chrono::Utc>>,
    /// Principal balance of loan
    #[serde(rename = "principalBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_balance: Option<f64>,
    /// Escrow balance of loan
    #[serde(rename = "escrowBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escrow_balance: Option<f64>,
    /// Original principal of loan
    #[serde(rename = "originalPrincipal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_principal: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "originatingDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub originating_date: Option<chrono::naive::NaiveDate>,
    /// Term of loan in months
    #[serde(rename = "loanTerm")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_term: Option<i32>,
    /// Total number of payments
    #[serde(rename = "totalNumberOfPayments")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_number_of_payments: Option<i32>,
    /// Amount of next payment
    #[serde(rename = "nextPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_amount: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "nextPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_date: Option<chrono::naive::NaiveDate>,
    /// DAILY, WEEKLY, BIWEEKLY, SEMIMONTHLY, MONTHLY, SEMIANNUALLY, ANNUALLY
    #[serde(rename = "paymentFrequency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_frequency: Option<models::PaymentFrequency>,
    /// DAILY, WEEKLY, BIWEEKLY, SEMIMONTHLY, MONTHLY, SEMIANNUALLY, ANNUALLY
    #[serde(rename = "compoundingPeriod")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compounding_period: Option<models::CompoundingPeriod>,
    /// Payoff amount
    #[serde(rename = "payOffAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_off_amount: Option<f64>,
    /// Last payment amount
    #[serde(rename = "lastPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_amount: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "lastPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "maturityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maturity_date: Option<chrono::naive::NaiveDate>,
    /// Interest paid year to date
    #[serde(rename = "interestPaidYearToDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_paid_year_to_date: Option<f64>,
    /// Current school the student loan is connected to
    #[serde(rename = "currentSchool")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_school: Option<String>,
    /// Name of the institution providing the loan
    #[serde(rename = "loanProviderName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_provider_name: Option<String>,
    /// Transactions on the loan account. Deprecated in release V6.3.1 and will be removed in next major release. Transactions are returned in the `searchForAccountTransactions` operation response.
    #[serde(rename = "transactions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<Vec<models::LoanTransaction>>,
}
impl LoanAccount {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> LoanAccount {
        LoanAccount {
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
            created_at: None,
            updated_at: None,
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
            charged_interest: None,
            annual_percentage_rate: None,
            balance_as_of: None,
            principal_balance: None,
            escrow_balance: None,
            original_principal: None,
            originating_date: None,
            loan_term: None,
            total_number_of_payments: None,
            next_payment_amount: None,
            next_payment_date: None,
            payment_frequency: None,
            compounding_period: None,
            pay_off_amount: None,
            last_payment_amount: None,
            last_payment_date: None,
            maturity_date: None,
            interest_paid_year_to_date: None,
            current_school: None,
            loan_provider_name: None,
            transactions: None,
        }
    }
}
/// Converts the LoanAccount value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for LoanAccount {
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
            self.annual_percentage_rate
                .as_ref()
                .map(|annual_percentage_rate| {
                    [
                        "annualPercentageRate".to_string(),
                        annual_percentage_rate.to_string(),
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
            self.escrow_balance.as_ref().map(|escrow_balance| {
                ["escrowBalance".to_string(), escrow_balance.to_string()].join(",")
            }),
            self.original_principal.as_ref().map(|original_principal| {
                [
                    "originalPrincipal".to_string(),
                    original_principal.to_string(),
                ]
                .join(",")
            }),
            self.loan_term
                .as_ref()
                .map(|loan_term| ["loanTerm".to_string(), loan_term.to_string()].join(",")),
            self.total_number_of_payments
                .as_ref()
                .map(|total_number_of_payments| {
                    [
                        "totalNumberOfPayments".to_string(),
                        total_number_of_payments.to_string(),
                    ]
                    .join(",")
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
            self.pay_off_amount.as_ref().map(|pay_off_amount| {
                ["payOffAmount".to_string(), pay_off_amount.to_string()].join(",")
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
            self.interest_paid_year_to_date
                .as_ref()
                .map(|interest_paid_year_to_date| {
                    [
                        "interestPaidYearToDate".to_string(),
                        interest_paid_year_to_date.to_string(),
                    ]
                    .join(",")
                }),
            self.current_school.as_ref().map(|current_school| {
                ["currentSchool".to_string(), current_school.to_string()].join(",")
            }),
            self.loan_provider_name.as_ref().map(|loan_provider_name| {
                [
                    "loanProviderName".to_string(),
                    loan_provider_name.to_string(),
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
/// Converts Query Parameters representation (style=form, explode=false) to a LoanAccount value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for LoanAccount {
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
            pub charged_interest: Vec<models::InterestRate>,
            pub annual_percentage_rate: Vec<f64>,
            pub balance_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub principal_balance: Vec<f64>,
            pub escrow_balance: Vec<f64>,
            pub original_principal: Vec<f64>,
            pub originating_date: Vec<chrono::naive::NaiveDate>,
            pub loan_term: Vec<i32>,
            pub total_number_of_payments: Vec<i32>,
            pub next_payment_amount: Vec<f64>,
            pub next_payment_date: Vec<chrono::naive::NaiveDate>,
            pub payment_frequency: Vec<models::PaymentFrequency>,
            pub compounding_period: Vec<models::CompoundingPeriod>,
            pub pay_off_amount: Vec<f64>,
            pub last_payment_amount: Vec<f64>,
            pub last_payment_date: Vec<chrono::naive::NaiveDate>,
            pub maturity_date: Vec<chrono::naive::NaiveDate>,
            pub interest_paid_year_to_date: Vec<f64>,
            pub current_school: Vec<String>,
            pub loan_provider_name: Vec<String>,
            pub transactions: Vec<Vec<models::LoanTransaction>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing LoanAccount".to_string(),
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
                            "Parsing a container in this style is not supported in LoanAccount"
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
                    "chargedInterest" => intermediate_rep.charged_interest.push(
                        <models::InterestRate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "annualPercentageRate" => intermediate_rep.annual_percentage_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceAsOf" => intermediate_rep.balance_as_of.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "principalBalance" => intermediate_rep.principal_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "escrowBalance" => intermediate_rep.escrow_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "originalPrincipal" => intermediate_rep.original_principal.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "originatingDate" => intermediate_rep.originating_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanTerm" => intermediate_rep.loan_term.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "totalNumberOfPayments" => intermediate_rep.total_number_of_payments.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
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
                    "paymentFrequency" => intermediate_rep.payment_frequency.push(
                        <models::PaymentFrequency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "compoundingPeriod" => intermediate_rep.compounding_period.push(
                        <models::CompoundingPeriod as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payOffAmount" => intermediate_rep.pay_off_amount.push(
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
                    "maturityDate" => intermediate_rep.maturity_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestPaidYearToDate" => intermediate_rep.interest_paid_year_to_date.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentSchool" => intermediate_rep.current_school.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanProviderName" => intermediate_rep.loan_provider_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "transactions" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LoanAccount"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing LoanAccount".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(LoanAccount {
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in LoanAccount".to_string())?,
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
            charged_interest: intermediate_rep.charged_interest.into_iter().next(),
            annual_percentage_rate: intermediate_rep.annual_percentage_rate.into_iter().next(),
            balance_as_of: intermediate_rep.balance_as_of.into_iter().next(),
            principal_balance: intermediate_rep.principal_balance.into_iter().next(),
            escrow_balance: intermediate_rep.escrow_balance.into_iter().next(),
            original_principal: intermediate_rep.original_principal.into_iter().next(),
            originating_date: intermediate_rep.originating_date.into_iter().next(),
            loan_term: intermediate_rep.loan_term.into_iter().next(),
            total_number_of_payments: intermediate_rep.total_number_of_payments.into_iter().next(),
            next_payment_amount: intermediate_rep.next_payment_amount.into_iter().next(),
            next_payment_date: intermediate_rep.next_payment_date.into_iter().next(),
            payment_frequency: intermediate_rep.payment_frequency.into_iter().next(),
            compounding_period: intermediate_rep.compounding_period.into_iter().next(),
            pay_off_amount: intermediate_rep.pay_off_amount.into_iter().next(),
            last_payment_amount: intermediate_rep.last_payment_amount.into_iter().next(),
            last_payment_date: intermediate_rep.last_payment_date.into_iter().next(),
            maturity_date: intermediate_rep.maturity_date.into_iter().next(),
            interest_paid_year_to_date: intermediate_rep
                .interest_paid_year_to_date
                .into_iter()
                .next(),
            current_school: intermediate_rep.current_school.into_iter().next(),
            loan_provider_name: intermediate_rep.loan_provider_name.into_iter().next(),
            created_at: None,
            updated_at: None,
            transactions: intermediate_rep.transactions.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<LoanAccount>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<LoanAccount>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for LoanAccount - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<LoanAccount> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <LoanAccount as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into LoanAccount - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The frequency of payments on a loan
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum LoanPaymentFrequency {
    #[serde(rename = "ANNUALLY")]
    Annually,
    #[serde(rename = "BIMONTHLY")]
    Bimonthly,
    #[serde(rename = "BIWEEKLY")]
    Biweekly,
    #[serde(rename = "FOURWEEKS")]
    Fourweeks,
    #[serde(rename = "MONTHLY")]
    Monthly,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "QUARTERLY")]
    Quarterly,
    #[serde(rename = "SEMIANNUALLY")]
    Semiannually,
    #[serde(rename = "TWICEMONTHLY")]
    Twicemonthly,
    #[serde(rename = "WEEKLY")]
    Weekly,
}
impl validator::Validate for LoanPaymentFrequency {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for LoanPaymentFrequency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LoanPaymentFrequency::Annually => write!(f, "ANNUALLY"),
            LoanPaymentFrequency::Bimonthly => write!(f, "BIMONTHLY"),
            LoanPaymentFrequency::Biweekly => write!(f, "BIWEEKLY"),
            LoanPaymentFrequency::Fourweeks => write!(f, "FOURWEEKS"),
            LoanPaymentFrequency::Monthly => write!(f, "MONTHLY"),
            LoanPaymentFrequency::Other => write!(f, "OTHER"),
            LoanPaymentFrequency::Quarterly => write!(f, "QUARTERLY"),
            LoanPaymentFrequency::Semiannually => write!(f, "SEMIANNUALLY"),
            LoanPaymentFrequency::Twicemonthly => write!(f, "TWICEMONTHLY"),
            LoanPaymentFrequency::Weekly => write!(f, "WEEKLY"),
        }
    }
}
impl std::str::FromStr for LoanPaymentFrequency {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUALLY" => std::result::Result::Ok(LoanPaymentFrequency::Annually),
            "BIMONTHLY" => std::result::Result::Ok(LoanPaymentFrequency::Bimonthly),
            "BIWEEKLY" => std::result::Result::Ok(LoanPaymentFrequency::Biweekly),
            "FOURWEEKS" => std::result::Result::Ok(LoanPaymentFrequency::Fourweeks),
            "MONTHLY" => std::result::Result::Ok(LoanPaymentFrequency::Monthly),
            "OTHER" => std::result::Result::Ok(LoanPaymentFrequency::Other),
            "QUARTERLY" => std::result::Result::Ok(LoanPaymentFrequency::Quarterly),
            "SEMIANNUALLY" => std::result::Result::Ok(LoanPaymentFrequency::Semiannually),
            "TWICEMONTHLY" => std::result::Result::Ok(LoanPaymentFrequency::Twicemonthly),
            "WEEKLY" => std::result::Result::Ok(LoanPaymentFrequency::Weekly),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// A transaction on a loan account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LoanTransaction {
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
    /// PAYMENT, FEE, ADJUSTMENT, INTEREST
    #[serde(rename = "transactionType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<models::LoanTransactionType>,
    /// Breakdown of payment details
    #[serde(rename = "paymentDetails")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_details: Option<models::PaymentDetails>,
}
impl LoanTransaction {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> LoanTransaction {
        LoanTransaction {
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
            transaction_type: None,
            payment_details: None,
        }
    }
}
/// Converts the LoanTransaction value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for LoanTransaction {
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
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a LoanTransaction value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for LoanTransaction {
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
            pub transaction_type: Vec<models::LoanTransactionType>,
            pub payment_details: Vec<models::PaymentDetails>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing LoanTransaction".to_string(),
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
                            "Parsing a container in this style is not supported in LoanTransaction"
                                .to_string(),
                        );
                    }
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LoanTransaction"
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
                            "Parsing a container in this style is not supported in LoanTransaction"
                                .to_string(),
                        );
                    }
                    "lineItem" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LoanTransaction"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "transactionType" => intermediate_rep.transaction_type.push(
                        <models::LoanTransactionType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "paymentDetails" => intermediate_rep.payment_details.push(
                        <models::PaymentDetails as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing LoanTransaction".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(LoanTransaction {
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
                .ok_or_else(|| "accountCategory missing in LoanTransaction".to_string())?,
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
            transaction_type: intermediate_rep.transaction_type.into_iter().next(),
            payment_details: intermediate_rep.payment_details.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<LoanTransaction>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<LoanTransaction>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for LoanTransaction - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<LoanTransaction> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <LoanTransaction as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into LoanTransaction - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Defines the type of a loan transaction:   * `ADJUSTMENT`: Adjustment or correction   * `DOUBLE_UP_PAYMENT`: Additional payment beyond the required payment to reduce the principal   * `FEE`: Fee charge. For example, a late payment fee   * `INTEREST`: Interest charge   * `LUMP_SUM_PAYMENT`: A single payment of money, as opposed to a series of payments made over time   * `PAYMENT`: Required payment that satisfies the minimum payment (e.g. principal + interest for mortgages)   * `PAYOFF`: Payment that satisfies the terms of the mortgage loan and completely pays off the debt   * `SKIP_PAYMENT`: Payment that satisfies deferral of a required payment
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum LoanTransactionType {
    #[serde(rename = "ADJUSTMENT")]
    Adjustment,
    #[serde(rename = "DOUBLE_UP_PAYMENT")]
    DoubleUpPayment,
    #[serde(rename = "FEE")]
    Fee,
    #[serde(rename = "INTEREST")]
    Interest,
    #[serde(rename = "LUMP_SUM_PAYMENT")]
    LumpSumPayment,
    #[serde(rename = "PAYMENT")]
    Payment,
    #[serde(rename = "PAYOFF")]
    Payoff,
    #[serde(rename = "SKIP_PAYMENT")]
    SkipPayment,
}
impl validator::Validate for LoanTransactionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for LoanTransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LoanTransactionType::Adjustment => write!(f, "ADJUSTMENT"),
            LoanTransactionType::DoubleUpPayment => write!(f, "DOUBLE_UP_PAYMENT"),
            LoanTransactionType::Fee => write!(f, "FEE"),
            LoanTransactionType::Interest => write!(f, "INTEREST"),
            LoanTransactionType::LumpSumPayment => write!(f, "LUMP_SUM_PAYMENT"),
            LoanTransactionType::Payment => write!(f, "PAYMENT"),
            LoanTransactionType::Payoff => write!(f, "PAYOFF"),
            LoanTransactionType::SkipPayment => write!(f, "SKIP_PAYMENT"),
        }
    }
}
impl std::str::FromStr for LoanTransactionType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ADJUSTMENT" => std::result::Result::Ok(LoanTransactionType::Adjustment),
            "DOUBLE_UP_PAYMENT" => std::result::Result::Ok(LoanTransactionType::DoubleUpPayment),
            "FEE" => std::result::Result::Ok(LoanTransactionType::Fee),
            "INTEREST" => std::result::Result::Ok(LoanTransactionType::Interest),
            "LUMP_SUM_PAYMENT" => std::result::Result::Ok(LoanTransactionType::LumpSumPayment),
            "PAYMENT" => std::result::Result::Ok(LoanTransactionType::Payment),
            "PAYOFF" => std::result::Result::Ok(LoanTransactionType::Payoff),
            "SKIP_PAYMENT" => std::result::Result::Ok(LoanTransactionType::SkipPayment),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// A mutual fund
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct MutualFundSecurity {
    #[serde(rename = "securityCategory")]
    pub security_category: crate::types::Object,
    /// Mutual fund type. One of OPENEND, CLOSEEND, OTHER
    #[serde(rename = "mutualFundType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mutual_fund_type: Option<models::MutualFundType>,
    /// Units in the FI's street name, positive quantity
    #[serde(rename = "unitsStreet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units_street: Option<f64>,
    /// Units in user's name directly, positive  quantity
    #[serde(rename = "unitsUser")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units_user: Option<f64>,
    /// Reinvest dividends
    #[serde(rename = "reinvestDividends")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reinvest_dividends: Option<bool>,
    /// Reinvest capital gains
    #[serde(rename = "reinvestCapitalGains")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reinvest_capital_gains: Option<bool>,
    /// Current yield reported as portion of the fund's assets
    #[serde(rename = "yield")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_yield: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "yieldAsOfDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yield_as_of_date: Option<chrono::naive::NaiveDate>,
}
impl MutualFundSecurity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(security_category: crate::types::Object) -> MutualFundSecurity {
        MutualFundSecurity {
            security_category,
            mutual_fund_type: None,
            units_street: None,
            units_user: None,
            reinvest_dividends: None,
            reinvest_capital_gains: None,
            r_yield: None,
            yield_as_of_date: None,
        }
    }
}
