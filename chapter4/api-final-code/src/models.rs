#![allow(unused_qualifications)]

use http::HeaderValue;
use validator::Validate;

#[cfg(feature = "server")]
use crate::header;
use crate::{models, types::*};

#[allow(dead_code)]
pub fn check_xss_string(v: &str) -> std::result::Result<(), validator::ValidationError> {
    if ammonia::is_html(v) {
        std::result::Result::Err(validator::ValidationError::new("xss detected"))
    } else {
        std::result::Result::Ok(())
    }
}

#[allow(dead_code)]
pub fn check_xss_vec_string(v: &[String]) -> std::result::Result<(), validator::ValidationError> {
    if v.iter().any(|i| ammonia::is_html(i)) {
        std::result::Result::Err(validator::ValidationError::new("xss detected"))
    } else {
        std::result::Result::Ok(())
    }
}

#[allow(dead_code)]
pub fn check_xss_map_string(
    v: &std::collections::HashMap<String, String>,
) -> std::result::Result<(), validator::ValidationError> {
    if v.keys().any(|k| ammonia::is_html(k)) || v.values().any(|v| ammonia::is_html(v)) {
        std::result::Result::Err(validator::ValidationError::new("xss detected"))
    } else {
        std::result::Result::Ok(())
    }
}

#[allow(dead_code)]
pub fn check_xss_map_nested<T>(
    v: &std::collections::HashMap<String, T>,
) -> std::result::Result<(), validator::ValidationError>
where
    T: validator::Validate,
{
    if v.keys().any(|k| ammonia::is_html(k)) || v.values().any(|v| v.validate().is_err()) {
        std::result::Result::Err(validator::ValidationError::new("xss detected"))
    } else {
        std::result::Result::Ok(())
    }
}

#[allow(dead_code)]
pub fn check_xss_map<T>(
    v: &std::collections::HashMap<String, T>,
) -> std::result::Result<(), validator::ValidationError> {
    if v.keys().any(|k| ammonia::is_html(k)) {
        std::result::Result::Err(validator::ValidationError::new("xss detected"))
    } else {
        std::result::Result::Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct GetAccountHeaderParams {
    pub x_fapi_interaction_id: uuid::Uuid,
    pub fdx_api_actor_type: Option<String>,
    #[validate(length(max = 256))]
    pub fdx_api_data_provider_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct GetAccountPathParams {
    /// Account Identifier
    pub account_id: String,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct SearchForAccountsHeaderParams {
    pub x_fapi_interaction_id: uuid::Uuid,
    pub fdx_api_actor_type: Option<String>,
    #[validate(length(max = 256))]
    pub fdx_api_data_provider_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct SearchForAccountsQueryParams {
    /// Comma separated list of account ids
    #[serde(rename = "accountIds")]
    #[serde(default)]
    pub account_ids: Vec<String>,
    /// Start time for use in retrieval of transactions
    #[serde(rename = "startTime")]
    #[serde(default)]
    pub start_time: Vec<chrono::naive::NaiveDate>,
    /// End time for use in retrieval of transactions
    #[serde(rename = "endTime")]
    #[serde(default)]
    pub end_time: Vec<chrono::naive::NaiveDate>,
    /// Start date for use in retrieval of elements (ISO 8601 format). Provider to define the date ranges and behaviors they will support. Example of defined behavior:   - Recipients need to either specify both start date and end date or neither.     If both start date and end date are not specified; default provided.     Default range: 7 Days of past data. (Today's date - 6 days both dates are inclusive)   - Recipient can specify the same start date and end date.     The returned data will reflect transactions from that date   - If start date and end date both are specified and if start date is later than end date,     return 'invalid date range' error code: 703, HTTPS 400 per the FDX spec   - If start Date and end date both are specified and if start date is older than what the Data Provider supports,     then the Data Provider should return 'invalid date range' error code: 703, HTTPS 400 per the FDX spec.     Example: If today is 5/14/2024 and the DP supports 24 months, the start date should be 5/14/2022 and newer;     it should not be 5/13/2022 or older   - If start date is specified but end date is not specified or vice versa;     Data Provider should return 'invalid date range' error code: 703, HTTPS 400 per the FDX spec
    #[serde(rename = "startDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::naive::NaiveDate>,
    /// End date for use in retrieval of elements (ISO 8601 format). Provider to define the date ranges and behaviors they will support. Example of defined behavior:   - Recipients need to either specify both start date and end date or neither.     If both start date and end date are not specified; default provided.     Default range: 7 Days of past data. (Today's date - 6 days both dates are inclusive)   - Recipient can specify the same start date and end date. The returned data will reflect transactions from that date   - If start date and end date both are specified and if start date is later than end date,     return 'invalid date range' error code: 703, HTTPS 400 per the FDX spec   - If start Date and end date both are specified and if start date is older than what the Data Provider supports,     then the Data Provider should return 'invalid date range' error code: 703, HTTPS 400 per the FDX spec.     Example: If today is 5/14/2024 and the DP supports 24 months, the start date should be 5/14/2022 and newer;     it should not be 5/13/2022 or older   - If start date is specified but end date is not specified or vice versa;     Data Provider should return 'invalid date range' error code: 703, HTTPS 400 per the FDX spec   - If end date is today's date, the most recent transactions from the time the request is received will be returned
    #[serde(rename = "endDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::naive::NaiveDate>,
    /// Flag to indicate if you want a lightweight array of metadata (AccountDescriptor or Tax or Operations) or full item details (Account or a Tax subclass or Availability details). If set to 'lightweight', should only return the fields associated with the metadata entity. This field is not required, defaults to lightweight
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "resultType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_type: Option<String>,
    /// Opaque cursor used by the provider to send the next set of records. Deprecated in favor of PageKeyQuery, will be removed with a future major release
    #[serde(rename = "offset")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<String>,
    /// Opaque cursor used by the provider to send the next set of records. Pagination can be implemented per provider's preference
    #[serde(rename = "pageKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_key: Option<String>,
    /// Number of elements that the consumer wishes to receive. Providers should implement reasonable default/maximum/minimum values based on their internal architecture and update their documentation accordingly
    #[serde(rename = "limit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
}

/// An abstract account entity that concrete account entities extend
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Account {
    /// The entity type of this Account
    #[serde(rename = "accountCategory")]
    #[validate(nested)]
    pub account_category: models::AccountCategory,

    /// Long-term persistent identity of the account, though not an account number. This identity must be unique to the owning institution
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    #[serde(rename = "error")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<models::Error1>,

    /// Account type
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "accountType")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,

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

    /// Unique ID of the marketed product for this account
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

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "accountOpenDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_open_date: Option<chrono::naive::NaiveDate>,

    /// Account closing date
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
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Long-term persistent identity of the parent account. This is used to group accounts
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

    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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

    /// MICR Number
    #[serde(rename = "micrNumber")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub micr_number: Option<String>,

    /// Date that last transaction occurred on account
    #[serde(rename = "lastActivityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity_date: Option<chrono::naive::NaiveDate>,

    /// Long-term persistent identity of rewards program associated with this account
    #[serde(rename = "rewardProgramId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_program_id: Option<String>,

    /// Default is false. If present and true, a call to retrieve transactions will not return any further details about this account. This is an optimization that allows an FDX API server to return transactions and account details in a single call
    #[serde(rename = "transactionsIncluded")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions_included: Option<bool>,

    #[serde(rename = "domicile")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domicile: Option<models::DomicileEntity>,

    /// The Canadian 3-digit Institution (FID) associated with the account number, including leading zeros
    #[serde(rename = "bankInstitutionId")]
    #[validate(
            regex(path = *RE_ACCOUNT_BANK_INSTITUTION_ID),
          custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_institution_id: Option<String>,

    /// The Canadian 5-digit Transit number associated with the account number, including leading zeros
    #[serde(rename = "bankTransitId")]
    #[validate(
            regex(path = *RE_ACCOUNT_BANK_TRANSIT_ID),
          custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_transit_id: Option<String>,
}

lazy_static::lazy_static! {
    static ref RE_ACCOUNT_BANK_INSTITUTION_ID: regex::Regex = regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_ACCOUNT_BANK_TRANSIT_ID: regex::Regex = regex::Regex::new(r"^[0-9]{5}$").unwrap();
}

impl Account {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: models::AccountCategory) -> Account {
        Account {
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
        }
    }
}

/// Converts the Account value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping accountCategory in query parameter serialization
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            // Skipping error in query parameter serialization
            self.account_type.as_ref().map(|account_type| {
                ["accountType".to_string(), account_type.to_string()].join(",")
            }),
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
            // Skipping status in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            // Skipping accountOpenDate in query parameter serialization

            // Skipping accountCloseDate in query parameter serialization

            // Skipping currency in query parameter serialization

            // Skipping fiAttributes in query parameter serialization
            self.parent_account_id.as_ref().map(|parent_account_id| {
                ["parentAccountId".to_string(), parent_account_id.to_string()].join(",")
            }),
            self.line_of_business.as_ref().map(|line_of_business| {
                ["lineOfBusiness".to_string(), line_of_business.to_string()].join(",")
            }),
            // Skipping lineOfBusinessType in query parameter serialization
            self.routing_transit_number
                .as_ref()
                .map(|routing_transit_number| {
                    [
                        "routingTransitNumber".to_string(),
                        routing_transit_number.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping balanceType in query parameter serialization

            // Skipping contact in query parameter serialization
            self.interest_rate.as_ref().map(|interest_rate| {
                ["interestRate".to_string(), interest_rate.to_string()].join(",")
            }),
            // Skipping interestRateType in query parameter serialization

            // Skipping interestRateAsOf in query parameter serialization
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
            // Skipping billPayStatus in query parameter serialization
            self.micr_number
                .as_ref()
                .map(|micr_number| ["micrNumber".to_string(), micr_number.to_string()].join(",")),
            // Skipping lastActivityDate in query parameter serialization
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
            // Skipping domicile in query parameter serialization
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
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a Account value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Account {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_category: Vec<models::AccountCategory>,
            pub account_id: Vec<String>,
            pub error: Vec<models::Error1>,
            pub account_type: Vec<String>,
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
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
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
            pub domicile: Vec<models::DomicileEntity>,
            pub bank_institution_id: Vec<String>,
            pub bank_transit_id: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Account".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(
                        <models::AccountCategory as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountId" => intermediate_rep.account_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "error" => intermediate_rep.error.push(
                        <models::Error1 as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountType" => intermediate_rep.account_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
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
                            "Parsing a container in this style is not supported in Account"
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
                        <models::DomicileEntity as std::str::FromStr>::from_str(val)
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
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Account".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Account {
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in Account".to_string())?,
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
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Account> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Account>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Account>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Account - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Account> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Account as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Account - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Indicates bill pay capabilities for an account.   * `ACTIVE`: Can be used for bill payment   * `AVAILABLE`: Account can be requested for bill payment   * `NOT_AVAILABLE`: Account cannot participate in bill payment   * `PENDING`: Account requested for bill payment, but not available yet
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AccountBillPayStatus {
    #[serde(rename = "ACTIVE")]
    Active,
    #[serde(rename = "AVAILABLE")]
    Available,
    #[serde(rename = "NOT_AVAILABLE")]
    NotAvailable,
    #[serde(rename = "PENDING")]
    Pending,
}

impl validator::Validate for AccountBillPayStatus {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for AccountBillPayStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AccountBillPayStatus::Active => write!(f, "ACTIVE"),
            AccountBillPayStatus::Available => write!(f, "AVAILABLE"),
            AccountBillPayStatus::NotAvailable => write!(f, "NOT_AVAILABLE"),
            AccountBillPayStatus::Pending => write!(f, "PENDING"),
        }
    }
}

impl std::str::FromStr for AccountBillPayStatus {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ACTIVE" => std::result::Result::Ok(AccountBillPayStatus::Active),
            "AVAILABLE" => std::result::Result::Ok(AccountBillPayStatus::Available),
            "NOT_AVAILABLE" => std::result::Result::Ok(AccountBillPayStatus::NotAvailable),
            "PENDING" => std::result::Result::Ok(AccountBillPayStatus::Pending),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The category of account
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AccountCategory {
    #[serde(rename = "ANNUITY_ACCOUNT")]
    AnnuityAccount,
    #[serde(rename = "BNPL_ACCOUNT")]
    BnplAccount,
    #[serde(rename = "COMMERCIAL_ACCOUNT")]
    CommercialAccount,
    #[serde(rename = "DEPOSIT_ACCOUNT")]
    DepositAccount,
    #[serde(rename = "DIGITAL_WALLET")]
    DigitalWallet,
    #[serde(rename = "INSURANCE_ACCOUNT")]
    InsuranceAccount,
    #[serde(rename = "INVESTMENT_ACCOUNT")]
    InvestmentAccount,
    #[serde(rename = "LOAN_ACCOUNT")]
    LoanAccount,
    #[serde(rename = "LOC_ACCOUNT")]
    LocAccount,
}

impl validator::Validate for AccountCategory {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for AccountCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AccountCategory::AnnuityAccount => write!(f, "ANNUITY_ACCOUNT"),
            AccountCategory::BnplAccount => write!(f, "BNPL_ACCOUNT"),
            AccountCategory::CommercialAccount => write!(f, "COMMERCIAL_ACCOUNT"),
            AccountCategory::DepositAccount => write!(f, "DEPOSIT_ACCOUNT"),
            AccountCategory::DigitalWallet => write!(f, "DIGITAL_WALLET"),
            AccountCategory::InsuranceAccount => write!(f, "INSURANCE_ACCOUNT"),
            AccountCategory::InvestmentAccount => write!(f, "INVESTMENT_ACCOUNT"),
            AccountCategory::LoanAccount => write!(f, "LOAN_ACCOUNT"),
            AccountCategory::LocAccount => write!(f, "LOC_ACCOUNT"),
        }
    }
}

impl std::str::FromStr for AccountCategory {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUITY_ACCOUNT" => std::result::Result::Ok(AccountCategory::AnnuityAccount),
            "BNPL_ACCOUNT" => std::result::Result::Ok(AccountCategory::BnplAccount),
            "COMMERCIAL_ACCOUNT" => std::result::Result::Ok(AccountCategory::CommercialAccount),
            "DEPOSIT_ACCOUNT" => std::result::Result::Ok(AccountCategory::DepositAccount),
            "DIGITAL_WALLET" => std::result::Result::Ok(AccountCategory::DigitalWallet),
            "INSURANCE_ACCOUNT" => std::result::Result::Ok(AccountCategory::InsuranceAccount),
            "INVESTMENT_ACCOUNT" => std::result::Result::Ok(AccountCategory::InvestmentAccount),
            "LOAN_ACCOUNT" => std::result::Result::Ok(AccountCategory::LoanAccount),
            "LOC_ACCOUNT" => std::result::Result::Ok(AccountCategory::LocAccount),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The categories of deposit account types
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AccountCategoryDeposit {
    #[serde(rename = "ANNUITY_ACCOUNT")]
    AnnuityAccount,
    #[serde(rename = "COMMERCIAL_ACCOUNT")]
    CommercialAccount,
    #[serde(rename = "DEPOSIT_ACCOUNT")]
    DepositAccount,
    #[serde(rename = "DIGITAL_WALLET")]
    DigitalWallet,
    #[serde(rename = "INSURANCE_ACCOUNT")]
    InsuranceAccount,
    #[serde(rename = "INVESTMENT_ACCOUNT")]
    InvestmentAccount,
}

impl validator::Validate for AccountCategoryDeposit {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for AccountCategoryDeposit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AccountCategoryDeposit::AnnuityAccount => write!(f, "ANNUITY_ACCOUNT"),
            AccountCategoryDeposit::CommercialAccount => write!(f, "COMMERCIAL_ACCOUNT"),
            AccountCategoryDeposit::DepositAccount => write!(f, "DEPOSIT_ACCOUNT"),
            AccountCategoryDeposit::DigitalWallet => write!(f, "DIGITAL_WALLET"),
            AccountCategoryDeposit::InsuranceAccount => write!(f, "INSURANCE_ACCOUNT"),
            AccountCategoryDeposit::InvestmentAccount => write!(f, "INVESTMENT_ACCOUNT"),
        }
    }
}

impl std::str::FromStr for AccountCategoryDeposit {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUITY_ACCOUNT" => std::result::Result::Ok(AccountCategoryDeposit::AnnuityAccount),
            "COMMERCIAL_ACCOUNT" => {
                std::result::Result::Ok(AccountCategoryDeposit::CommercialAccount)
            }
            "DEPOSIT_ACCOUNT" => std::result::Result::Ok(AccountCategoryDeposit::DepositAccount),
            "DIGITAL_WALLET" => std::result::Result::Ok(AccountCategoryDeposit::DigitalWallet),
            "INSURANCE_ACCOUNT" => {
                std::result::Result::Ok(AccountCategoryDeposit::InsuranceAccount)
            }
            "INVESTMENT_ACCOUNT" => {
                std::result::Result::Ok(AccountCategoryDeposit::InvestmentAccount)
            }
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The categories of Line of Credit account types
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AccountCategoryLineOfCredit {
    #[serde(rename = "BNPL_ACCOUNT")]
    BnplAccount,
    #[serde(rename = "LOAN_ACCOUNT")]
    LoanAccount,
    #[serde(rename = "LOC_ACCOUNT")]
    LocAccount,
}

impl validator::Validate for AccountCategoryLineOfCredit {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for AccountCategoryLineOfCredit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AccountCategoryLineOfCredit::BnplAccount => write!(f, "BNPL_ACCOUNT"),
            AccountCategoryLineOfCredit::LoanAccount => write!(f, "LOAN_ACCOUNT"),
            AccountCategoryLineOfCredit::LocAccount => write!(f, "LOC_ACCOUNT"),
        }
    }
}

impl std::str::FromStr for AccountCategoryLineOfCredit {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BNPL_ACCOUNT" => std::result::Result::Ok(AccountCategoryLineOfCredit::BnplAccount),
            "LOAN_ACCOUNT" => std::result::Result::Ok(AccountCategoryLineOfCredit::LoanAccount),
            "LOC_ACCOUNT" => std::result::Result::Ok(AccountCategoryLineOfCredit::LocAccount),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Contact information for the account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct AccountContact {
    /// Array of the contact email addresses
    #[serde(rename = "emails")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<String>>,

    /// Array of the contact physical addresses
    #[serde(rename = "addresses")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<models::DeliveryAddress>>,

    /// Array of the contact telephone numbers
    #[serde(rename = "telephones")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephones: Option<Vec<models::TelephoneNumber>>,

    /// Owners of the account
    #[serde(rename = "holders")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<Vec<models::AccountHolder>>,
}

impl AccountContact {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> AccountContact {
        AccountContact {
            emails: None,
            addresses: None,
            telephones: None,
            holders: None,
        }
    }
}

/// Converts the AccountContact value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for AccountContact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.emails.as_ref().map(|emails| {
                [
                    "emails".to_string(),
                    emails
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                ]
                .join(",")
            }),
            // Skipping addresses in query parameter serialization

            // Skipping telephones in query parameter serialization

            // Skipping holders in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a AccountContact value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountContact {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub emails: Vec<Vec<String>>,
            pub addresses: Vec<Vec<models::DeliveryAddress>>,
            pub telephones: Vec<Vec<models::TelephoneNumber>>,
            pub holders: Vec<Vec<models::AccountHolder>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing AccountContact".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    "emails" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountContact"
                                .to_string(),
                        );
                    }
                    "addresses" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountContact"
                                .to_string(),
                        );
                    }
                    "telephones" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountContact"
                                .to_string(),
                        );
                    }
                    "holders" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountContact"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing AccountContact".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(AccountContact {
            emails: intermediate_rep.emails.into_iter().next(),
            addresses: intermediate_rep.addresses.into_iter().next(),
            telephones: intermediate_rep.telephones.into_iter().next(),
            holders: intermediate_rep.holders.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<AccountContact> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<AccountContact>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<AccountContact>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for AccountContact - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<AccountContact> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <AccountContact as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into AccountContact - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// This descriptor provides minimal information about the account for use in lightweight arrays
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct AccountDescriptor {
    /// The entity type of this Account
    #[serde(rename = "accountCategory")]
    #[validate(nested)]
    pub account_category: models::AccountCategory,

    /// Long-term persistent identity of the account, though not an account number. This identity must be unique to the owning institution
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    #[serde(rename = "error")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<models::Error1>,

    /// Account type
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "accountType")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,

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

    /// Unique ID of the marketed product for this account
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

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "accountOpenDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_open_date: Option<chrono::naive::NaiveDate>,

    /// Account closing date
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
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,
}

impl AccountDescriptor {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: models::AccountCategory) -> AccountDescriptor {
        AccountDescriptor {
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
        }
    }
}

/// Converts the AccountDescriptor value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for AccountDescriptor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping accountCategory in query parameter serialization
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            // Skipping error in query parameter serialization
            self.account_type.as_ref().map(|account_type| {
                ["accountType".to_string(), account_type.to_string()].join(",")
            }),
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
            // Skipping status in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            // Skipping accountOpenDate in query parameter serialization

            // Skipping accountCloseDate in query parameter serialization

            // Skipping currency in query parameter serialization

            // Skipping fiAttributes in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a AccountDescriptor value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountDescriptor {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_category: Vec<models::AccountCategory>,
            pub account_id: Vec<String>,
            pub error: Vec<models::Error1>,
            pub account_type: Vec<String>,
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
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing AccountDescriptor".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(
                        <models::AccountCategory as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountId" => intermediate_rep.account_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "error" => intermediate_rep.error.push(
                        <models::Error1 as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountType" => intermediate_rep.account_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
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
                    "fiAttributes" => return std::result::Result::Err(
                        "Parsing a container in this style is not supported in AccountDescriptor"
                            .to_string(),
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing AccountDescriptor".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(AccountDescriptor {
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in AccountDescriptor".to_string())?,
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
        })
    }
}

// Methods for converting between header::IntoHeaderValue<AccountDescriptor> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<AccountDescriptor>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<AccountDescriptor>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for AccountDescriptor - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<AccountDescriptor> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <AccountDescriptor as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into AccountDescriptor - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Extends `Customer` and adds a `relationship` field to define the customer's relationship with an account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct AccountHolder {
    /// Array of the contact email addresses
    #[serde(rename = "emails")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<String>>,

    /// Array of the contact physical addresses
    #[serde(rename = "addresses")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<crate::types::Object>>,

    /// Array of the contact telephone numbers
    #[serde(rename = "telephones")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephones: Option<Vec<crate::types::Object>>,

    /// The person's date of birth
    #[serde(rename = "dateOfBirth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<chrono::naive::NaiveDate>,

    /// Country specific Tax Id associated with this customer. Masked as last four, e.g. xxx-xx-0123, or passed in encrypted payload. (SIN or NAS in Canada, SSN or TIN in US, etc.)
    #[serde(rename = "taxId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,

    /// Country originating the Customer's taxId element
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "taxIdCountry")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id_country: Option<String>,

    /// A federal (such as passport) or state (such as driver's license) issued identifier
    #[serde(rename = "governmentId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub government_id: Option<String>,

    /// Long-term persistent identity of the customer. This identity must be unique to the owning institution
    #[serde(rename = "customerId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,

    /// Type of entity. One of BUSINESS or CONSUMER
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "type")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<String>,

    /// The customer's name
    #[serde(rename = "name")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<crate::types::Object>,

    /// The business customer information, only used if 'type' is 'BUSINESS'.
    #[serde(rename = "businessCustomer")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_customer: Option<crate::types::Object>,

    /// The customer's date of last account activity at the financial institution
    #[serde(rename = "customerStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_start_date: Option<chrono::naive::NaiveDate>,

    /// The customer's date of last account activity at the financial institution
    #[serde(rename = "lastActivityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity_date: Option<chrono::naive::NaiveDate>,

    /// List of accounts related to this customer
    #[serde(rename = "accounts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<crate::types::Object>>,

    /// Customer's relationship to the account
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "relationship")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship: Option<String>,
}

impl AccountHolder {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> AccountHolder {
        AccountHolder {
            emails: None,
            addresses: None,
            telephones: None,
            date_of_birth: None,
            tax_id: None,
            tax_id_country: None,
            government_id: None,
            customer_id: None,
            r_type: None,
            name: None,
            business_customer: None,
            customer_start_date: None,
            last_activity_date: None,
            accounts: None,
            relationship: None,
        }
    }
}

/// Converts the AccountHolder value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for AccountHolder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.emails.as_ref().map(|emails| {
                [
                    "emails".to_string(),
                    emails
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                ]
                .join(",")
            }),
            // Skipping addresses in query parameter serialization

            // Skipping telephones in query parameter serialization

            // Skipping dateOfBirth in query parameter serialization
            self.tax_id
                .as_ref()
                .map(|tax_id| ["taxId".to_string(), tax_id.to_string()].join(",")),
            self.tax_id_country.as_ref().map(|tax_id_country| {
                ["taxIdCountry".to_string(), tax_id_country.to_string()].join(",")
            }),
            self.government_id.as_ref().map(|government_id| {
                ["governmentId".to_string(), government_id.to_string()].join(",")
            }),
            self.customer_id
                .as_ref()
                .map(|customer_id| ["customerId".to_string(), customer_id.to_string()].join(",")),
            self.r_type
                .as_ref()
                .map(|r_type| ["type".to_string(), r_type.to_string()].join(",")),
            // Skipping name in query parameter serialization
            // Skipping name in query parameter serialization

            // Skipping businessCustomer in query parameter serialization

            // Skipping customerStartDate in query parameter serialization

            // Skipping lastActivityDate in query parameter serialization

            // Skipping accounts in query parameter serialization
            self.relationship.as_ref().map(|relationship| {
                ["relationship".to_string(), relationship.to_string()].join(",")
            }),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a AccountHolder value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountHolder {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub emails: Vec<Vec<String>>,
            pub addresses: Vec<Vec<crate::types::Object>>,
            pub telephones: Vec<Vec<crate::types::Object>>,
            pub date_of_birth: Vec<chrono::naive::NaiveDate>,
            pub tax_id: Vec<String>,
            pub tax_id_country: Vec<String>,
            pub government_id: Vec<String>,
            pub customer_id: Vec<String>,
            pub r_type: Vec<String>,
            pub name: Vec<crate::types::Object>,
            pub business_customer: Vec<crate::types::Object>,
            pub customer_start_date: Vec<chrono::naive::NaiveDate>,
            pub last_activity_date: Vec<chrono::naive::NaiveDate>,
            pub accounts: Vec<Vec<crate::types::Object>>,
            pub relationship: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing AccountHolder".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    "emails" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountHolder"
                                .to_string(),
                        );
                    }
                    "addresses" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountHolder"
                                .to_string(),
                        );
                    }
                    "telephones" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountHolder"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "dateOfBirth" => intermediate_rep.date_of_birth.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "taxId" => intermediate_rep.tax_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "taxIdCountry" => intermediate_rep.tax_id_country.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "governmentId" => intermediate_rep.government_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "customerId" => intermediate_rep.customer_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "name" => intermediate_rep.name.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "businessCustomer" => intermediate_rep.business_customer.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "customerStartDate" => intermediate_rep.customer_start_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastActivityDate" => intermediate_rep.last_activity_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "accounts" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountHolder"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "relationship" => intermediate_rep.relationship.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing AccountHolder".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(AccountHolder {
            emails: intermediate_rep.emails.into_iter().next(),
            addresses: intermediate_rep.addresses.into_iter().next(),
            telephones: intermediate_rep.telephones.into_iter().next(),
            date_of_birth: intermediate_rep.date_of_birth.into_iter().next(),
            tax_id: intermediate_rep.tax_id.into_iter().next(),
            tax_id_country: intermediate_rep.tax_id_country.into_iter().next(),
            government_id: intermediate_rep.government_id.into_iter().next(),
            customer_id: intermediate_rep.customer_id.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            name: intermediate_rep.name.into_iter().next(),
            business_customer: intermediate_rep.business_customer.into_iter().next(),
            customer_start_date: intermediate_rep.customer_start_date.into_iter().next(),
            last_activity_date: intermediate_rep.last_activity_date.into_iter().next(),
            accounts: intermediate_rep.accounts.into_iter().next(),
            relationship: intermediate_rep.relationship.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<AccountHolder> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<AccountHolder>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<AccountHolder>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for AccountHolder - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<AccountHolder> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <AccountHolder as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into AccountHolder - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The status of an account
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AccountStatus {
    #[serde(rename = "CLOSED")]
    Closed,
    #[serde(rename = "DELINQUENT")]
    Delinquent,
    #[serde(rename = "NEGATIVECURRENTBALANCE")]
    Negativecurrentbalance,
    #[serde(rename = "OPEN")]
    Open,
    #[serde(rename = "PAID")]
    Paid,
    #[serde(rename = "PENDINGCLOSE")]
    Pendingclose,
    #[serde(rename = "PENDINGOPEN")]
    Pendingopen,
    #[serde(rename = "RESTRICTED")]
    Restricted,
}

impl validator::Validate for AccountStatus {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for AccountStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AccountStatus::Closed => write!(f, "CLOSED"),
            AccountStatus::Delinquent => write!(f, "DELINQUENT"),
            AccountStatus::Negativecurrentbalance => write!(f, "NEGATIVECURRENTBALANCE"),
            AccountStatus::Open => write!(f, "OPEN"),
            AccountStatus::Paid => write!(f, "PAID"),
            AccountStatus::Pendingclose => write!(f, "PENDINGCLOSE"),
            AccountStatus::Pendingopen => write!(f, "PENDINGOPEN"),
            AccountStatus::Restricted => write!(f, "RESTRICTED"),
        }
    }
}

impl std::str::FromStr for AccountStatus {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CLOSED" => std::result::Result::Ok(AccountStatus::Closed),
            "DELINQUENT" => std::result::Result::Ok(AccountStatus::Delinquent),
            "NEGATIVECURRENTBALANCE" => {
                std::result::Result::Ok(AccountStatus::Negativecurrentbalance)
            }
            "OPEN" => std::result::Result::Ok(AccountStatus::Open),
            "PAID" => std::result::Result::Ok(AccountStatus::Paid),
            "PENDINGCLOSE" => std::result::Result::Ok(AccountStatus::Pendingclose),
            "PENDINGOPEN" => std::result::Result::Ok(AccountStatus::Pendingopen),
            "RESTRICTED" => std::result::Result::Ok(AccountStatus::Restricted),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// An instance of an account with full details
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[allow(non_camel_case_types, clippy::large_enum_variant)]
pub enum AccountWithDetails {
    AnnuityAccount(models::AnnuityAccount),
    LineOfCreditAccount(models::LineOfCreditAccount),
    LoanAccount(models::LoanAccount),
}

impl validator::Validate for AccountWithDetails {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        match self {
            Self::AnnuityAccount(v) => v.validate(),
            Self::LineOfCreditAccount(v) => v.validate(),
            Self::LoanAccount(v) => v.validate(),
        }
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a AccountWithDetails value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountWithDetails {
    type Err = serde_json::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        serde_json::from_str(s)
    }
}

impl From<models::AnnuityAccount> for AccountWithDetails {
    fn from(value: models::AnnuityAccount) -> Self {
        Self::AnnuityAccount(value)
    }
}
impl From<models::LineOfCreditAccount> for AccountWithDetails {
    fn from(value: models::LineOfCreditAccount) -> Self {
        Self::LineOfCreditAccount(value)
    }
}
impl From<models::LoanAccount> for AccountWithDetails {
    fn from(value: models::LoanAccount) -> Self {
        Self::LoanAccount(value)
    }
}

/// An optionally paginated array of accounts
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Accounts {
    #[serde(rename = "page")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<models::PageMetadata>,

    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<models::PageMetadataLinks>,

    /// An array of accounts with entity types dependent on the account type (deposit, investment, loan, line of credit, annuity, insurance, commercial, or digital wallet)
    #[serde(rename = "accounts")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<models::AccountWithDetails>>,
}

impl Accounts {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Accounts {
        Accounts {
            page: None,
            links: None,
            accounts: None,
        }
    }
}

/// Converts the Accounts value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Accounts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping page in query parameter serialization

            // Skipping links in query parameter serialization

            // Skipping accounts in query parameter serialization

        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a Accounts value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Accounts {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub page: Vec<models::PageMetadata>,
            pub links: Vec<models::PageMetadataLinks>,
            pub accounts: Vec<Vec<models::AccountWithDetails>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Accounts".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "page" => intermediate_rep.page.push(
                        <models::PageMetadata as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "links" => intermediate_rep.links.push(
                        <models::PageMetadataLinks as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "accounts" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Accounts"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Accounts".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Accounts {
            page: intermediate_rep.page.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            accounts: intermediate_rep.accounts.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Accounts> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Accounts>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Accounts>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Accounts - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Accounts> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Accounts as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Accounts - {err}"#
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
            AdvanceType::DirectDepositCashAdvance => write!(f, "DIRECT_DEPOSIT_CASH_ADVANCE"),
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

    /// Long-term persistent identity of the account, though not an account number. This identity must be unique to the owning institution
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    #[serde(rename = "error")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<models::Error1>,

    /// Account type
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "accountType")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,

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

    /// Unique ID of the marketed product for this account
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

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "accountOpenDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_open_date: Option<chrono::naive::NaiveDate>,

    /// Account closing date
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
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Long-term persistent identity of the parent account. This is used to group accounts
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

    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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

    /// MICR Number
    #[serde(rename = "micrNumber")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub micr_number: Option<String>,

    /// Date that last transaction occurred on account
    #[serde(rename = "lastActivityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity_date: Option<chrono::naive::NaiveDate>,

    /// Long-term persistent identity of rewards program associated with this account
    #[serde(rename = "rewardProgramId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_program_id: Option<String>,

    /// Default is false. If present and true, a call to retrieve transactions will not return any further details about this account. This is an optimization that allows an FDX API server to return transactions and account details in a single call
    #[serde(rename = "transactionsIncluded")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions_included: Option<bool>,

    #[serde(rename = "domicile")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domicile: Option<models::DomicileEntity>,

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

    /// Date the payout ends
    #[serde(rename = "payoutStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_start_date: Option<chrono::naive::NaiveDate>,

    /// Date the payout ends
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

lazy_static::lazy_static! {
    static ref RE_ANNUITYACCOUNT_BANK_INSTITUTION_ID: regex::Regex = regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_ANNUITYACCOUNT_BANK_TRANSIT_ID: regex::Regex = regex::Regex::new(r"^[0-9]{5}$").unwrap();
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
            // Skipping accountCategory in query parameter serialization
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            // Skipping error in query parameter serialization
            self.account_type.as_ref().map(|account_type| {
                ["accountType".to_string(), account_type.to_string()].join(",")
            }),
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
            // Skipping status in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            // Skipping accountOpenDate in query parameter serialization

            // Skipping accountCloseDate in query parameter serialization

            // Skipping currency in query parameter serialization

            // Skipping fiAttributes in query parameter serialization
            self.parent_account_id.as_ref().map(|parent_account_id| {
                ["parentAccountId".to_string(), parent_account_id.to_string()].join(",")
            }),
            self.line_of_business.as_ref().map(|line_of_business| {
                ["lineOfBusiness".to_string(), line_of_business.to_string()].join(",")
            }),
            // Skipping lineOfBusinessType in query parameter serialization
            self.routing_transit_number
                .as_ref()
                .map(|routing_transit_number| {
                    [
                        "routingTransitNumber".to_string(),
                        routing_transit_number.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping balanceType in query parameter serialization

            // Skipping contact in query parameter serialization
            self.interest_rate.as_ref().map(|interest_rate| {
                ["interestRate".to_string(), interest_rate.to_string()].join(",")
            }),
            // Skipping interestRateType in query parameter serialization

            // Skipping interestRateAsOf in query parameter serialization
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
            // Skipping billPayStatus in query parameter serialization
            self.micr_number
                .as_ref()
                .map(|micr_number| ["micrNumber".to_string(), micr_number.to_string()].join(",")),
            // Skipping lastActivityDate in query parameter serialization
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
            // Skipping domicile in query parameter serialization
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
            // Skipping earnedInterest in query parameter serialization

            // Skipping payoutType in query parameter serialization

            // Skipping policyProductType in query parameter serialization
            self.payout_amount.as_ref().map(|payout_amount| {
                ["payoutAmount".to_string(), payout_amount.to_string()].join(",")
            }),
            // Skipping payoutMode in query parameter serialization

            // Skipping payoutStartDate in query parameter serialization

            // Skipping payoutEndDate in query parameter serialization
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
            // Skipping periodCertainType in query parameter serialization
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
            pub error: Vec<models::Error1>,
            pub account_type: Vec<String>,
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
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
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
            pub domicile: Vec<models::DomicileEntity>,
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

        // Parse into intermediate representation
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
                        <models::Error1 as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountType" => intermediate_rep.account_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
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
                        <models::DomicileEntity as std::str::FromStr>::from_str(val)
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

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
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

// Methods for converting between header::IntoHeaderValue<AnnuityAccount> and HeaderValue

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

/// The possible values for type of asset transfer
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AssetTransferType {
    #[serde(rename = "CA_ATON")]
    CaAton,
    #[serde(rename = "US_ACATS")]
    UsAcats,
    #[serde(rename = "US_DTC")]
    UsDtc,
}

impl validator::Validate for AssetTransferType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for AssetTransferType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AssetTransferType::CaAton => write!(f, "CA_ATON"),
            AssetTransferType::UsAcats => write!(f, "US_ACATS"),
            AssetTransferType::UsDtc => write!(f, "US_DTC"),
        }
    }
}

impl std::str::FromStr for AssetTransferType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CA_ATON" => std::result::Result::Ok(AssetTransferType::CaAton),
            "US_ACATS" => std::result::Result::Ok(AssetTransferType::UsAcats),
            "US_DTC" => std::result::Result::Ok(AssetTransferType::UsDtc),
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
            // Skipping type in query parameter serialization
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

        // Parse into intermediate representation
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

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(BalanceTransferOrCashAdvance {
            r_type: intermediate_rep.r_type.into_iter().next(),
            apr: intermediate_rep.apr.into_iter().next(),
            fee: intermediate_rep.fee.into_iter().next(),
            fee_percentage: intermediate_rep.fee_percentage.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<BalanceTransferOrCashAdvance> and HeaderValue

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

impl std::str::FromStr for BalanceType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ASSET" => std::result::Result::Ok(BalanceType::Asset),
            "LIABILITY" => std::result::Result::Ok(BalanceType::Liability),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Statements of payments due for an account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Bills {
    /// Total payment due or next payment due as it appears on the account statement. Monthly payment due for loans. May be the same amount as the `statementBalance`
    #[serde(rename = "totalPaymentDue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_payment_due: Option<f64>,

    /// The minimum amount which is due on the account statement
    #[serde(rename = "minimumPaymentDue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_payment_due: Option<f64>,

    /// Maturity date
    #[serde(rename = "dueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<chrono::naive::NaiveDate>,

    /// Whether the user's bill is paid automatically as indicated on the statement
    #[serde(rename = "autoPayEnabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_pay_enabled: Option<bool>,

    /// The amount of money the user has set to autopay this bill as indicated on the statement
    #[serde(rename = "autoPayAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_pay_amount: Option<f64>,

    /// The date the statement was issued
    #[serde(rename = "autoPayDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_pay_date: Option<chrono::naive::NaiveDate>,

    /// The amount that the user should have already paid as it appears on the statement. The value is negative if the user owes money
    #[serde(rename = "pastDueAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub past_due_amount: Option<f64>,

    /// The amount of the most recent payment as indicated on the statement
    #[serde(rename = "lastPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_amount: Option<f64>,

    /// The date the statement was issued
    #[serde(rename = "lastPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::naive::NaiveDate>,

    /// The amount of the last statement. The value is negative if the user owes money
    #[serde(rename = "statementBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_balance: Option<f64>,

    /// The date the statement was issued
    #[serde(rename = "statementDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_date: Option<chrono::naive::NaiveDate>,
}

impl Bills {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Bills {
        Bills {
            total_payment_due: None,
            minimum_payment_due: None,
            due_date: None,
            auto_pay_enabled: None,
            auto_pay_amount: None,
            auto_pay_date: None,
            past_due_amount: None,
            last_payment_amount: None,
            last_payment_date: None,
            statement_balance: None,
            statement_date: None,
        }
    }
}

/// Converts the Bills value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Bills {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.total_payment_due.as_ref().map(|total_payment_due| {
                ["totalPaymentDue".to_string(), total_payment_due.to_string()].join(",")
            }),
            self.minimum_payment_due
                .as_ref()
                .map(|minimum_payment_due| {
                    [
                        "minimumPaymentDue".to_string(),
                        minimum_payment_due.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping dueDate in query parameter serialization
            self.auto_pay_enabled.as_ref().map(|auto_pay_enabled| {
                ["autoPayEnabled".to_string(), auto_pay_enabled.to_string()].join(",")
            }),
            self.auto_pay_amount.as_ref().map(|auto_pay_amount| {
                ["autoPayAmount".to_string(), auto_pay_amount.to_string()].join(",")
            }),
            // Skipping autoPayDate in query parameter serialization
            self.past_due_amount.as_ref().map(|past_due_amount| {
                ["pastDueAmount".to_string(), past_due_amount.to_string()].join(",")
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
            // Skipping lastPaymentDate in query parameter serialization
            self.statement_balance.as_ref().map(|statement_balance| {
                [
                    "statementBalance".to_string(),
                    statement_balance.to_string(),
                ]
                .join(",")
            }),
            // Skipping statementDate in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a Bills value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Bills {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub total_payment_due: Vec<f64>,
            pub minimum_payment_due: Vec<f64>,
            pub due_date: Vec<chrono::naive::NaiveDate>,
            pub auto_pay_enabled: Vec<bool>,
            pub auto_pay_amount: Vec<f64>,
            pub auto_pay_date: Vec<chrono::naive::NaiveDate>,
            pub past_due_amount: Vec<f64>,
            pub last_payment_amount: Vec<f64>,
            pub last_payment_date: Vec<chrono::naive::NaiveDate>,
            pub statement_balance: Vec<f64>,
            pub statement_date: Vec<chrono::naive::NaiveDate>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Bills".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "totalPaymentDue" => intermediate_rep.total_payment_due.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "minimumPaymentDue" => intermediate_rep.minimum_payment_due.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "dueDate" => intermediate_rep.due_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "autoPayEnabled" => intermediate_rep.auto_pay_enabled.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "autoPayAmount" => intermediate_rep.auto_pay_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "autoPayDate" => intermediate_rep.auto_pay_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "pastDueAmount" => intermediate_rep.past_due_amount.push(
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
                    "statementBalance" => intermediate_rep.statement_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "statementDate" => intermediate_rep.statement_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Bills".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Bills {
            total_payment_due: intermediate_rep.total_payment_due.into_iter().next(),
            minimum_payment_due: intermediate_rep.minimum_payment_due.into_iter().next(),
            due_date: intermediate_rep.due_date.into_iter().next(),
            auto_pay_enabled: intermediate_rep.auto_pay_enabled.into_iter().next(),
            auto_pay_amount: intermediate_rep.auto_pay_amount.into_iter().next(),
            auto_pay_date: intermediate_rep.auto_pay_date.into_iter().next(),
            past_due_amount: intermediate_rep.past_due_amount.into_iter().next(),
            last_payment_amount: intermediate_rep.last_payment_amount.into_iter().next(),
            last_payment_date: intermediate_rep.last_payment_date.into_iter().next(),
            statement_balance: intermediate_rep.statement_balance.into_iter().next(),
            statement_date: intermediate_rep.statement_date.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Bills> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Bills>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Bills>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Bills - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Bills> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => match <Bills as std::str::FromStr>::from_str(value) {
                std::result::Result::Ok(value) => {
                    std::result::Result::Ok(header::IntoHeaderValue(value))
                }
                std::result::Result::Err(err) => std::result::Result::Err(format!(
                    r#"Unable to convert header value '{value}' into Bills - {err}"#
                )),
            },
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Name when payee is a merchant, typically a business from which goods or services are rendered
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

        // Parse into intermediate representation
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

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(BusinessName {
            name1: intermediate_rep.name1.into_iter().next(),
            name2: intermediate_rep.name2.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<BusinessName> and HeaderValue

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

        // Parse into intermediate representation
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

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(CardArt {
            label: intermediate_rep.label.into_iter().next(),
            image_uri: intermediate_rep.image_uri.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<CardArt> and HeaderValue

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
            // Skipping commercialCode in query parameter serialization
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

        // Parse into intermediate representation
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

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(CommercialBalance {
            commercial_code: intermediate_rep.commercial_code.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            memo: intermediate_rep.memo.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<CommercialBalance> and HeaderValue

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
            // Skipping type in query parameter serialization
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

        // Parse into intermediate representation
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

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(CommercialCode {
            r_type: intermediate_rep.r_type.into_iter().next(),
            code: intermediate_rep.code.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<CommercialCode> and HeaderValue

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

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<CommercialCode> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <CommercialCode as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into CommercialCode - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Interest compounding Period
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum CompoundingPeriod {
    #[serde(rename = "ANNUALLY")]
    Annually,
    #[serde(rename = "BIWEEKLY")]
    Biweekly,
    #[serde(rename = "DAILY")]
    Daily,
    #[serde(rename = "MONTHLY")]
    Monthly,
    #[serde(rename = "SEMIANNUALLY")]
    Semiannually,
    #[serde(rename = "SEMIMONTHLY")]
    Semimonthly,
    #[serde(rename = "WEEKLY")]
    Weekly,
}

impl validator::Validate for CompoundingPeriod {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for CompoundingPeriod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            CompoundingPeriod::Annually => write!(f, "ANNUALLY"),
            CompoundingPeriod::Biweekly => write!(f, "BIWEEKLY"),
            CompoundingPeriod::Daily => write!(f, "DAILY"),
            CompoundingPeriod::Monthly => write!(f, "MONTHLY"),
            CompoundingPeriod::Semiannually => write!(f, "SEMIANNUALLY"),
            CompoundingPeriod::Semimonthly => write!(f, "SEMIMONTHLY"),
            CompoundingPeriod::Weekly => write!(f, "WEEKLY"),
        }
    }
}

impl std::str::FromStr for CompoundingPeriod {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUALLY" => std::result::Result::Ok(CompoundingPeriod::Annually),
            "BIWEEKLY" => std::result::Result::Ok(CompoundingPeriod::Biweekly),
            "DAILY" => std::result::Result::Ok(CompoundingPeriod::Daily),
            "MONTHLY" => std::result::Result::Ok(CompoundingPeriod::Monthly),
            "SEMIANNUALLY" => std::result::Result::Ok(CompoundingPeriod::Semiannually),
            "SEMIMONTHLY" => std::result::Result::Ok(CompoundingPeriod::Semimonthly),
            "WEEKLY" => std::result::Result::Ok(CompoundingPeriod::Weekly),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Contribution information to an investment account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Contribution {
    /// Unique identifier of security
    #[serde(rename = "securityId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_id: Option<String>,

    /// CINS, CMC, CME, CUSIP, ISIN, ITSA, NASDAQ, SEDOL, SICC, VALOR, WKN
    #[serde(rename = "securityIdType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_id_type: Option<models::SecurityIdType>,

    /// Employer contribution match percentage
    #[serde(rename = "employerMatchPercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employer_match_percentage: Option<f64>,

    /// Employer contribution match amount
    #[serde(rename = "employerMatchAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employer_match_amount: Option<f64>,

    /// Employee pre-tax contribution amount
    #[serde(rename = "employeePreTaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_pre_tax_amount: Option<f64>,

    /// Employee pre-tax contribution percentage
    #[serde(rename = "employeePreTaxPercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_pre_tax_percentage: Option<f64>,

    /// Employee after tax contribution amount
    #[serde(rename = "employeeAfterTaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_after_tax_amount: Option<f64>,

    /// Employee after tax contribution percentage
    #[serde(rename = "employeeAfterTaxPercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_after_tax_percentage: Option<f64>,

    /// Employee Roth contribution amount
    #[serde(rename = "employeeRothTaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_roth_tax_amount: Option<f64>,

    /// Employee Roth contribution percentage
    #[serde(rename = "employeeRothTaxPercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_roth_tax_percentage: Option<f64>,

    /// Employee defer pre-tax contribution match amount
    #[serde(rename = "employeeDeferPreTaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_defer_pre_tax_amount: Option<f64>,

    /// Employee defer pre-tax contribution match percentage
    #[serde(rename = "employeeDeferPreTaxPercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_defer_pre_tax_percentage: Option<f64>,

    /// Employee total year to date contribution
    #[serde(rename = "employeeYearToDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_year_to_date: Option<f64>,

    /// Employer total year to date contribution
    #[serde(rename = "employerYearToDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employer_year_to_date: Option<f64>,

    /// Rollover contribution percentage
    #[serde(rename = "rolloverContributionPercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_contribution_percentage: Option<f64>,

    /// Rollover contribution Amount
    #[serde(rename = "rolloverContributionAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_contribution_amount: Option<f64>,

    /// If true, indicates that this is a catch up contribution
    #[serde(rename = "catchUpContribution")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catch_up_contribution: Option<bool>,
}

impl Contribution {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Contribution {
        Contribution {
            security_id: None,
            security_id_type: None,
            employer_match_percentage: None,
            employer_match_amount: None,
            employee_pre_tax_amount: None,
            employee_pre_tax_percentage: None,
            employee_after_tax_amount: None,
            employee_after_tax_percentage: None,
            employee_roth_tax_amount: None,
            employee_roth_tax_percentage: None,
            employee_defer_pre_tax_amount: None,
            employee_defer_pre_tax_percentage: None,
            employee_year_to_date: None,
            employer_year_to_date: None,
            rollover_contribution_percentage: None,
            rollover_contribution_amount: None,
            catch_up_contribution: None,
        }
    }
}

/// Converts the Contribution value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Contribution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.security_id
                .as_ref()
                .map(|security_id| ["securityId".to_string(), security_id.to_string()].join(",")),
            // Skipping securityIdType in query parameter serialization
            self.employer_match_percentage
                .as_ref()
                .map(|employer_match_percentage| {
                    [
                        "employerMatchPercentage".to_string(),
                        employer_match_percentage.to_string(),
                    ]
                    .join(",")
                }),
            self.employer_match_amount
                .as_ref()
                .map(|employer_match_amount| {
                    [
                        "employerMatchAmount".to_string(),
                        employer_match_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.employee_pre_tax_amount
                .as_ref()
                .map(|employee_pre_tax_amount| {
                    [
                        "employeePreTaxAmount".to_string(),
                        employee_pre_tax_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.employee_pre_tax_percentage
                .as_ref()
                .map(|employee_pre_tax_percentage| {
                    [
                        "employeePreTaxPercentage".to_string(),
                        employee_pre_tax_percentage.to_string(),
                    ]
                    .join(",")
                }),
            self.employee_after_tax_amount
                .as_ref()
                .map(|employee_after_tax_amount| {
                    [
                        "employeeAfterTaxAmount".to_string(),
                        employee_after_tax_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.employee_after_tax_percentage
                .as_ref()
                .map(|employee_after_tax_percentage| {
                    [
                        "employeeAfterTaxPercentage".to_string(),
                        employee_after_tax_percentage.to_string(),
                    ]
                    .join(",")
                }),
            self.employee_roth_tax_amount
                .as_ref()
                .map(|employee_roth_tax_amount| {
                    [
                        "employeeRothTaxAmount".to_string(),
                        employee_roth_tax_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.employee_roth_tax_percentage
                .as_ref()
                .map(|employee_roth_tax_percentage| {
                    [
                        "employeeRothTaxPercentage".to_string(),
                        employee_roth_tax_percentage.to_string(),
                    ]
                    .join(",")
                }),
            self.employee_defer_pre_tax_amount
                .as_ref()
                .map(|employee_defer_pre_tax_amount| {
                    [
                        "employeeDeferPreTaxAmount".to_string(),
                        employee_defer_pre_tax_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.employee_defer_pre_tax_percentage.as_ref().map(
                |employee_defer_pre_tax_percentage| {
                    [
                        "employeeDeferPreTaxPercentage".to_string(),
                        employee_defer_pre_tax_percentage.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.employee_year_to_date
                .as_ref()
                .map(|employee_year_to_date| {
                    [
                        "employeeYearToDate".to_string(),
                        employee_year_to_date.to_string(),
                    ]
                    .join(",")
                }),
            self.employer_year_to_date
                .as_ref()
                .map(|employer_year_to_date| {
                    [
                        "employerYearToDate".to_string(),
                        employer_year_to_date.to_string(),
                    ]
                    .join(",")
                }),
            self.rollover_contribution_percentage.as_ref().map(
                |rollover_contribution_percentage| {
                    [
                        "rolloverContributionPercentage".to_string(),
                        rollover_contribution_percentage.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.rollover_contribution_amount
                .as_ref()
                .map(|rollover_contribution_amount| {
                    [
                        "rolloverContributionAmount".to_string(),
                        rollover_contribution_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.catch_up_contribution
                .as_ref()
                .map(|catch_up_contribution| {
                    [
                        "catchUpContribution".to_string(),
                        catch_up_contribution.to_string(),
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

/// Converts Query Parameters representation (style=form, explode=false) to a Contribution value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Contribution {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub security_id: Vec<String>,
            pub security_id_type: Vec<models::SecurityIdType>,
            pub employer_match_percentage: Vec<f64>,
            pub employer_match_amount: Vec<f64>,
            pub employee_pre_tax_amount: Vec<f64>,
            pub employee_pre_tax_percentage: Vec<f64>,
            pub employee_after_tax_amount: Vec<f64>,
            pub employee_after_tax_percentage: Vec<f64>,
            pub employee_roth_tax_amount: Vec<f64>,
            pub employee_roth_tax_percentage: Vec<f64>,
            pub employee_defer_pre_tax_amount: Vec<f64>,
            pub employee_defer_pre_tax_percentage: Vec<f64>,
            pub employee_year_to_date: Vec<f64>,
            pub employer_year_to_date: Vec<f64>,
            pub rollover_contribution_percentage: Vec<f64>,
            pub rollover_contribution_amount: Vec<f64>,
            pub catch_up_contribution: Vec<bool>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Contribution".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "securityId" => intermediate_rep.security_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "securityIdType" => intermediate_rep.security_id_type.push(
                        <models::SecurityIdType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "employerMatchPercentage" => intermediate_rep.employer_match_percentage.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "employerMatchAmount" => intermediate_rep.employer_match_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "employeePreTaxAmount" => intermediate_rep.employee_pre_tax_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "employeePreTaxPercentage" => {
                        intermediate_rep.employee_pre_tax_percentage.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "employeeAfterTaxAmount" => intermediate_rep.employee_after_tax_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "employeeAfterTaxPercentage" => {
                        intermediate_rep.employee_after_tax_percentage.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "employeeRothTaxAmount" => intermediate_rep.employee_roth_tax_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "employeeRothTaxPercentage" => {
                        intermediate_rep.employee_roth_tax_percentage.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "employeeDeferPreTaxAmount" => {
                        intermediate_rep.employee_defer_pre_tax_amount.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "employeeDeferPreTaxPercentage" => {
                        intermediate_rep.employee_defer_pre_tax_percentage.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "employeeYearToDate" => intermediate_rep.employee_year_to_date.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "employerYearToDate" => intermediate_rep.employer_year_to_date.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "rolloverContributionPercentage" => {
                        intermediate_rep.rollover_contribution_percentage.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "rolloverContributionAmount" => {
                        intermediate_rep.rollover_contribution_amount.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "catchUpContribution" => intermediate_rep.catch_up_contribution.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Contribution".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Contribution {
            security_id: intermediate_rep.security_id.into_iter().next(),
            security_id_type: intermediate_rep.security_id_type.into_iter().next(),
            employer_match_percentage: intermediate_rep
                .employer_match_percentage
                .into_iter()
                .next(),
            employer_match_amount: intermediate_rep.employer_match_amount.into_iter().next(),
            employee_pre_tax_amount: intermediate_rep.employee_pre_tax_amount.into_iter().next(),
            employee_pre_tax_percentage: intermediate_rep
                .employee_pre_tax_percentage
                .into_iter()
                .next(),
            employee_after_tax_amount: intermediate_rep
                .employee_after_tax_amount
                .into_iter()
                .next(),
            employee_after_tax_percentage: intermediate_rep
                .employee_after_tax_percentage
                .into_iter()
                .next(),
            employee_roth_tax_amount: intermediate_rep.employee_roth_tax_amount.into_iter().next(),
            employee_roth_tax_percentage: intermediate_rep
                .employee_roth_tax_percentage
                .into_iter()
                .next(),
            employee_defer_pre_tax_amount: intermediate_rep
                .employee_defer_pre_tax_amount
                .into_iter()
                .next(),
            employee_defer_pre_tax_percentage: intermediate_rep
                .employee_defer_pre_tax_percentage
                .into_iter()
                .next(),
            employee_year_to_date: intermediate_rep.employee_year_to_date.into_iter().next(),
            employer_year_to_date: intermediate_rep.employer_year_to_date.into_iter().next(),
            rollover_contribution_percentage: intermediate_rep
                .rollover_contribution_percentage
                .into_iter()
                .next(),
            rollover_contribution_amount: intermediate_rep
                .rollover_contribution_amount
                .into_iter()
                .next(),
            catch_up_contribution: intermediate_rep.catch_up_contribution.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Contribution> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Contribution>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Contribution>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Contribution - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Contribution> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Contribution as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Contribution - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The frequency of a bond's coupon maturity
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum CouponMatureFrequency {
    #[serde(rename = "ANNUAL")]
    Annual,
    #[serde(rename = "MONTHLY")]
    Monthly,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "QUARTERLY")]
    Quarterly,
    #[serde(rename = "SEMIANNUAL")]
    Semiannual,
}

impl validator::Validate for CouponMatureFrequency {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for CouponMatureFrequency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            CouponMatureFrequency::Annual => write!(f, "ANNUAL"),
            CouponMatureFrequency::Monthly => write!(f, "MONTHLY"),
            CouponMatureFrequency::Other => write!(f, "OTHER"),
            CouponMatureFrequency::Quarterly => write!(f, "QUARTERLY"),
            CouponMatureFrequency::Semiannual => write!(f, "SEMIANNUAL"),
        }
    }
}

impl std::str::FromStr for CouponMatureFrequency {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUAL" => std::result::Result::Ok(CouponMatureFrequency::Annual),
            "MONTHLY" => std::result::Result::Ok(CouponMatureFrequency::Monthly),
            "OTHER" => std::result::Result::Ok(CouponMatureFrequency::Other),
            "QUARTERLY" => std::result::Result::Ok(CouponMatureFrequency::Quarterly),
            "SEMIANNUAL" => std::result::Result::Ok(CouponMatureFrequency::Semiannual),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Represents an international currency
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Currency {
    /// Currency rate between original and converted currency
    #[serde(rename = "currencyRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_rate: Option<f64>,

    /// ISO 4217 currency code
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "currencyCode")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,

    /// Original ISO 4217 currency code
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "originalCurrencyCode")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_currency_code: Option<String>,
}

impl Currency {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Currency {
        Currency {
            currency_rate: None,
            currency_code: None,
            original_currency_code: None,
        }
    }
}

/// Converts the Currency value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Currency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.currency_rate.as_ref().map(|currency_rate| {
                ["currencyRate".to_string(), currency_rate.to_string()].join(",")
            }),
            self.currency_code.as_ref().map(|currency_code| {
                ["currencyCode".to_string(), currency_code.to_string()].join(",")
            }),
            self.original_currency_code
                .as_ref()
                .map(|original_currency_code| {
                    [
                        "originalCurrencyCode".to_string(),
                        original_currency_code.to_string(),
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

/// Converts Query Parameters representation (style=form, explode=false) to a Currency value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Currency {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub currency_rate: Vec<f64>,
            pub currency_code: Vec<String>,
            pub original_currency_code: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Currency".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "currencyRate" => intermediate_rep.currency_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currencyCode" => intermediate_rep.currency_code.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "originalCurrencyCode" => intermediate_rep.original_currency_code.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Currency".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Currency {
            currency_rate: intermediate_rep.currency_rate.into_iter().next(),
            currency_code: intermediate_rep.currency_code.into_iter().next(),
            original_currency_code: intermediate_rep.original_currency_code.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Currency> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Currency>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Currency>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Currency - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Currency> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Currency as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Currency - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The posting type of a transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DebitCreditMemo {
    #[serde(rename = "CREDIT")]
    Credit,
    #[serde(rename = "DEBIT")]
    Debit,
    #[serde(rename = "MEMO")]
    Memo,
}

impl validator::Validate for DebitCreditMemo {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for DebitCreditMemo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DebitCreditMemo::Credit => write!(f, "CREDIT"),
            DebitCreditMemo::Debit => write!(f, "DEBIT"),
            DebitCreditMemo::Memo => write!(f, "MEMO"),
        }
    }
}

impl std::str::FromStr for DebitCreditMemo {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CREDIT" => std::result::Result::Ok(DebitCreditMemo::Credit),
            "DEBIT" => std::result::Result::Ok(DebitCreditMemo::Debit),
            "MEMO" => std::result::Result::Ok(DebitCreditMemo::Memo),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The classification of a debt instrument
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DebtClass {
    #[serde(rename = "CORPORATE")]
    Corporate,
    #[serde(rename = "MUNICIPAL")]
    Municipal,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "TREASURY")]
    Treasury,
}

impl validator::Validate for DebtClass {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for DebtClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DebtClass::Corporate => write!(f, "CORPORATE"),
            DebtClass::Municipal => write!(f, "MUNICIPAL"),
            DebtClass::Other => write!(f, "OTHER"),
            DebtClass::Treasury => write!(f, "TREASURY"),
        }
    }
}

impl std::str::FromStr for DebtClass {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CORPORATE" => std::result::Result::Ok(DebtClass::Corporate),
            "MUNICIPAL" => std::result::Result::Ok(DebtClass::Municipal),
            "OTHER" => std::result::Result::Ok(DebtClass::Other),
            "TREASURY" => std::result::Result::Ok(DebtClass::Treasury),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// An investment in a debt security
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct DebtSecurity {
    #[serde(rename = "securityCategory")]
    pub security_category: crate::types::Object,

    /// Par value amount
    #[serde(rename = "parValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub par_value: Option<f64>,

    /// Debt type. One of COUPON, ZERO
    #[serde(rename = "debtType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debt_type: Option<models::DebtType>,

    /// Classification of debt. One of TREASURY, MUNICIPAL, CORPORATE, OTHER
    #[serde(rename = "debtClass")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debt_class: Option<models::DebtClass>,

    /// Bond coupon rate for next closest call date
    #[serde(rename = "couponRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon_rate: Option<f64>,

    /// Maturity date for next coupon
    #[serde(rename = "couponDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon_date: Option<chrono::naive::NaiveDate>,

    /// When coupons mature. One of MONTHLY, QUARTERLY,  SEMIANNUAL, ANNUAL, OTHER
    #[serde(rename = "couponMatureFrequency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon_mature_frequency: Option<models::CouponMatureFrequency>,

    /// Bond call price
    #[serde(rename = "callPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_price: Option<f64>,

    /// Yield to next call
    #[serde(rename = "yieldToCall")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yield_to_call: Option<f64>,

    /// Next call date
    #[serde(rename = "callDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_date: Option<chrono::naive::NaiveDate>,

    /// Type of next call. One of CALL, PUT, PREFUND, MATURITY
    #[serde(rename = "callType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_type: Option<models::CallType>,

    /// Yield to maturity
    #[serde(rename = "yieldToMaturity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yield_to_maturity: Option<f64>,

    /// Bond maturity date
    #[serde(rename = "bondMaturityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bond_maturity_date: Option<chrono::naive::NaiveDate>,
}

impl DebtSecurity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(security_category: crate::types::Object) -> DebtSecurity {
        DebtSecurity {
            security_category,
            par_value: None,
            debt_type: None,
            debt_class: None,
            coupon_rate: None,
            coupon_date: None,
            coupon_mature_frequency: None,
            call_price: None,
            yield_to_call: None,
            call_date: None,
            call_type: None,
            yield_to_maturity: None,
            bond_maturity_date: None,
        }
    }
}

/// Converts the DebtSecurity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for DebtSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping securityCategory in query parameter serialization
            self.par_value
                .as_ref()
                .map(|par_value| ["parValue".to_string(), par_value.to_string()].join(",")),
            // Skipping debtType in query parameter serialization

            // Skipping debtClass in query parameter serialization
            self.coupon_rate
                .as_ref()
                .map(|coupon_rate| ["couponRate".to_string(), coupon_rate.to_string()].join(",")),
            // Skipping couponDate in query parameter serialization

            // Skipping couponMatureFrequency in query parameter serialization
            self.call_price
                .as_ref()
                .map(|call_price| ["callPrice".to_string(), call_price.to_string()].join(",")),
            self.yield_to_call.as_ref().map(|yield_to_call| {
                ["yieldToCall".to_string(), yield_to_call.to_string()].join(",")
            }),
            // Skipping callDate in query parameter serialization

            // Skipping callType in query parameter serialization
            self.yield_to_maturity.as_ref().map(|yield_to_maturity| {
                ["yieldToMaturity".to_string(), yield_to_maturity.to_string()].join(",")
            }),
            // Skipping bondMaturityDate in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a DebtSecurity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for DebtSecurity {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub security_category: Vec<crate::types::Object>,
            pub par_value: Vec<f64>,
            pub debt_type: Vec<models::DebtType>,
            pub debt_class: Vec<models::DebtClass>,
            pub coupon_rate: Vec<f64>,
            pub coupon_date: Vec<chrono::naive::NaiveDate>,
            pub coupon_mature_frequency: Vec<models::CouponMatureFrequency>,
            pub call_price: Vec<f64>,
            pub yield_to_call: Vec<f64>,
            pub call_date: Vec<chrono::naive::NaiveDate>,
            pub call_type: Vec<models::CallType>,
            pub yield_to_maturity: Vec<f64>,
            pub bond_maturity_date: Vec<chrono::naive::NaiveDate>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing DebtSecurity".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "securityCategory" => intermediate_rep.security_category.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "parValue" => intermediate_rep.par_value.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "debtType" => intermediate_rep.debt_type.push(
                        <models::DebtType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "debtClass" => intermediate_rep.debt_class.push(
                        <models::DebtClass as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "couponRate" => intermediate_rep.coupon_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "couponDate" => intermediate_rep.coupon_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "couponMatureFrequency" => intermediate_rep.coupon_mature_frequency.push(
                        <models::CouponMatureFrequency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "callPrice" => intermediate_rep.call_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "yieldToCall" => intermediate_rep.yield_to_call.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "callDate" => intermediate_rep.call_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "callType" => intermediate_rep.call_type.push(
                        <models::CallType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "yieldToMaturity" => intermediate_rep.yield_to_maturity.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "bondMaturityDate" => intermediate_rep.bond_maturity_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing DebtSecurity".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(DebtSecurity {
            security_category: intermediate_rep
                .security_category
                .into_iter()
                .next()
                .ok_or_else(|| "securityCategory missing in DebtSecurity".to_string())?,
            par_value: intermediate_rep.par_value.into_iter().next(),
            debt_type: intermediate_rep.debt_type.into_iter().next(),
            debt_class: intermediate_rep.debt_class.into_iter().next(),
            coupon_rate: intermediate_rep.coupon_rate.into_iter().next(),
            coupon_date: intermediate_rep.coupon_date.into_iter().next(),
            coupon_mature_frequency: intermediate_rep.coupon_mature_frequency.into_iter().next(),
            call_price: intermediate_rep.call_price.into_iter().next(),
            yield_to_call: intermediate_rep.yield_to_call.into_iter().next(),
            call_date: intermediate_rep.call_date.into_iter().next(),
            call_type: intermediate_rep.call_type.into_iter().next(),
            yield_to_maturity: intermediate_rep.yield_to_maturity.into_iter().next(),
            bond_maturity_date: intermediate_rep.bond_maturity_date.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<DebtSecurity> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<DebtSecurity>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<DebtSecurity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for DebtSecurity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<DebtSecurity> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <DebtSecurity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into DebtSecurity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of a debt instrument
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DebtType {
    #[serde(rename = "COUPON")]
    Coupon,
    #[serde(rename = "ZERO")]
    Zero,
}

impl validator::Validate for DebtType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for DebtType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DebtType::Coupon => write!(f, "COUPON"),
            DebtType::Zero => write!(f, "ZERO"),
        }
    }
}

impl std::str::FromStr for DebtType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "COUPON" => std::result::Result::Ok(DebtType::Coupon),
            "ZERO" => std::result::Result::Ok(DebtType::Zero),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// A delivery address and its location type
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct DeliveryAddress {
    /// Address line 1
    #[serde(rename = "line1")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line1: Option<String>,

    /// Address line 2
    #[serde(rename = "line2")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,

    /// Address line 3
    #[serde(rename = "line3")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line3: Option<String>,

    /// City
    #[serde(rename = "city")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,

    /// State, Province, Territory, Canton or Prefecture. From [Universal Postal Union](https://www.upu.int/en/Postal-Solutions/Programmes-Services/Addressing-Solutions#addressing-s42-standard) as of 2-26-2020, [S42 International Address Standards](https://www.upu.int/UPU/media/upu/documents/PostCode/S42_International-Addressing-Standards.pdf). For U.S. addresses can be 2-character code from '#/components/schemas/StateCode'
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
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "country")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,

    /// Type of address location. One of BUSINESS, DELIVERY, HOME, MAILING
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "type")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<String>,

    /// Whether this is the primary and first address to use for contact
    #[serde(rename = "primary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
}

impl DeliveryAddress {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> DeliveryAddress {
        DeliveryAddress {
            line1: None,
            line2: None,
            line3: None,
            city: None,
            region: None,
            postal_code: None,
            country: None,
            r_type: None,
            primary: None,
        }
    }
}

/// Converts the DeliveryAddress value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for DeliveryAddress {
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
            self.country
                .as_ref()
                .map(|country| ["country".to_string(), country.to_string()].join(",")),
            self.r_type
                .as_ref()
                .map(|r_type| ["type".to_string(), r_type.to_string()].join(",")),
            self.primary
                .as_ref()
                .map(|primary| ["primary".to_string(), primary.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a DeliveryAddress value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for DeliveryAddress {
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
            pub country: Vec<String>,
            pub r_type: Vec<String>,
            pub primary: Vec<bool>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing DeliveryAddress".to_string(),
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
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "primary" => intermediate_rep.primary.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing DeliveryAddress".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(DeliveryAddress {
            line1: intermediate_rep.line1.into_iter().next(),
            line2: intermediate_rep.line2.into_iter().next(),
            line3: intermediate_rep.line3.into_iter().next(),
            city: intermediate_rep.city.into_iter().next(),
            region: intermediate_rep.region.into_iter().next(),
            postal_code: intermediate_rep.postal_code.into_iter().next(),
            country: intermediate_rep.country.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            primary: intermediate_rep.primary.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<DeliveryAddress> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<DeliveryAddress>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<DeliveryAddress>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for DeliveryAddress - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<DeliveryAddress> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <DeliveryAddress as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into DeliveryAddress - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Address of the payee who received the payment
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct DeliveryAddress1 {
    /// Address line 1
    #[serde(rename = "line1")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line1: Option<String>,

    /// Address line 2
    #[serde(rename = "line2")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,

    /// Address line 3
    #[serde(rename = "line3")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line3: Option<String>,

    /// City
    #[serde(rename = "city")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,

    /// State, Province, Territory, Canton or Prefecture. From [Universal Postal Union](https://www.upu.int/en/Postal-Solutions/Programmes-Services/Addressing-Solutions#addressing-s42-standard) as of 2-26-2020, [S42 International Address Standards](https://www.upu.int/UPU/media/upu/documents/PostCode/S42_International-Addressing-Standards.pdf). For U.S. addresses can be 2-character code from '#/components/schemas/StateCode'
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
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "country")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,

    /// Type of address location. One of BUSINESS, DELIVERY, HOME, MAILING
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "type")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<String>,

    /// Whether this is the primary and first address to use for contact
    #[serde(rename = "primary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
}

impl DeliveryAddress1 {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> DeliveryAddress1 {
        DeliveryAddress1 {
            line1: None,
            line2: None,
            line3: None,
            city: None,
            region: None,
            postal_code: None,
            country: None,
            r_type: None,
            primary: None,
        }
    }
}

/// Converts the DeliveryAddress1 value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for DeliveryAddress1 {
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
            self.country
                .as_ref()
                .map(|country| ["country".to_string(), country.to_string()].join(",")),
            self.r_type
                .as_ref()
                .map(|r_type| ["type".to_string(), r_type.to_string()].join(",")),
            self.primary
                .as_ref()
                .map(|primary| ["primary".to_string(), primary.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a DeliveryAddress1 value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for DeliveryAddress1 {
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
            pub country: Vec<String>,
            pub r_type: Vec<String>,
            pub primary: Vec<bool>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing DeliveryAddress1".to_string(),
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
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "primary" => intermediate_rep.primary.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing DeliveryAddress1".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(DeliveryAddress1 {
            line1: intermediate_rep.line1.into_iter().next(),
            line2: intermediate_rep.line2.into_iter().next(),
            line3: intermediate_rep.line3.into_iter().next(),
            city: intermediate_rep.city.into_iter().next(),
            region: intermediate_rep.region.into_iter().next(),
            postal_code: intermediate_rep.postal_code.into_iter().next(),
            country: intermediate_rep.country.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            primary: intermediate_rep.primary.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<DeliveryAddress1> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<DeliveryAddress1>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<DeliveryAddress1>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for DeliveryAddress1 - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<DeliveryAddress1> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <DeliveryAddress1 as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into DeliveryAddress1 - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of a deposit transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DepositTransactionType {
    #[serde(rename = "ADJUSTMENT")]
    Adjustment,
    #[serde(rename = "ATMDEPOSIT")]
    Atmdeposit,
    #[serde(rename = "ATMWITHDRAWAL")]
    Atmwithdrawal,
    #[serde(rename = "BILLPAYMENT")]
    Billpayment,
    #[serde(rename = "CASHIERSCHECK")]
    Cashierscheck,
    #[serde(rename = "CHECK")]
    Check,
    #[serde(rename = "DEPOSIT")]
    Deposit,
    #[serde(rename = "DIRECTDEPOSIT")]
    Directdeposit,
    #[serde(rename = "DIVIDEND")]
    Dividend,
    #[serde(rename = "FEE")]
    Fee,
    #[serde(rename = "INTEREST")]
    Interest,
    #[serde(rename = "PERSONTOPERSON")]
    Persontoperson,
    #[serde(rename = "POSCREDIT")]
    Poscredit,
    #[serde(rename = "POSDEBIT")]
    Posdebit,
    #[serde(rename = "PREAUTHORIZEDDEPOSIT")]
    Preauthorizeddeposit,
    #[serde(rename = "PREAUTHORIZEDWITHDRAWAL")]
    Preauthorizedwithdrawal,
    #[serde(rename = "TRANSFER")]
    Transfer,
    #[serde(rename = "WITHDRAWAL")]
    Withdrawal,
}

impl validator::Validate for DepositTransactionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for DepositTransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DepositTransactionType::Adjustment => write!(f, "ADJUSTMENT"),
            DepositTransactionType::Atmdeposit => write!(f, "ATMDEPOSIT"),
            DepositTransactionType::Atmwithdrawal => write!(f, "ATMWITHDRAWAL"),
            DepositTransactionType::Billpayment => write!(f, "BILLPAYMENT"),
            DepositTransactionType::Cashierscheck => write!(f, "CASHIERSCHECK"),
            DepositTransactionType::Check => write!(f, "CHECK"),
            DepositTransactionType::Deposit => write!(f, "DEPOSIT"),
            DepositTransactionType::Directdeposit => write!(f, "DIRECTDEPOSIT"),
            DepositTransactionType::Dividend => write!(f, "DIVIDEND"),
            DepositTransactionType::Fee => write!(f, "FEE"),
            DepositTransactionType::Interest => write!(f, "INTEREST"),
            DepositTransactionType::Persontoperson => write!(f, "PERSONTOPERSON"),
            DepositTransactionType::Poscredit => write!(f, "POSCREDIT"),
            DepositTransactionType::Posdebit => write!(f, "POSDEBIT"),
            DepositTransactionType::Preauthorizeddeposit => write!(f, "PREAUTHORIZEDDEPOSIT"),
            DepositTransactionType::Preauthorizedwithdrawal => write!(f, "PREAUTHORIZEDWITHDRAWAL"),
            DepositTransactionType::Transfer => write!(f, "TRANSFER"),
            DepositTransactionType::Withdrawal => write!(f, "WITHDRAWAL"),
        }
    }
}

impl std::str::FromStr for DepositTransactionType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ADJUSTMENT" => std::result::Result::Ok(DepositTransactionType::Adjustment),
            "ATMDEPOSIT" => std::result::Result::Ok(DepositTransactionType::Atmdeposit),
            "ATMWITHDRAWAL" => std::result::Result::Ok(DepositTransactionType::Atmwithdrawal),
            "BILLPAYMENT" => std::result::Result::Ok(DepositTransactionType::Billpayment),
            "CASHIERSCHECK" => std::result::Result::Ok(DepositTransactionType::Cashierscheck),
            "CHECK" => std::result::Result::Ok(DepositTransactionType::Check),
            "DEPOSIT" => std::result::Result::Ok(DepositTransactionType::Deposit),
            "DIRECTDEPOSIT" => std::result::Result::Ok(DepositTransactionType::Directdeposit),
            "DIVIDEND" => std::result::Result::Ok(DepositTransactionType::Dividend),
            "FEE" => std::result::Result::Ok(DepositTransactionType::Fee),
            "INTEREST" => std::result::Result::Ok(DepositTransactionType::Interest),
            "PERSONTOPERSON" => std::result::Result::Ok(DepositTransactionType::Persontoperson),
            "POSCREDIT" => std::result::Result::Ok(DepositTransactionType::Poscredit),
            "POSDEBIT" => std::result::Result::Ok(DepositTransactionType::Posdebit),
            "PREAUTHORIZEDDEPOSIT" => {
                std::result::Result::Ok(DepositTransactionType::Preauthorizeddeposit)
            }
            "PREAUTHORIZEDWITHDRAWAL" => {
                std::result::Result::Ok(DepositTransactionType::Preauthorizedwithdrawal)
            }
            "TRANSFER" => std::result::Result::Ok(DepositTransactionType::Transfer),
            "WITHDRAWAL" => std::result::Result::Ok(DepositTransactionType::Withdrawal),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The type of a digital wallet transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DigitalWalletTransactionType {
    #[serde(rename = "ADJUSTMENT")]
    Adjustment,
    #[serde(rename = "BILL_PAYMENT")]
    BillPayment,
    #[serde(rename = "CREDIT")]
    Credit,
    #[serde(rename = "DEBIT")]
    Debit,
    #[serde(rename = "DEPOSIT")]
    Deposit,
    #[serde(rename = "DIRECT_DEPOSIT")]
    DirectDeposit,
    #[serde(rename = "DIVIDEND")]
    Dividend,
    #[serde(rename = "FEE")]
    Fee,
    #[serde(rename = "INTEREST")]
    Interest,
    #[serde(rename = "MERCHANT_PAYMENT")]
    MerchantPayment,
    #[serde(rename = "MERCHANT_REFUND")]
    MerchantRefund,
    #[serde(rename = "TRANSFER_IN")]
    TransferIn,
    #[serde(rename = "TRANSFER_OUT")]
    TransferOut,
    #[serde(rename = "WITHDRAWAL")]
    Withdrawal,
}

impl validator::Validate for DigitalWalletTransactionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for DigitalWalletTransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DigitalWalletTransactionType::Adjustment => write!(f, "ADJUSTMENT"),
            DigitalWalletTransactionType::BillPayment => write!(f, "BILL_PAYMENT"),
            DigitalWalletTransactionType::Credit => write!(f, "CREDIT"),
            DigitalWalletTransactionType::Debit => write!(f, "DEBIT"),
            DigitalWalletTransactionType::Deposit => write!(f, "DEPOSIT"),
            DigitalWalletTransactionType::DirectDeposit => write!(f, "DIRECT_DEPOSIT"),
            DigitalWalletTransactionType::Dividend => write!(f, "DIVIDEND"),
            DigitalWalletTransactionType::Fee => write!(f, "FEE"),
            DigitalWalletTransactionType::Interest => write!(f, "INTEREST"),
            DigitalWalletTransactionType::MerchantPayment => write!(f, "MERCHANT_PAYMENT"),
            DigitalWalletTransactionType::MerchantRefund => write!(f, "MERCHANT_REFUND"),
            DigitalWalletTransactionType::TransferIn => write!(f, "TRANSFER_IN"),
            DigitalWalletTransactionType::TransferOut => write!(f, "TRANSFER_OUT"),
            DigitalWalletTransactionType::Withdrawal => write!(f, "WITHDRAWAL"),
        }
    }
}

impl std::str::FromStr for DigitalWalletTransactionType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ADJUSTMENT" => std::result::Result::Ok(DigitalWalletTransactionType::Adjustment),
            "BILL_PAYMENT" => std::result::Result::Ok(DigitalWalletTransactionType::BillPayment),
            "CREDIT" => std::result::Result::Ok(DigitalWalletTransactionType::Credit),
            "DEBIT" => std::result::Result::Ok(DigitalWalletTransactionType::Debit),
            "DEPOSIT" => std::result::Result::Ok(DigitalWalletTransactionType::Deposit),
            "DIRECT_DEPOSIT" => {
                std::result::Result::Ok(DigitalWalletTransactionType::DirectDeposit)
            }
            "DIVIDEND" => std::result::Result::Ok(DigitalWalletTransactionType::Dividend),
            "FEE" => std::result::Result::Ok(DigitalWalletTransactionType::Fee),
            "INTEREST" => std::result::Result::Ok(DigitalWalletTransactionType::Interest),
            "MERCHANT_PAYMENT" => {
                std::result::Result::Ok(DigitalWalletTransactionType::MerchantPayment)
            }
            "MERCHANT_REFUND" => {
                std::result::Result::Ok(DigitalWalletTransactionType::MerchantRefund)
            }
            "TRANSFER_IN" => std::result::Result::Ok(DigitalWalletTransactionType::TransferIn),
            "TRANSFER_OUT" => std::result::Result::Ok(DigitalWalletTransactionType::TransferOut),
            "WITHDRAWAL" => std::result::Result::Ok(DigitalWalletTransactionType::Withdrawal),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Defines the status of a document
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DocumentStatus {
    #[serde(rename = "AVAILABLE")]
    Available,
    #[serde(rename = "PROCESSING")]
    Processing,
    #[serde(rename = "FAILED")]
    Failed,
}

impl validator::Validate for DocumentStatus {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for DocumentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DocumentStatus::Available => write!(f, "AVAILABLE"),
            DocumentStatus::Processing => write!(f, "PROCESSING"),
            DocumentStatus::Failed => write!(f, "FAILED"),
        }
    }
}

impl std::str::FromStr for DocumentStatus {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AVAILABLE" => std::result::Result::Ok(DocumentStatus::Available),
            "PROCESSING" => std::result::Result::Ok(DocumentStatus::Processing),
            "FAILED" => std::result::Result::Ok(DocumentStatus::Failed),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The country and region of the account's legal jurisdiction
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct DomicileEntity {
    /// Country sub-division; state or province or territory
    #[serde(rename = "region")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    /// ISO 3166 Country Code
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "country")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

impl DomicileEntity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> DomicileEntity {
        DomicileEntity {
            region: None,
            country: None,
        }
    }
}

/// Converts the DomicileEntity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for DomicileEntity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.region
                .as_ref()
                .map(|region| ["region".to_string(), region.to_string()].join(",")),
            self.country
                .as_ref()
                .map(|country| ["country".to_string(), country.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a DomicileEntity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for DomicileEntity {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub region: Vec<String>,
            pub country: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing DomicileEntity".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "region" => intermediate_rep.region.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "country" => intermediate_rep.country.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing DomicileEntity".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(DomicileEntity {
            region: intermediate_rep.region.into_iter().next(),
            country: intermediate_rep.country.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<DomicileEntity> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<DomicileEntity>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<DomicileEntity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for DomicileEntity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<DomicileEntity> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <DomicileEntity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into DomicileEntity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// An error entity which can be used at the API level for error responses or at the account level to indicate a problem specific to a particular account. See the error codes and descriptions defined in the latest FDX API Specification document, section 6.2 Errors
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Error {
    /// Error code defined by FDX API Specification or Data Provider indicating the error situation which has occurred
    #[serde(rename = "code")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,

    /// End user displayable information which might help the customer diagnose an error
    #[serde(rename = "message")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// Message used to debug the root cause of the error. Contents should not be used in consumer's business logic. Can change at any time and should only be used for consumer to communicate with the data provider about an issue. Provider can include an error GUID in message for their use.
    #[serde(rename = "debugMessage")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug_message: Option<String>,
}

impl Error {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Error {
        Error {
            code: None,
            message: None,
            debug_message: None,
        }
    }
}

/// Converts the Error value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.code
                .as_ref()
                .map(|code| ["code".to_string(), code.to_string()].join(",")),
            self.message
                .as_ref()
                .map(|message| ["message".to_string(), message.to_string()].join(",")),
            self.debug_message.as_ref().map(|debug_message| {
                ["debugMessage".to_string(), debug_message.to_string()].join(",")
            }),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a Error value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Error {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub code: Vec<String>,
            pub message: Vec<String>,
            pub debug_message: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Error".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "code" => intermediate_rep.code.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "message" => intermediate_rep.message.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "debugMessage" => intermediate_rep.debug_message.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Error".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Error {
            code: intermediate_rep.code.into_iter().next(),
            message: intermediate_rep.message.into_iter().next(),
            debug_message: intermediate_rep.debug_message.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Error> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Error>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Error>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Error - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Error> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => match <Error as std::str::FromStr>::from_str(value) {
                std::result::Result::Ok(value) => {
                    std::result::Result::Ok(header::IntoHeaderValue(value))
                }
                std::result::Result::Err(err) => std::result::Result::Err(format!(
                    r#"Unable to convert header value '{value}' into Error - {err}"#
                )),
            },
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Present if an error was encountered while retrieving this account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Error1 {
    /// Error code defined by FDX API Specification or Data Provider indicating the error situation which has occurred
    #[serde(rename = "code")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,

    /// End user displayable information which might help the customer diagnose an error
    #[serde(rename = "message")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    /// Message used to debug the root cause of the error. Contents should not be used in consumer's business logic. Can change at any time and should only be used for consumer to communicate with the data provider about an issue. Provider can include an error GUID in message for their use.
    #[serde(rename = "debugMessage")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug_message: Option<String>,
}

impl Error1 {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Error1 {
        Error1 {
            code: None,
            message: None,
            debug_message: None,
        }
    }
}

/// Converts the Error1 value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Error1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.code
                .as_ref()
                .map(|code| ["code".to_string(), code.to_string()].join(",")),
            self.message
                .as_ref()
                .map(|message| ["message".to_string(), message.to_string()].join(",")),
            self.debug_message.as_ref().map(|debug_message| {
                ["debugMessage".to_string(), debug_message.to_string()].join(",")
            }),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a Error1 value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Error1 {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub code: Vec<String>,
            pub message: Vec<String>,
            pub debug_message: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Error1".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "code" => intermediate_rep.code.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "message" => intermediate_rep.message.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "debugMessage" => intermediate_rep.debug_message.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Error1".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Error1 {
            code: intermediate_rep.code.into_iter().next(),
            message: intermediate_rep.message.into_iter().next(),
            debug_message: intermediate_rep.debug_message.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Error1> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Error1>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Error1>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Error1 - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Error1> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Error1 as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Error1 - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Financial Institution provider-specific attribute
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct FiAttributeEntity {
    /// Name of attribute
    #[serde(rename = "name")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// Value of attribute
    #[serde(rename = "value")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl FiAttributeEntity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> FiAttributeEntity {
        FiAttributeEntity {
            name: None,
            value: None,
        }
    }
}

/// Converts the FiAttributeEntity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for FiAttributeEntity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.name
                .as_ref()
                .map(|name| ["name".to_string(), name.to_string()].join(",")),
            self.value
                .as_ref()
                .map(|value| ["value".to_string(), value.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a FiAttributeEntity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for FiAttributeEntity {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub name: Vec<String>,
            pub value: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing FiAttributeEntity".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "name" => intermediate_rep.name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "value" => intermediate_rep.value.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing FiAttributeEntity".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(FiAttributeEntity {
            name: intermediate_rep.name.into_iter().next(),
            value: intermediate_rep.value.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<FiAttributeEntity> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<FiAttributeEntity>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<FiAttributeEntity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for FiAttributeEntity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<FiAttributeEntity> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <FiAttributeEntity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into FiAttributeEntity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Financial Institution-specific asset allocation
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct FiPortion {
    /// Financial Institution-specific asset class
    #[serde(rename = "assetClass")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_class: Option<String>,

    /// Percentage of asset class that falls under this asset
    #[serde(rename = "percent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<f64>,
}

impl FiPortion {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> FiPortion {
        FiPortion {
            asset_class: None,
            percent: None,
        }
    }
}

/// Converts the FiPortion value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for FiPortion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.asset_class
                .as_ref()
                .map(|asset_class| ["assetClass".to_string(), asset_class.to_string()].join(",")),
            self.percent
                .as_ref()
                .map(|percent| ["percent".to_string(), percent.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a FiPortion value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for FiPortion {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub asset_class: Vec<String>,
            pub percent: Vec<f64>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing FiPortion".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "assetClass" => intermediate_rep.asset_class.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "percent" => intermediate_rep.percent.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing FiPortion".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(FiPortion {
            asset_class: intermediate_rep.asset_class.into_iter().next(),
            percent: intermediate_rep.percent.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<FiPortion> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<FiPortion>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<FiPortion>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for FiPortion - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<FiPortion> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <FiPortion as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into FiPortion - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Accounts for customer's alternate funding sources from which FI can transfer funds to cover transactions if customer has overdraft protection from a consented account. In the order of which accounts will be attempted to transfer the coverage amount needed. Contains masked or truncated account number or nickname, account type and/or institution name for full clarity on an internal or external funding source
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct FundingSource {
    /// Long-term persistent identity of the funding source account, not an account number. This identity must be unique to the owning institution
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    /// Funding source account's masked or truncated account number or its nickname for display to the customer
    #[serde(rename = "accountNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_number_display: Option<String>,

    /// Type of the funding source account
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "accountType")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,

    /// The name of the institution holding the account
    #[serde(rename = "institutionName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub institution_name: Option<String>,
}

impl FundingSource {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> FundingSource {
        FundingSource {
            account_id: None,
            account_number_display: None,
            account_type: None,
            institution_name: None,
        }
    }
}

/// Converts the FundingSource value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for FundingSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            self.account_number_display
                .as_ref()
                .map(|account_number_display| {
                    [
                        "accountNumberDisplay".to_string(),
                        account_number_display.to_string(),
                    ]
                    .join(",")
                }),
            self.account_type.as_ref().map(|account_type| {
                ["accountType".to_string(), account_type.to_string()].join(",")
            }),
            self.institution_name.as_ref().map(|institution_name| {
                ["institutionName".to_string(), institution_name.to_string()].join(",")
            }),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a FundingSource value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for FundingSource {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_id: Vec<String>,
            pub account_number_display: Vec<String>,
            pub account_type: Vec<String>,
            pub institution_name: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing FundingSource".to_string(),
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
                    "accountNumberDisplay" => intermediate_rep.account_number_display.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountType" => intermediate_rep.account_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "institutionName" => intermediate_rep.institution_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing FundingSource".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(FundingSource {
            account_id: intermediate_rep.account_id.into_iter().next(),
            account_number_display: intermediate_rep.account_number_display.into_iter().next(),
            account_type: intermediate_rep.account_type.into_iter().next(),
            institution_name: intermediate_rep.institution_name.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<FundingSource> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<FundingSource>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<FundingSource>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for FundingSource - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<FundingSource> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <FundingSource as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into FundingSource - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Resource URL for retrieving next dataset
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct HateoasLink {
    /// URL to invoke the action on the resource
    #[serde(rename = "href")]
    #[validate(custom(function = "check_xss_string"))]
    pub href: String,

    /// HTTP Method to use for the request
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "action")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,

    /// Relation of this link to its containing entity, as defined by and with many example relation values at [IETF RFC5988](https://datatracker.ietf.org/doc/html/rfc5988)
    #[serde(rename = "rel")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,

    /// Content-types that can be used in the Accept header
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "types")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
}

impl HateoasLink {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(href: String) -> HateoasLink {
        HateoasLink {
            href,
            action: None,
            rel: None,
            types: None,
        }
    }
}

/// Converts the HateoasLink value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for HateoasLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            Some("href".to_string()),
            Some(self.href.to_string()),
            self.action
                .as_ref()
                .map(|action| ["action".to_string(), action.to_string()].join(",")),
            self.rel
                .as_ref()
                .map(|rel| ["rel".to_string(), rel.to_string()].join(",")),
            self.types.as_ref().map(|types| {
                [
                    "types".to_string(),
                    types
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

/// Converts Query Parameters representation (style=form, explode=false) to a HateoasLink value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for HateoasLink {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub href: Vec<String>,
            pub action: Vec<String>,
            pub rel: Vec<String>,
            pub types: Vec<Vec<String>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing HateoasLink".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "href" => intermediate_rep.href.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "action" => intermediate_rep.action.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "rel" => intermediate_rep.rel.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "types" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in HateoasLink"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing HateoasLink".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(HateoasLink {
            href: intermediate_rep
                .href
                .into_iter()
                .next()
                .ok_or_else(|| "href missing in HateoasLink".to_string())?,
            action: intermediate_rep.action.into_iter().next(),
            rel: intermediate_rep.rel.into_iter().next(),
            types: intermediate_rep.types.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<HateoasLink> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<HateoasLink>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<HateoasLink>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for HateoasLink - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<HateoasLink> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <HateoasLink as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into HateoasLink - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Resource URL for retrieving previous dataset
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct HateoasLink1 {
    /// URL to invoke the action on the resource
    #[serde(rename = "href")]
    #[validate(custom(function = "check_xss_string"))]
    pub href: String,

    /// HTTP Method to use for the request
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "action")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,

    /// Relation of this link to its containing entity, as defined by and with many example relation values at [IETF RFC5988](https://datatracker.ietf.org/doc/html/rfc5988)
    #[serde(rename = "rel")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,

    /// Content-types that can be used in the Accept header
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "types")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
}

impl HateoasLink1 {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(href: String) -> HateoasLink1 {
        HateoasLink1 {
            href,
            action: None,
            rel: None,
            types: None,
        }
    }
}

/// Converts the HateoasLink1 value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for HateoasLink1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            Some("href".to_string()),
            Some(self.href.to_string()),
            self.action
                .as_ref()
                .map(|action| ["action".to_string(), action.to_string()].join(",")),
            self.rel
                .as_ref()
                .map(|rel| ["rel".to_string(), rel.to_string()].join(",")),
            self.types.as_ref().map(|types| {
                [
                    "types".to_string(),
                    types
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

/// Converts Query Parameters representation (style=form, explode=false) to a HateoasLink1 value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for HateoasLink1 {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub href: Vec<String>,
            pub action: Vec<String>,
            pub rel: Vec<String>,
            pub types: Vec<Vec<String>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing HateoasLink1".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "href" => intermediate_rep.href.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "action" => intermediate_rep.action.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "rel" => intermediate_rep.rel.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "types" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in HateoasLink1"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing HateoasLink1".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(HateoasLink1 {
            href: intermediate_rep
                .href
                .into_iter()
                .next()
                .ok_or_else(|| "href missing in HateoasLink1".to_string())?,
            action: intermediate_rep.action.into_iter().next(),
            rel: intermediate_rep.rel.into_iter().next(),
            types: intermediate_rep.types.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<HateoasLink1> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<HateoasLink1>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<HateoasLink1>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for HateoasLink1 - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<HateoasLink1> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <HateoasLink1 as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into HateoasLink1 - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// REST application constraint (Hypermedia As The Engine Of Application State)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct HateoasLink2 {
    /// URL to invoke the action on the resource
    #[serde(rename = "href")]
    #[validate(custom(function = "check_xss_string"))]
    pub href: String,

    /// HTTP Method to use for the request
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "action")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,

    /// Relation of this link to its containing entity, as defined by and with many example relation values at [IETF RFC5988](https://datatracker.ietf.org/doc/html/rfc5988)
    #[serde(rename = "rel")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,

    /// Content-types that can be used in the Accept header
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "types")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
}

impl HateoasLink2 {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(href: String) -> HateoasLink2 {
        HateoasLink2 {
            href,
            action: None,
            rel: None,
            types: None,
        }
    }
}

/// Converts the HateoasLink2 value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for HateoasLink2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            Some("href".to_string()),
            Some(self.href.to_string()),
            self.action
                .as_ref()
                .map(|action| ["action".to_string(), action.to_string()].join(",")),
            self.rel
                .as_ref()
                .map(|rel| ["rel".to_string(), rel.to_string()].join(",")),
            self.types.as_ref().map(|types| {
                [
                    "types".to_string(),
                    types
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

/// Converts Query Parameters representation (style=form, explode=false) to a HateoasLink2 value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for HateoasLink2 {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub href: Vec<String>,
            pub action: Vec<String>,
            pub rel: Vec<String>,
            pub types: Vec<Vec<String>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing HateoasLink2".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "href" => intermediate_rep.href.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "action" => intermediate_rep.action.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "rel" => intermediate_rep.rel.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "types" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in HateoasLink2"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing HateoasLink2".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(HateoasLink2 {
            href: intermediate_rep
                .href
                .into_iter()
                .next()
                .ok_or_else(|| "href missing in HateoasLink2".to_string())?,
            action: intermediate_rep.action.into_iter().next(),
            rel: intermediate_rep.rel.into_iter().next(),
            types: intermediate_rep.types.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<HateoasLink2> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<HateoasLink2>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<HateoasLink2>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for HateoasLink2 - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<HateoasLink2> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <HateoasLink2 as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into HateoasLink2 - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of holdings of an investment account
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum HeldInAccount {
    #[serde(rename = "CASH")]
    Cash,
    #[serde(rename = "MARGIN")]
    Margin,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "SHORT")]
    Short,
}

impl validator::Validate for HeldInAccount {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for HeldInAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            HeldInAccount::Cash => write!(f, "CASH"),
            HeldInAccount::Margin => write!(f, "MARGIN"),
            HeldInAccount::Other => write!(f, "OTHER"),
            HeldInAccount::Short => write!(f, "SHORT"),
        }
    }
}

impl std::str::FromStr for HeldInAccount {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CASH" => std::result::Result::Ok(HeldInAccount::Cash),
            "MARGIN" => std::result::Result::Ok(HeldInAccount::Margin),
            "OTHER" => std::result::Result::Ok(HeldInAccount::Other),
            "SHORT" => std::result::Result::Ok(HeldInAccount::Short),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// A holding in an investment account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Holding {
    /// Long term persistent identity of the holding
    #[serde(rename = "holdingId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holding_id: Option<String>,

    /// Unique identifiers for the security
    #[serde(rename = "securityIds")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_ids: Option<Vec<models::SecurityId>>,

    /// Holding name or security name
    #[serde(rename = "holdingName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holding_name: Option<String>,

    /// ANNUITY, BOND, CD, DIGITALASSET, MUTUALFUND, OPTION, OTHER, STOCK
    #[serde(rename = "holdingType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holding_type: Option<models::HoldingType>,

    /// MONEYMARKET, CASH
    #[serde(rename = "holdingSubType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holding_sub_type: Option<models::HoldingSubType>,

    /// LONG, SHORT
    #[serde(rename = "positionType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position_type: Option<models::PositionType>,

    /// Sub-account CASH, MARGIN, SHORT, OTHER
    #[serde(rename = "heldInAccount")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_in_account: Option<models::HeldInAccount>,

    /// The description of the holding
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Ticker / Market symbol
    #[serde(rename = "symbol")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "originalPurchaseDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_purchase_date: Option<chrono::naive::NaiveDate>,

    /// Price of holding at the time of purchase
    #[serde(rename = "purchasedPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchased_price: Option<f64>,

    /// Ranges from 0.0 - 1.0 indicates the adjustment to the calculation of the market value. 'currentUnitPrice * quantity * currentAmortizationFactor =  marketValue'
    #[serde(rename = "currentAmortizationFactor")]
    #[validate(range(min = 0.0f64, max = 1.0f64))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_amortization_factor: Option<f64>,

    /// Current unit price
    #[serde(rename = "currentUnitPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_unit_price: Option<f64>,

    /// Change in current price compared to previous day's close
    #[serde(rename = "changeInPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_in_price: Option<f64>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "currentUnitPriceDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_unit_price_date: Option<chrono::naive::NaiveDate>,

    /// Required for stock, mutual funds. Number of shares (with decimals)
    #[serde(rename = "units")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units: Option<f64>,

    /// Market value at the time of data retrieved
    #[serde(rename = "marketValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_value: Option<f64>,

    /// Required for bonds. Face value at the time of data retrieved
    #[serde(rename = "faceValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_value: Option<f64>,

    /// Cost is average of all purchases for holding
    #[serde(rename = "averageCost")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_cost: Option<bool>,

    /// If true, indicates that this holding is used to maintain proceeds from sales, dividends, and other cash postings to the investment account
    #[serde(rename = "cashAccount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_account: Option<bool>,

    /// For CDs, bonds, and other rate based holdings
    #[serde(rename = "rate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "expirationDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<chrono::naive::NaiveDate>,

    /// Source for money for this security. One of PRETAX, AFTERTAX, MATCH, PROFITSHARING, ROLLOVER, OTHERVEST, OTHERNONVEST
    #[serde(rename = "inv401kSource")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inv401k_source: Option<models::Inv401kSourceType>,

    /// Currency information if it is different from Account entity
    #[serde(rename = "currency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<models::Currency>,

    /// Percent breakdown by asset class
    #[serde(rename = "assetClasses")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_classes: Option<Vec<models::Portion>>,

    /// Percent breakdown by FI-specific asset class percentage breakdown
    #[serde(rename = "fiAssetClasses")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_asset_classes: Option<Vec<models::FiPortion>>,

    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Breakdown by tax lot
    #[serde(rename = "taxLots")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_lots: Option<Vec<models::TaxLot>>,

    /// Specify units to full precision with unlimited digits after decimal point
    #[serde(rename = "digitalUnits")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digital_units: Option<String>,

    #[serde(rename = "security")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<models::HoldingSecurity>,
}

impl Holding {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Holding {
        Holding {
            holding_id: None,
            security_ids: None,
            holding_name: None,
            holding_type: None,
            holding_sub_type: None,
            position_type: None,
            held_in_account: None,
            description: None,
            symbol: None,
            original_purchase_date: None,
            purchased_price: None,
            current_amortization_factor: Some(1.0),
            current_unit_price: None,
            change_in_price: None,
            current_unit_price_date: None,
            units: None,
            market_value: None,
            face_value: None,
            average_cost: None,
            cash_account: None,
            rate: None,
            expiration_date: None,
            inv401k_source: None,
            currency: None,
            asset_classes: None,
            fi_asset_classes: None,
            fi_attributes: None,
            tax_lots: None,
            digital_units: None,
            security: None,
        }
    }
}

/// Converts the Holding value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Holding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.holding_id
                .as_ref()
                .map(|holding_id| ["holdingId".to_string(), holding_id.to_string()].join(",")),
            // Skipping securityIds in query parameter serialization
            self.holding_name.as_ref().map(|holding_name| {
                ["holdingName".to_string(), holding_name.to_string()].join(",")
            }),
            // Skipping holdingType in query parameter serialization

            // Skipping holdingSubType in query parameter serialization

            // Skipping positionType in query parameter serialization

            // Skipping heldInAccount in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.symbol
                .as_ref()
                .map(|symbol| ["symbol".to_string(), symbol.to_string()].join(",")),
            // Skipping originalPurchaseDate in query parameter serialization
            self.purchased_price.as_ref().map(|purchased_price| {
                ["purchasedPrice".to_string(), purchased_price.to_string()].join(",")
            }),
            self.current_amortization_factor
                .as_ref()
                .map(|current_amortization_factor| {
                    [
                        "currentAmortizationFactor".to_string(),
                        current_amortization_factor.to_string(),
                    ]
                    .join(",")
                }),
            self.current_unit_price.as_ref().map(|current_unit_price| {
                [
                    "currentUnitPrice".to_string(),
                    current_unit_price.to_string(),
                ]
                .join(",")
            }),
            self.change_in_price.as_ref().map(|change_in_price| {
                ["changeInPrice".to_string(), change_in_price.to_string()].join(",")
            }),
            // Skipping currentUnitPriceDate in query parameter serialization
            self.units
                .as_ref()
                .map(|units| ["units".to_string(), units.to_string()].join(",")),
            self.market_value.as_ref().map(|market_value| {
                ["marketValue".to_string(), market_value.to_string()].join(",")
            }),
            self.face_value
                .as_ref()
                .map(|face_value| ["faceValue".to_string(), face_value.to_string()].join(",")),
            self.average_cost.as_ref().map(|average_cost| {
                ["averageCost".to_string(), average_cost.to_string()].join(",")
            }),
            self.cash_account.as_ref().map(|cash_account| {
                ["cashAccount".to_string(), cash_account.to_string()].join(",")
            }),
            self.rate
                .as_ref()
                .map(|rate| ["rate".to_string(), rate.to_string()].join(",")),
            // Skipping expirationDate in query parameter serialization

            // Skipping inv401kSource in query parameter serialization

            // Skipping currency in query parameter serialization

            // Skipping assetClasses in query parameter serialization

            // Skipping fiAssetClasses in query parameter serialization

            // Skipping fiAttributes in query parameter serialization

            // Skipping taxLots in query parameter serialization
            self.digital_units.as_ref().map(|digital_units| {
                ["digitalUnits".to_string(), digital_units.to_string()].join(",")
            }),
            // Skipping security in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a Holding value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Holding {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub holding_id: Vec<String>,
            pub security_ids: Vec<Vec<models::SecurityId>>,
            pub holding_name: Vec<String>,
            pub holding_type: Vec<models::HoldingType>,
            pub holding_sub_type: Vec<models::HoldingSubType>,
            pub position_type: Vec<models::PositionType>,
            pub held_in_account: Vec<models::HeldInAccount>,
            pub description: Vec<String>,
            pub symbol: Vec<String>,
            pub original_purchase_date: Vec<chrono::naive::NaiveDate>,
            pub purchased_price: Vec<f64>,
            pub current_amortization_factor: Vec<f64>,
            pub current_unit_price: Vec<f64>,
            pub change_in_price: Vec<f64>,
            pub current_unit_price_date: Vec<chrono::naive::NaiveDate>,
            pub units: Vec<f64>,
            pub market_value: Vec<f64>,
            pub face_value: Vec<f64>,
            pub average_cost: Vec<bool>,
            pub cash_account: Vec<bool>,
            pub rate: Vec<f64>,
            pub expiration_date: Vec<chrono::naive::NaiveDate>,
            pub inv401k_source: Vec<models::Inv401kSourceType>,
            pub currency: Vec<models::Currency>,
            pub asset_classes: Vec<Vec<models::Portion>>,
            pub fi_asset_classes: Vec<Vec<models::FiPortion>>,
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
            pub tax_lots: Vec<Vec<models::TaxLot>>,
            pub digital_units: Vec<String>,
            pub security: Vec<models::HoldingSecurity>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Holding".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "holdingId" => intermediate_rep.holding_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "securityIds" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Holding"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "holdingName" => intermediate_rep.holding_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "holdingType" => intermediate_rep.holding_type.push(
                        <models::HoldingType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "holdingSubType" => intermediate_rep.holding_sub_type.push(
                        <models::HoldingSubType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "positionType" => intermediate_rep.position_type.push(
                        <models::PositionType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "heldInAccount" => intermediate_rep.held_in_account.push(
                        <models::HeldInAccount as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "symbol" => intermediate_rep.symbol.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "originalPurchaseDate" => intermediate_rep.original_purchase_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "purchasedPrice" => intermediate_rep.purchased_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentAmortizationFactor" => {
                        intermediate_rep.current_amortization_factor.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "currentUnitPrice" => intermediate_rep.current_unit_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "changeInPrice" => intermediate_rep.change_in_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentUnitPriceDate" => intermediate_rep.current_unit_price_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "units" => intermediate_rep.units.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "marketValue" => intermediate_rep.market_value.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "faceValue" => intermediate_rep.face_value.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "averageCost" => intermediate_rep.average_cost.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cashAccount" => intermediate_rep.cash_account.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "rate" => intermediate_rep.rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "expirationDate" => intermediate_rep.expiration_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "inv401kSource" => intermediate_rep.inv401k_source.push(
                        <models::Inv401kSourceType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currency" => intermediate_rep.currency.push(
                        <models::Currency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "assetClasses" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Holding"
                                .to_string(),
                        );
                    }
                    "fiAssetClasses" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Holding"
                                .to_string(),
                        );
                    }
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Holding"
                                .to_string(),
                        );
                    }
                    "taxLots" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Holding"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "digitalUnits" => intermediate_rep.digital_units.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "security" => intermediate_rep.security.push(
                        <models::HoldingSecurity as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Holding".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Holding {
            holding_id: intermediate_rep.holding_id.into_iter().next(),
            security_ids: intermediate_rep.security_ids.into_iter().next(),
            holding_name: intermediate_rep.holding_name.into_iter().next(),
            holding_type: intermediate_rep.holding_type.into_iter().next(),
            holding_sub_type: intermediate_rep.holding_sub_type.into_iter().next(),
            position_type: intermediate_rep.position_type.into_iter().next(),
            held_in_account: intermediate_rep.held_in_account.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            symbol: intermediate_rep.symbol.into_iter().next(),
            original_purchase_date: intermediate_rep.original_purchase_date.into_iter().next(),
            purchased_price: intermediate_rep.purchased_price.into_iter().next(),
            current_amortization_factor: intermediate_rep
                .current_amortization_factor
                .into_iter()
                .next(),
            current_unit_price: intermediate_rep.current_unit_price.into_iter().next(),
            change_in_price: intermediate_rep.change_in_price.into_iter().next(),
            current_unit_price_date: intermediate_rep.current_unit_price_date.into_iter().next(),
            units: intermediate_rep.units.into_iter().next(),
            market_value: intermediate_rep.market_value.into_iter().next(),
            face_value: intermediate_rep.face_value.into_iter().next(),
            average_cost: intermediate_rep.average_cost.into_iter().next(),
            cash_account: intermediate_rep.cash_account.into_iter().next(),
            rate: intermediate_rep.rate.into_iter().next(),
            expiration_date: intermediate_rep.expiration_date.into_iter().next(),
            inv401k_source: intermediate_rep.inv401k_source.into_iter().next(),
            currency: intermediate_rep.currency.into_iter().next(),
            asset_classes: intermediate_rep.asset_classes.into_iter().next(),
            fi_asset_classes: intermediate_rep.fi_asset_classes.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
            tax_lots: intermediate_rep.tax_lots.into_iter().next(),
            digital_units: intermediate_rep.digital_units.into_iter().next(),
            security: intermediate_rep.security.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Holding> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Holding>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Holding>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Holding - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Holding> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Holding as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Holding - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The security of the Holding; one of DebtSecurity, MutualFundSecurity OptionSecurity, OtherSecurity, StockSecurity or SweepSecurity
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[allow(non_camel_case_types, clippy::large_enum_variant)]
pub enum HoldingSecurity {
    DebtSecurity(models::DebtSecurity),
    MutualFundSecurity(models::MutualFundSecurity),
    OptionSecurity(models::OptionSecurity),
    OtherSecurity(models::OtherSecurity),
    StockSecurity(models::StockSecurity),
}

impl validator::Validate for HoldingSecurity {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        match self {
            Self::DebtSecurity(v) => v.validate(),
            Self::MutualFundSecurity(v) => v.validate(),
            Self::OptionSecurity(v) => v.validate(),
            Self::OtherSecurity(v) => v.validate(),
            Self::StockSecurity(v) => v.validate(),
        }
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a HoldingSecurity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for HoldingSecurity {
    type Err = serde_json::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        serde_json::from_str(s)
    }
}

impl From<models::DebtSecurity> for HoldingSecurity {
    fn from(value: models::DebtSecurity) -> Self {
        Self::DebtSecurity(value)
    }
}
impl From<models::MutualFundSecurity> for HoldingSecurity {
    fn from(value: models::MutualFundSecurity) -> Self {
        Self::MutualFundSecurity(value)
    }
}
impl From<models::OptionSecurity> for HoldingSecurity {
    fn from(value: models::OptionSecurity) -> Self {
        Self::OptionSecurity(value)
    }
}
impl From<models::OtherSecurity> for HoldingSecurity {
    fn from(value: models::OtherSecurity) -> Self {
        Self::OtherSecurity(value)
    }
}
impl From<models::StockSecurity> for HoldingSecurity {
    fn from(value: models::StockSecurity) -> Self {
        Self::StockSecurity(value)
    }
}

/// The subtype of an investment holding
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum HoldingSubType {
    #[serde(rename = "CASH")]
    Cash,
    #[serde(rename = "MONEYMARKET")]
    Moneymarket,
}

impl validator::Validate for HoldingSubType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for HoldingSubType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            HoldingSubType::Cash => write!(f, "CASH"),
            HoldingSubType::Moneymarket => write!(f, "MONEYMARKET"),
        }
    }
}

impl std::str::FromStr for HoldingSubType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CASH" => std::result::Result::Ok(HoldingSubType::Cash),
            "MONEYMARKET" => std::result::Result::Ok(HoldingSubType::Moneymarket),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The type of an investment holding    | Value | Description |   |-----|-----|   | ANNUITY | Financial product that pays out a fixed stream of payments |   | BOND | Debt security as a loan to a government, agency or company, repaid with interest |   | CD | Certificate of Deposit, a savings account with a fixed rate and term |   | DIGITALASSET | Digital representation of an asset or right that is stored and transferred on a digital network such as the internet or a blockchain |   | MUTUALFUND | Pooled collection of assets invested in stocks, bonds, and other securities |   | OPTION | The right to buy a specific number of stock shares at a pre-set price |   | OTHER | Another type of holding not listed here |   | STOCK | A share in the ownership of a company |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum HoldingType {
    #[serde(rename = "ANNUITY")]
    Annuity,
    #[serde(rename = "BOND")]
    Bond,
    #[serde(rename = "CD")]
    Cd,
    #[serde(rename = "DIGITALASSET")]
    Digitalasset,
    #[serde(rename = "MUTUALFUND")]
    Mutualfund,
    #[serde(rename = "OPTION")]
    Option,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "STOCK")]
    Stock,
}

impl validator::Validate for HoldingType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for HoldingType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            HoldingType::Annuity => write!(f, "ANNUITY"),
            HoldingType::Bond => write!(f, "BOND"),
            HoldingType::Cd => write!(f, "CD"),
            HoldingType::Digitalasset => write!(f, "DIGITALASSET"),
            HoldingType::Mutualfund => write!(f, "MUTUALFUND"),
            HoldingType::Option => write!(f, "OPTION"),
            HoldingType::Other => write!(f, "OTHER"),
            HoldingType::Stock => write!(f, "STOCK"),
        }
    }
}

impl std::str::FromStr for HoldingType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUITY" => std::result::Result::Ok(HoldingType::Annuity),
            "BOND" => std::result::Result::Ok(HoldingType::Bond),
            "CD" => std::result::Result::Ok(HoldingType::Cd),
            "DIGITALASSET" => std::result::Result::Ok(HoldingType::Digitalasset),
            "MUTUALFUND" => std::result::Result::Ok(HoldingType::Mutualfund),
            "OPTION" => std::result::Result::Ok(HoldingType::Option),
            "OTHER" => std::result::Result::Ok(HoldingType::Other),
            "STOCK" => std::result::Result::Ok(HoldingType::Stock),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The type of income of an investment transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum IncomeType {
    #[serde(rename = "CGLONG")]
    Cglong,
    #[serde(rename = "CGSHORT")]
    Cgshort,
    #[serde(rename = "MISC")]
    Misc,
}

impl validator::Validate for IncomeType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for IncomeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            IncomeType::Cglong => write!(f, "CGLONG"),
            IncomeType::Cgshort => write!(f, "CGSHORT"),
            IncomeType::Misc => write!(f, "MISC"),
        }
    }
}

impl std::str::FromStr for IncomeType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CGLONG" => std::result::Result::Ok(IncomeType::Cglong),
            "CGSHORT" => std::result::Result::Ok(IncomeType::Cgshort),
            "MISC" => std::result::Result::Ok(IncomeType::Misc),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Name when payee is an individual
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct IndividualName {
    /// First name
    #[serde(rename = "first")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,

    /// Middle initial
    #[serde(rename = "middle")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub middle: Option<String>,

    /// Last name
    #[serde(rename = "last")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,

    /// Generational or academic suffix
    #[serde(rename = "suffix")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
}

impl IndividualName {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> IndividualName {
        IndividualName {
            first: None,
            middle: None,
            last: None,
            suffix: None,
        }
    }
}

/// Converts the IndividualName value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for IndividualName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.first
                .as_ref()
                .map(|first| ["first".to_string(), first.to_string()].join(",")),
            self.middle
                .as_ref()
                .map(|middle| ["middle".to_string(), middle.to_string()].join(",")),
            self.last
                .as_ref()
                .map(|last| ["last".to_string(), last.to_string()].join(",")),
            self.suffix
                .as_ref()
                .map(|suffix| ["suffix".to_string(), suffix.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a IndividualName value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for IndividualName {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub first: Vec<String>,
            pub middle: Vec<String>,
            pub last: Vec<String>,
            pub suffix: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing IndividualName".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "first" => intermediate_rep.first.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "middle" => intermediate_rep.middle.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "last" => intermediate_rep.last.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "suffix" => intermediate_rep.suffix.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing IndividualName".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(IndividualName {
            first: intermediate_rep.first.into_iter().next(),
            middle: intermediate_rep.middle.into_iter().next(),
            last: intermediate_rep.last.into_iter().next(),
            suffix: intermediate_rep.suffix.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<IndividualName> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<IndividualName>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<IndividualName>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for IndividualName - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<IndividualName> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <IndividualName as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into IndividualName - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Payment terms for insurance premiums
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum InsurancePremiumTerm {
    #[serde(rename = "ANNUAL")]
    Annual,
    #[serde(rename = "MONTHLY")]
    Monthly,
}

impl validator::Validate for InsurancePremiumTerm {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for InsurancePremiumTerm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            InsurancePremiumTerm::Annual => write!(f, "ANNUAL"),
            InsurancePremiumTerm::Monthly => write!(f, "MONTHLY"),
        }
    }
}

impl std::str::FromStr for InsurancePremiumTerm {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUAL" => std::result::Result::Ok(InsurancePremiumTerm::Annual),
            "MONTHLY" => std::result::Result::Ok(InsurancePremiumTerm::Monthly),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The type of an insurance transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum InsuranceTransactionType {
    #[serde(rename = "ADJUSTMENT")]
    Adjustment,
    #[serde(rename = "FEE")]
    Fee,
    #[serde(rename = "INTEREST")]
    Interest,
    #[serde(rename = "PAYMENT")]
    Payment,
}

impl validator::Validate for InsuranceTransactionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for InsuranceTransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            InsuranceTransactionType::Adjustment => write!(f, "ADJUSTMENT"),
            InsuranceTransactionType::Fee => write!(f, "FEE"),
            InsuranceTransactionType::Interest => write!(f, "INTEREST"),
            InsuranceTransactionType::Payment => write!(f, "PAYMENT"),
        }
    }
}

impl std::str::FromStr for InsuranceTransactionType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ADJUSTMENT" => std::result::Result::Ok(InsuranceTransactionType::Adjustment),
            "FEE" => std::result::Result::Ok(InsuranceTransactionType::Fee),
            "INTEREST" => std::result::Result::Ok(InsuranceTransactionType::Interest),
            "PAYMENT" => std::result::Result::Ok(InsuranceTransactionType::Payment),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Full description of a single interest rate
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct InterestRate {
    /// Current interest rate value
    #[serde(rename = "rate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,

    /// Date of change to the current interest rate value
    #[serde(rename = "rateAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_as_of: Option<chrono::naive::NaiveDate>,

    /// One of `DAILY`, `WEEKLY`, `BIWEEKLY`, `SEMIMONTHLY`, `MONTHLY`, `SEMIANNUALLY`, `ANNUALLY`
    #[serde(rename = "compoundingPeriod")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compounding_period: Option<models::CompoundingPeriod>,

    /// Prior interest rate value, if any, before change on AsOf date
    #[serde(rename = "priorRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_rate: Option<f64>,

    /// One of `FIXED`, `INDEXED` or `VARIABLE`
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::InterestRateType>,

    /// If an INDEXED rate, the name of the index to which the rate is tied: `EONIA`, `EURIBOR`, `EURREPO`, `FEFUND`, `LIBOR`, `PRIME`, `SOFR`, `SONIA`, etc.
    #[serde(rename = "index")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<String>,
}

impl InterestRate {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> InterestRate {
        InterestRate {
            rate: None,
            rate_as_of: None,
            compounding_period: None,
            prior_rate: None,
            r_type: None,
            index: None,
        }
    }
}

/// Converts the InterestRate value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for InterestRate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.rate
                .as_ref()
                .map(|rate| ["rate".to_string(), rate.to_string()].join(",")),
            // Skipping rateAsOf in query parameter serialization

            // Skipping compoundingPeriod in query parameter serialization
            self.prior_rate
                .as_ref()
                .map(|prior_rate| ["priorRate".to_string(), prior_rate.to_string()].join(",")),
            // Skipping type in query parameter serialization
            self.index
                .as_ref()
                .map(|index| ["index".to_string(), index.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a InterestRate value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for InterestRate {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub rate: Vec<f64>,
            pub rate_as_of: Vec<chrono::naive::NaiveDate>,
            pub compounding_period: Vec<models::CompoundingPeriod>,
            pub prior_rate: Vec<f64>,
            pub r_type: Vec<models::InterestRateType>,
            pub index: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing InterestRate".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "rate" => intermediate_rep.rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "rateAsOf" => intermediate_rep.rate_as_of.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "compoundingPeriod" => intermediate_rep.compounding_period.push(
                        <models::CompoundingPeriod as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "priorRate" => intermediate_rep.prior_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::InterestRateType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "index" => intermediate_rep.index.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing InterestRate".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(InterestRate {
            rate: intermediate_rep.rate.into_iter().next(),
            rate_as_of: intermediate_rep.rate_as_of.into_iter().next(),
            compounding_period: intermediate_rep.compounding_period.into_iter().next(),
            prior_rate: intermediate_rep.prior_rate.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            index: intermediate_rep.index.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<InterestRate> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<InterestRate>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<InterestRate>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for InterestRate - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<InterestRate> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <InterestRate as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into InterestRate - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The rate offered on account whose minimum balance within the statement period meets or exceeds the tier's `minimumBalance` (and not also the `minimumBalance` of a higher tier)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct InterestRateTier {
    /// The annual percentage yield (APY): the effective yield from interest, including compounding, as a percentage
    #[serde(rename = "apy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apy: Option<f64>,

    /// The minimum balance that the account must hold to earn the rate in this tier
    #[serde(rename = "minimumBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_balance: Option<f64>,
}

impl InterestRateTier {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> InterestRateTier {
        InterestRateTier {
            apy: None,
            minimum_balance: None,
        }
    }
}

/// Converts the InterestRateTier value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for InterestRateTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.apy
                .as_ref()
                .map(|apy| ["apy".to_string(), apy.to_string()].join(",")),
            self.minimum_balance.as_ref().map(|minimum_balance| {
                ["minimumBalance".to_string(), minimum_balance.to_string()].join(",")
            }),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a InterestRateTier value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for InterestRateTier {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub apy: Vec<f64>,
            pub minimum_balance: Vec<f64>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing InterestRateTier".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "apy" => intermediate_rep.apy.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "minimumBalance" => intermediate_rep.minimum_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing InterestRateTier".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(InterestRateTier {
            apy: intermediate_rep.apy.into_iter().next(),
            minimum_balance: intermediate_rep.minimum_balance.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<InterestRateTier> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<InterestRateTier>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<InterestRateTier>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for InterestRateTier - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<InterestRateTier> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <InterestRateTier as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into InterestRateTier - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of interest rate
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum InterestRateType {
    #[serde(rename = "FIXED")]
    Fixed,
    #[serde(rename = "INDEXED")]
    Indexed,
    #[serde(rename = "VARIABLE")]
    Variable,
}

impl validator::Validate for InterestRateType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for InterestRateType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            InterestRateType::Fixed => write!(f, "FIXED"),
            InterestRateType::Indexed => write!(f, "INDEXED"),
            InterestRateType::Variable => write!(f, "VARIABLE"),
        }
    }
}

impl std::str::FromStr for InterestRateType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "FIXED" => std::result::Result::Ok(InterestRateType::Fixed),
            "INDEXED" => std::result::Result::Ok(InterestRateType::Indexed),
            "VARIABLE" => std::result::Result::Ok(InterestRateType::Variable),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The source of a 401k investment
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum Inv401kSourceType {
    #[serde(rename = "AFTERTAX")]
    Aftertax,
    #[serde(rename = "MATCH")]
    Match,
    #[serde(rename = "OTHERNONVEST")]
    Othernonvest,
    #[serde(rename = "OTHERVEST")]
    Othervest,
    #[serde(rename = "PRETAX")]
    Pretax,
    #[serde(rename = "PROFITSHARING")]
    Profitsharing,
    #[serde(rename = "ROLLOVER")]
    Rollover,
}

impl validator::Validate for Inv401kSourceType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for Inv401kSourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Inv401kSourceType::Aftertax => write!(f, "AFTERTAX"),
            Inv401kSourceType::Match => write!(f, "MATCH"),
            Inv401kSourceType::Othernonvest => write!(f, "OTHERNONVEST"),
            Inv401kSourceType::Othervest => write!(f, "OTHERVEST"),
            Inv401kSourceType::Pretax => write!(f, "PRETAX"),
            Inv401kSourceType::Profitsharing => write!(f, "PROFITSHARING"),
            Inv401kSourceType::Rollover => write!(f, "ROLLOVER"),
        }
    }
}

impl std::str::FromStr for Inv401kSourceType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AFTERTAX" => std::result::Result::Ok(Inv401kSourceType::Aftertax),
            "MATCH" => std::result::Result::Ok(Inv401kSourceType::Match),
            "OTHERNONVEST" => std::result::Result::Ok(Inv401kSourceType::Othernonvest),
            "OTHERVEST" => std::result::Result::Ok(Inv401kSourceType::Othervest),
            "PRETAX" => std::result::Result::Ok(Inv401kSourceType::Pretax),
            "PROFITSHARING" => std::result::Result::Ok(Inv401kSourceType::Profitsharing),
            "ROLLOVER" => std::result::Result::Ok(Inv401kSourceType::Rollover),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// A point-in-time balance of the investment account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct InvestmentBalance {
    /// Name of the balance
    #[serde(rename = "balanceName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_name: Option<String>,

    /// Description of balance
    #[serde(rename = "balanceDescription")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_description: Option<String>,

    /// AMOUNT, PERCENTAGE
    #[serde(rename = "balanceType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_type: Option<models::InvestmentBalanceType>,

    /// Value of named balance
    #[serde(rename = "balanceValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_value: Option<f64>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "balanceDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_date: Option<chrono::naive::NaiveDate>,

    /// Currency if different from that of account
    #[serde(rename = "currency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<models::Currency>,
}

impl InvestmentBalance {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> InvestmentBalance {
        InvestmentBalance {
            balance_name: None,
            balance_description: None,
            balance_type: None,
            balance_value: None,
            balance_date: None,
            currency: None,
        }
    }
}

/// Converts the InvestmentBalance value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for InvestmentBalance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.balance_name.as_ref().map(|balance_name| {
                ["balanceName".to_string(), balance_name.to_string()].join(",")
            }),
            self.balance_description
                .as_ref()
                .map(|balance_description| {
                    [
                        "balanceDescription".to_string(),
                        balance_description.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping balanceType in query parameter serialization
            self.balance_value.as_ref().map(|balance_value| {
                ["balanceValue".to_string(), balance_value.to_string()].join(",")
            }),
            // Skipping balanceDate in query parameter serialization

            // Skipping currency in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a InvestmentBalance value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for InvestmentBalance {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub balance_name: Vec<String>,
            pub balance_description: Vec<String>,
            pub balance_type: Vec<models::InvestmentBalanceType>,
            pub balance_value: Vec<f64>,
            pub balance_date: Vec<chrono::naive::NaiveDate>,
            pub currency: Vec<models::Currency>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing InvestmentBalance".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "balanceName" => intermediate_rep.balance_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceDescription" => intermediate_rep.balance_description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceType" => intermediate_rep.balance_type.push(
                        <models::InvestmentBalanceType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceValue" => intermediate_rep.balance_value.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceDate" => intermediate_rep.balance_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currency" => intermediate_rep.currency.push(
                        <models::Currency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing InvestmentBalance".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(InvestmentBalance {
            balance_name: intermediate_rep.balance_name.into_iter().next(),
            balance_description: intermediate_rep.balance_description.into_iter().next(),
            balance_type: intermediate_rep.balance_type.into_iter().next(),
            balance_value: intermediate_rep.balance_value.into_iter().next(),
            balance_date: intermediate_rep.balance_date.into_iter().next(),
            currency: intermediate_rep.currency.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<InvestmentBalance> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<InvestmentBalance>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<InvestmentBalance>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for InvestmentBalance - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<InvestmentBalance> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <InvestmentBalance as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into InvestmentBalance - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of an investment balance
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum InvestmentBalanceType {
    #[serde(rename = "AMOUNT")]
    Amount,
    #[serde(rename = "PERCENTAGE")]
    Percentage,
}

impl validator::Validate for InvestmentBalanceType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for InvestmentBalanceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            InvestmentBalanceType::Amount => write!(f, "AMOUNT"),
            InvestmentBalanceType::Percentage => write!(f, "PERCENTAGE"),
        }
    }
}

impl std::str::FromStr for InvestmentBalanceType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AMOUNT" => std::result::Result::Ok(InvestmentBalanceType::Amount),
            "PERCENTAGE" => std::result::Result::Ok(InvestmentBalanceType::Percentage),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Any loan information against an investment account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct InvestmentLoan {
    /// Unique identifier for this loan
    #[serde(rename = "loanId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_id: Option<String>,

    /// Description of loan
    #[serde(rename = "loanDescription")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_description: Option<String>,

    /// Initial loan balance amount
    #[serde(rename = "initialLoanBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_loan_balance: Option<f64>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "loanStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_start_date: Option<chrono::naive::NaiveDate>,

    /// Current loan principal balance amount
    #[serde(rename = "currentLoanBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_loan_balance: Option<f64>,

    /// Date and time of current loan balance
    #[serde(rename = "dateAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_as_of: Option<chrono::DateTime<chrono::Utc>>,

    /// Loan annual interest rate for the loan
    #[serde(rename = "loanRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_rate: Option<f64>,

    /// Loan payment amount
    #[serde(rename = "loanPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_payment_amount: Option<f64>,

    /// WEEKLY, BIWEEKLY, TWICEMONTHLY, MONTHLY, FOURWEEKS, BIMONTHLY, QUARTERLY, SEMIANNUALLY, ANNUALLY, OTHER
    #[serde(rename = "loanPaymentFrequency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_payment_frequency: Option<models::LoanPaymentFrequency>,

    /// Initial number of loan payments
    #[serde(rename = "loanPaymentInitial")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_payment_initial: Option<f64>,

    /// Remaining number of loan payments
    #[serde(rename = "loanPaymentsRemaining")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_payments_remaining: Option<i32>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "loanMaturityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_maturity_date: Option<chrono::naive::NaiveDate>,

    /// Total interest paid to date on this loan
    #[serde(rename = "loanInterestToDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_interest_to_date: Option<f64>,

    /// Total projected interest to be paid on this loan
    #[serde(rename = "loanTotalProjectedInterest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_total_projected_interest: Option<f64>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "loanNextPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_next_payment_date: Option<chrono::naive::NaiveDate>,
}

impl InvestmentLoan {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> InvestmentLoan {
        InvestmentLoan {
            loan_id: None,
            loan_description: None,
            initial_loan_balance: None,
            loan_start_date: None,
            current_loan_balance: None,
            date_as_of: None,
            loan_rate: None,
            loan_payment_amount: None,
            loan_payment_frequency: None,
            loan_payment_initial: None,
            loan_payments_remaining: None,
            loan_maturity_date: None,
            loan_interest_to_date: None,
            loan_total_projected_interest: None,
            loan_next_payment_date: None,
        }
    }
}

/// Converts the InvestmentLoan value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for InvestmentLoan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.loan_id
                .as_ref()
                .map(|loan_id| ["loanId".to_string(), loan_id.to_string()].join(",")),
            self.loan_description.as_ref().map(|loan_description| {
                ["loanDescription".to_string(), loan_description.to_string()].join(",")
            }),
            self.initial_loan_balance
                .as_ref()
                .map(|initial_loan_balance| {
                    [
                        "initialLoanBalance".to_string(),
                        initial_loan_balance.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping loanStartDate in query parameter serialization
            self.current_loan_balance
                .as_ref()
                .map(|current_loan_balance| {
                    [
                        "currentLoanBalance".to_string(),
                        current_loan_balance.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping dateAsOf in query parameter serialization
            self.loan_rate
                .as_ref()
                .map(|loan_rate| ["loanRate".to_string(), loan_rate.to_string()].join(",")),
            self.loan_payment_amount
                .as_ref()
                .map(|loan_payment_amount| {
                    [
                        "loanPaymentAmount".to_string(),
                        loan_payment_amount.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping loanPaymentFrequency in query parameter serialization
            self.loan_payment_initial
                .as_ref()
                .map(|loan_payment_initial| {
                    [
                        "loanPaymentInitial".to_string(),
                        loan_payment_initial.to_string(),
                    ]
                    .join(",")
                }),
            self.loan_payments_remaining
                .as_ref()
                .map(|loan_payments_remaining| {
                    [
                        "loanPaymentsRemaining".to_string(),
                        loan_payments_remaining.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping loanMaturityDate in query parameter serialization
            self.loan_interest_to_date
                .as_ref()
                .map(|loan_interest_to_date| {
                    [
                        "loanInterestToDate".to_string(),
                        loan_interest_to_date.to_string(),
                    ]
                    .join(",")
                }),
            self.loan_total_projected_interest
                .as_ref()
                .map(|loan_total_projected_interest| {
                    [
                        "loanTotalProjectedInterest".to_string(),
                        loan_total_projected_interest.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping loanNextPaymentDate in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a InvestmentLoan value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for InvestmentLoan {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub loan_id: Vec<String>,
            pub loan_description: Vec<String>,
            pub initial_loan_balance: Vec<f64>,
            pub loan_start_date: Vec<chrono::naive::NaiveDate>,
            pub current_loan_balance: Vec<f64>,
            pub date_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub loan_rate: Vec<f64>,
            pub loan_payment_amount: Vec<f64>,
            pub loan_payment_frequency: Vec<models::LoanPaymentFrequency>,
            pub loan_payment_initial: Vec<f64>,
            pub loan_payments_remaining: Vec<i32>,
            pub loan_maturity_date: Vec<chrono::naive::NaiveDate>,
            pub loan_interest_to_date: Vec<f64>,
            pub loan_total_projected_interest: Vec<f64>,
            pub loan_next_payment_date: Vec<chrono::naive::NaiveDate>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing InvestmentLoan".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "loanId" => intermediate_rep.loan_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanDescription" => intermediate_rep.loan_description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "initialLoanBalance" => intermediate_rep.initial_loan_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanStartDate" => intermediate_rep.loan_start_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentLoanBalance" => intermediate_rep.current_loan_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "dateAsOf" => intermediate_rep.date_as_of.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanRate" => intermediate_rep.loan_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanPaymentAmount" => intermediate_rep.loan_payment_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanPaymentFrequency" => intermediate_rep.loan_payment_frequency.push(
                        <models::LoanPaymentFrequency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanPaymentInitial" => intermediate_rep.loan_payment_initial.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanPaymentsRemaining" => intermediate_rep.loan_payments_remaining.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanMaturityDate" => intermediate_rep.loan_maturity_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanInterestToDate" => intermediate_rep.loan_interest_to_date.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanTotalProjectedInterest" => {
                        intermediate_rep.loan_total_projected_interest.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "loanNextPaymentDate" => intermediate_rep.loan_next_payment_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing InvestmentLoan".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(InvestmentLoan {
            loan_id: intermediate_rep.loan_id.into_iter().next(),
            loan_description: intermediate_rep.loan_description.into_iter().next(),
            initial_loan_balance: intermediate_rep.initial_loan_balance.into_iter().next(),
            loan_start_date: intermediate_rep.loan_start_date.into_iter().next(),
            current_loan_balance: intermediate_rep.current_loan_balance.into_iter().next(),
            date_as_of: intermediate_rep.date_as_of.into_iter().next(),
            loan_rate: intermediate_rep.loan_rate.into_iter().next(),
            loan_payment_amount: intermediate_rep.loan_payment_amount.into_iter().next(),
            loan_payment_frequency: intermediate_rep.loan_payment_frequency.into_iter().next(),
            loan_payment_initial: intermediate_rep.loan_payment_initial.into_iter().next(),
            loan_payments_remaining: intermediate_rep.loan_payments_remaining.into_iter().next(),
            loan_maturity_date: intermediate_rep.loan_maturity_date.into_iter().next(),
            loan_interest_to_date: intermediate_rep.loan_interest_to_date.into_iter().next(),
            loan_total_projected_interest: intermediate_rep
                .loan_total_projected_interest
                .into_iter()
                .next(),
            loan_next_payment_date: intermediate_rep.loan_next_payment_date.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<InvestmentLoan> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<InvestmentLoan>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<InvestmentLoan>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for InvestmentLoan - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<InvestmentLoan> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <InvestmentLoan as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into InvestmentLoan - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of an investment transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum InvestmentTransactionType {
    #[serde(rename = "ADJUSTMENT")]
    Adjustment,
    #[serde(rename = "AIRDROP")]
    Airdrop,
    #[serde(rename = "ATM")]
    Atm,
    #[serde(rename = "CASH")]
    Cash,
    #[serde(rename = "CHECK")]
    Check,
    #[serde(rename = "CLOSURE")]
    Closure,
    #[serde(rename = "CLOSUREOPT")]
    Closureopt,
    #[serde(rename = "CONTRIBUTION")]
    Contribution,
    #[serde(rename = "DEP")]
    Dep,
    #[serde(rename = "DEPOSIT")]
    Deposit,
    #[serde(rename = "DIRECTDEBIT")]
    Directdebit,
    #[serde(rename = "DIRECTDEP")]
    Directdep,
    #[serde(rename = "DIV")]
    Div,
    #[serde(rename = "DIVIDEND")]
    Dividend,
    #[serde(rename = "DIVIDENDREINVEST")]
    Dividendreinvest,
    #[serde(rename = "EXPENSE")]
    Expense,
    #[serde(rename = "FEE")]
    Fee,
    #[serde(rename = "FORKED")]
    Forked,
    #[serde(rename = "INCOME")]
    Income,
    #[serde(rename = "INTEREST")]
    Interest,
    #[serde(rename = "INVEXPENSE")]
    Invexpense,
    #[serde(rename = "JRNLFUND")]
    Jrnlfund,
    #[serde(rename = "JRNLSEC")]
    Jrnlsec,
    #[serde(rename = "MARGININTEREST")]
    Margininterest,
    #[serde(rename = "MINED")]
    Mined,
    #[serde(rename = "OPTIONEXERCISE")]
    Optionexercise,
    #[serde(rename = "OPTIONEXPIRATION")]
    Optionexpiration,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "PAYMENT")]
    Payment,
    #[serde(rename = "POS")]
    Pos,
    #[serde(rename = "PURCHASED")]
    Purchased,
    #[serde(rename = "PURCHASEDTOCOVER")]
    Purchasedtocover,
    #[serde(rename = "PURCHASETOCLOSE")]
    Purchasetoclose,
    #[serde(rename = "PURCHASETOOPEN")]
    Purchasetoopen,
    #[serde(rename = "REINVESTOFINCOME")]
    Reinvestofincome,
    #[serde(rename = "REPEATPMT")]
    Repeatpmt,
    #[serde(rename = "RETURNOFCAPITAL")]
    Returnofcapital,
    #[serde(rename = "SOLD")]
    Sold,
    #[serde(rename = "SOLDTOCLOSE")]
    Soldtoclose,
    #[serde(rename = "SOLDTOOPEN")]
    Soldtoopen,
    #[serde(rename = "SPLIT")]
    Split,
    #[serde(rename = "SRVCHG")]
    Srvchg,
    #[serde(rename = "STAKED")]
    Staked,
    #[serde(rename = "TRANSFER")]
    Transfer,
    #[serde(rename = "WITHDRAWAL")]
    Withdrawal,
    #[serde(rename = "XFER")]
    Xfer,
}

impl validator::Validate for InvestmentTransactionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for InvestmentTransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            InvestmentTransactionType::Adjustment => write!(f, "ADJUSTMENT"),
            InvestmentTransactionType::Airdrop => write!(f, "AIRDROP"),
            InvestmentTransactionType::Atm => write!(f, "ATM"),
            InvestmentTransactionType::Cash => write!(f, "CASH"),
            InvestmentTransactionType::Check => write!(f, "CHECK"),
            InvestmentTransactionType::Closure => write!(f, "CLOSURE"),
            InvestmentTransactionType::Closureopt => write!(f, "CLOSUREOPT"),
            InvestmentTransactionType::Contribution => write!(f, "CONTRIBUTION"),
            InvestmentTransactionType::Dep => write!(f, "DEP"),
            InvestmentTransactionType::Deposit => write!(f, "DEPOSIT"),
            InvestmentTransactionType::Directdebit => write!(f, "DIRECTDEBIT"),
            InvestmentTransactionType::Directdep => write!(f, "DIRECTDEP"),
            InvestmentTransactionType::Div => write!(f, "DIV"),
            InvestmentTransactionType::Dividend => write!(f, "DIVIDEND"),
            InvestmentTransactionType::Dividendreinvest => write!(f, "DIVIDENDREINVEST"),
            InvestmentTransactionType::Expense => write!(f, "EXPENSE"),
            InvestmentTransactionType::Fee => write!(f, "FEE"),
            InvestmentTransactionType::Forked => write!(f, "FORKED"),
            InvestmentTransactionType::Income => write!(f, "INCOME"),
            InvestmentTransactionType::Interest => write!(f, "INTEREST"),
            InvestmentTransactionType::Invexpense => write!(f, "INVEXPENSE"),
            InvestmentTransactionType::Jrnlfund => write!(f, "JRNLFUND"),
            InvestmentTransactionType::Jrnlsec => write!(f, "JRNLSEC"),
            InvestmentTransactionType::Margininterest => write!(f, "MARGININTEREST"),
            InvestmentTransactionType::Mined => write!(f, "MINED"),
            InvestmentTransactionType::Optionexercise => write!(f, "OPTIONEXERCISE"),
            InvestmentTransactionType::Optionexpiration => write!(f, "OPTIONEXPIRATION"),
            InvestmentTransactionType::Other => write!(f, "OTHER"),
            InvestmentTransactionType::Payment => write!(f, "PAYMENT"),
            InvestmentTransactionType::Pos => write!(f, "POS"),
            InvestmentTransactionType::Purchased => write!(f, "PURCHASED"),
            InvestmentTransactionType::Purchasedtocover => write!(f, "PURCHASEDTOCOVER"),
            InvestmentTransactionType::Purchasetoclose => write!(f, "PURCHASETOCLOSE"),
            InvestmentTransactionType::Purchasetoopen => write!(f, "PURCHASETOOPEN"),
            InvestmentTransactionType::Reinvestofincome => write!(f, "REINVESTOFINCOME"),
            InvestmentTransactionType::Repeatpmt => write!(f, "REPEATPMT"),
            InvestmentTransactionType::Returnofcapital => write!(f, "RETURNOFCAPITAL"),
            InvestmentTransactionType::Sold => write!(f, "SOLD"),
            InvestmentTransactionType::Soldtoclose => write!(f, "SOLDTOCLOSE"),
            InvestmentTransactionType::Soldtoopen => write!(f, "SOLDTOOPEN"),
            InvestmentTransactionType::Split => write!(f, "SPLIT"),
            InvestmentTransactionType::Srvchg => write!(f, "SRVCHG"),
            InvestmentTransactionType::Staked => write!(f, "STAKED"),
            InvestmentTransactionType::Transfer => write!(f, "TRANSFER"),
            InvestmentTransactionType::Withdrawal => write!(f, "WITHDRAWAL"),
            InvestmentTransactionType::Xfer => write!(f, "XFER"),
        }
    }
}

impl std::str::FromStr for InvestmentTransactionType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ADJUSTMENT" => std::result::Result::Ok(InvestmentTransactionType::Adjustment),
            "AIRDROP" => std::result::Result::Ok(InvestmentTransactionType::Airdrop),
            "ATM" => std::result::Result::Ok(InvestmentTransactionType::Atm),
            "CASH" => std::result::Result::Ok(InvestmentTransactionType::Cash),
            "CHECK" => std::result::Result::Ok(InvestmentTransactionType::Check),
            "CLOSURE" => std::result::Result::Ok(InvestmentTransactionType::Closure),
            "CLOSUREOPT" => std::result::Result::Ok(InvestmentTransactionType::Closureopt),
            "CONTRIBUTION" => std::result::Result::Ok(InvestmentTransactionType::Contribution),
            "DEP" => std::result::Result::Ok(InvestmentTransactionType::Dep),
            "DEPOSIT" => std::result::Result::Ok(InvestmentTransactionType::Deposit),
            "DIRECTDEBIT" => std::result::Result::Ok(InvestmentTransactionType::Directdebit),
            "DIRECTDEP" => std::result::Result::Ok(InvestmentTransactionType::Directdep),
            "DIV" => std::result::Result::Ok(InvestmentTransactionType::Div),
            "DIVIDEND" => std::result::Result::Ok(InvestmentTransactionType::Dividend),
            "DIVIDENDREINVEST" => {
                std::result::Result::Ok(InvestmentTransactionType::Dividendreinvest)
            }
            "EXPENSE" => std::result::Result::Ok(InvestmentTransactionType::Expense),
            "FEE" => std::result::Result::Ok(InvestmentTransactionType::Fee),
            "FORKED" => std::result::Result::Ok(InvestmentTransactionType::Forked),
            "INCOME" => std::result::Result::Ok(InvestmentTransactionType::Income),
            "INTEREST" => std::result::Result::Ok(InvestmentTransactionType::Interest),
            "INVEXPENSE" => std::result::Result::Ok(InvestmentTransactionType::Invexpense),
            "JRNLFUND" => std::result::Result::Ok(InvestmentTransactionType::Jrnlfund),
            "JRNLSEC" => std::result::Result::Ok(InvestmentTransactionType::Jrnlsec),
            "MARGININTEREST" => std::result::Result::Ok(InvestmentTransactionType::Margininterest),
            "MINED" => std::result::Result::Ok(InvestmentTransactionType::Mined),
            "OPTIONEXERCISE" => std::result::Result::Ok(InvestmentTransactionType::Optionexercise),
            "OPTIONEXPIRATION" => {
                std::result::Result::Ok(InvestmentTransactionType::Optionexpiration)
            }
            "OTHER" => std::result::Result::Ok(InvestmentTransactionType::Other),
            "PAYMENT" => std::result::Result::Ok(InvestmentTransactionType::Payment),
            "POS" => std::result::Result::Ok(InvestmentTransactionType::Pos),
            "PURCHASED" => std::result::Result::Ok(InvestmentTransactionType::Purchased),
            "PURCHASEDTOCOVER" => {
                std::result::Result::Ok(InvestmentTransactionType::Purchasedtocover)
            }
            "PURCHASETOCLOSE" => {
                std::result::Result::Ok(InvestmentTransactionType::Purchasetoclose)
            }
            "PURCHASETOOPEN" => std::result::Result::Ok(InvestmentTransactionType::Purchasetoopen),
            "REINVESTOFINCOME" => {
                std::result::Result::Ok(InvestmentTransactionType::Reinvestofincome)
            }
            "REPEATPMT" => std::result::Result::Ok(InvestmentTransactionType::Repeatpmt),
            "RETURNOFCAPITAL" => {
                std::result::Result::Ok(InvestmentTransactionType::Returnofcapital)
            }
            "SOLD" => std::result::Result::Ok(InvestmentTransactionType::Sold),
            "SOLDTOCLOSE" => std::result::Result::Ok(InvestmentTransactionType::Soldtoclose),
            "SOLDTOOPEN" => std::result::Result::Ok(InvestmentTransactionType::Soldtoopen),
            "SPLIT" => std::result::Result::Ok(InvestmentTransactionType::Split),
            "SRVCHG" => std::result::Result::Ok(InvestmentTransactionType::Srvchg),
            "STAKED" => std::result::Result::Ok(InvestmentTransactionType::Staked),
            "TRANSFER" => std::result::Result::Ok(InvestmentTransactionType::Transfer),
            "WITHDRAWAL" => std::result::Result::Ok(InvestmentTransactionType::Withdrawal),
            "XFER" => std::result::Result::Ok(InvestmentTransactionType::Xfer),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// A line item within a transaction
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LineItem {
    /// The description of the line item
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// The amount of money attributable to this line item
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,

    /// Check number
    #[serde(rename = "checkNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_number: Option<i32>,

    /// Secondary item description
    #[serde(rename = "memo")]
    #[validate(length(max = 255), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,

    /// A reference number
    #[serde(rename = "reference")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,

    /// Array of image identifiers (unique to transaction) used to retrieve images of check or transaction receipt
    #[serde(rename = "imageIds")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_ids: Option<Vec<String>>,

    /// Links (unique to this Transaction) used to retrieve images of checks or transaction receipts, or invoke other APIs
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink2>>,
}

impl LineItem {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> LineItem {
        LineItem {
            description: None,
            amount: None,
            check_number: None,
            memo: None,
            reference: None,
            image_ids: None,
            links: None,
        }
    }
}

/// Converts the LineItem value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for LineItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            self.check_number.as_ref().map(|check_number| {
                ["checkNumber".to_string(), check_number.to_string()].join(",")
            }),
            self.memo
                .as_ref()
                .map(|memo| ["memo".to_string(), memo.to_string()].join(",")),
            self.reference
                .as_ref()
                .map(|reference| ["reference".to_string(), reference.to_string()].join(",")),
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
            // Skipping links in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a LineItem value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for LineItem {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub description: Vec<String>,
            pub amount: Vec<f64>,
            pub check_number: Vec<i32>,
            pub memo: Vec<String>,
            pub reference: Vec<String>,
            pub image_ids: Vec<Vec<String>>,
            pub links: Vec<Vec<models::HateoasLink2>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing LineItem".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "checkNumber" => intermediate_rep.check_number.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "memo" => intermediate_rep.memo.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "reference" => intermediate_rep.reference.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "imageIds" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineItem"
                                .to_string(),
                        );
                    }
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineItem"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing LineItem".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(LineItem {
            description: intermediate_rep.description.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            check_number: intermediate_rep.check_number.into_iter().next(),
            memo: intermediate_rep.memo.into_iter().next(),
            reference: intermediate_rep.reference.into_iter().next(),
            image_ids: intermediate_rep.image_ids.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<LineItem> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<LineItem>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<LineItem>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for LineItem - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<LineItem> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <LineItem as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into LineItem - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// To which line of business this Account or other entity belongs
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum LineOfBusinessType {
    #[serde(rename = "COMMERCIAL")]
    Commercial,
    #[serde(rename = "CONSUMER")]
    Consumer,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "SMALL_BUSINESS")]
    SmallBusiness,
}

impl validator::Validate for LineOfBusinessType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for LineOfBusinessType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LineOfBusinessType::Commercial => write!(f, "COMMERCIAL"),
            LineOfBusinessType::Consumer => write!(f, "CONSUMER"),
            LineOfBusinessType::Other => write!(f, "OTHER"),
            LineOfBusinessType::SmallBusiness => write!(f, "SMALL_BUSINESS"),
        }
    }
}

impl std::str::FromStr for LineOfBusinessType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "COMMERCIAL" => std::result::Result::Ok(LineOfBusinessType::Commercial),
            "CONSUMER" => std::result::Result::Ok(LineOfBusinessType::Consumer),
            "OTHER" => std::result::Result::Ok(LineOfBusinessType::Other),
            "SMALL_BUSINESS" => std::result::Result::Ok(LineOfBusinessType::SmallBusiness),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// A line of credit account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LineOfCreditAccount {
    #[serde(rename = "accountCategory")]
    pub account_category: crate::types::Object,

    /// Long-term persistent identity of the account, though not an account number. This identity must be unique to the owning institution
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    #[serde(rename = "error")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<models::Error1>,

    /// Account type
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "accountType")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,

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

    /// Unique ID of the marketed product for this account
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

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "accountOpenDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_open_date: Option<chrono::naive::NaiveDate>,

    /// Account closing date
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
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Long-term persistent identity of the parent account. This is used to group accounts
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

    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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

    /// MICR Number
    #[serde(rename = "micrNumber")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub micr_number: Option<String>,

    /// Date that last transaction occurred on account
    #[serde(rename = "lastActivityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity_date: Option<chrono::naive::NaiveDate>,

    /// Long-term persistent identity of rewards program associated with this account
    #[serde(rename = "rewardProgramId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_program_id: Option<String>,

    /// Default is false. If present and true, a call to retrieve transactions will not return any further details about this account. This is an optimization that allows an FDX API server to return transactions and account details in a single call
    #[serde(rename = "transactionsIncluded")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions_included: Option<bool>,

    #[serde(rename = "domicile")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domicile: Option<models::DomicileEntity>,

    /// The Canadian 3-digit Institution (FID) associated with the account number, including leading zeros
    #[serde(rename = "bankInstitutionId")]
    #[validate(
            regex(path = *RE_LINEOFCREDITACCOUNT_BANK_INSTITUTION_ID),
          custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_institution_id: Option<String>,

    /// The Canadian 5-digit Transit number associated with the account number, including leading zeros
    #[serde(rename = "bankTransitId")]
    #[validate(
            regex(path = *RE_LINEOFCREDITACCOUNT_BANK_TRANSIT_ID),
          custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_transit_id: Option<String>,

    /// Payments due on the account
    #[serde(rename = "bills")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bills: Option<Vec<models::Bills>>,

    /// Array of payments scheduled
    #[serde(rename = "scheduledPayments")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_payments: Option<Vec<models::ScheduledPayments>>,

    /// The periodic interest rate on the line of credit
    #[serde(rename = "chargedInterest")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charged_interest: Option<models::InterestRate>,

    /// The date and time that the transaction was added to the server backend systems
    #[serde(rename = "balanceAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_as_of: Option<chrono::DateTime<chrono::Utc>>,

    /// Credit limit
    #[serde(rename = "creditLine")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_line: Option<f64>,

    /// Available credit
    #[serde(rename = "availableCredit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_credit: Option<f64>,

    /// The amount of the next payment. This may differ from `minimumPaymentAmount` if the customer pays more than their minimum or pays out of cycle. This property is deprecated in favor of `amount` in `ScheduledPayments` and will be removed with a future major release
    #[serde(rename = "nextPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_amount: Option<f64>,

    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "nextPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_date: Option<chrono::naive::NaiveDate>,

    /// Principal balance
    #[serde(rename = "principalBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_balance: Option<f64>,

    /// Current balance of the line of credit
    #[serde(rename = "currentBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<f64>,

    /// Minimum payment amount from last statement balance, which is due at `statementAmountDueDate`. Deprecated in favor of `minimumPaymentDue` in `Bills`, will be removed with a future major release
    #[serde(rename = "minimumPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_payment_amount: Option<f64>,

    /// Last payment amount. Deprecated in favor of `lastPaymentAmount` in `Bills`, will be removed with a future major release
    #[serde(rename = "lastPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_amount: Option<f64>,

    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "lastPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::naive::NaiveDate>,

    /// Past Due Amount as it appears on the account. The statement past due amount should be populated in the `Bills` object
    #[serde(rename = "pastDueAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub past_due_amount: Option<f64>,

    /// Final balance amount at end of last statement. Deprecated in favor of `statementBalance` in `Bills`, will be removed with a future major release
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

    /// Annual Percentage Rate for purchases
    #[serde(rename = "purchasesApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchases_apr: Option<f64>,

    /// Annual Percentage Rate for cash advances
    #[serde(rename = "advancesApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advances_apr: Option<f64>,

    /// Annual Percentage Rate for balance transfers
    #[serde(rename = "transfersApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfers_apr: Option<f64>,

    /// Cash advance limit
    #[serde(rename = "cashAdvanceLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_advance_limit: Option<f64>,

    /// Available cash
    #[serde(rename = "availableCash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_cash: Option<f64>,

    /// Finance charges
    #[serde(rename = "financeCharges")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finance_charges: Option<f64>,

    /// Card network, e.g. `VISA`, `MASTERCARD`, `AMERICAN_EXPRESS`, `DISCOVER`, `INTERLINK`, `STAR` etc.
    #[serde(rename = "cardNetwork")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_network: Option<String>,

    /// Any art associated to the card related to the account
    #[serde(rename = "cardArt")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_art: Option<models::CardArt>,

    /// Total balance of cash advances
    #[serde(rename = "cashAdvanceBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_advance_balance: Option<f64>,

    /// Total of all balance transfer amounts
    #[serde(rename = "transferBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_balance: Option<f64>,

    /// Total balance of Post Purchase Installment Loans (PPIL)
    #[serde(rename = "ppilBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ppil_balance: Option<f64>,

    /// If `true`, the account is currently under arbitration
    #[serde(rename = "underArbitration")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub under_arbitration: Option<bool>,

    /// Describes the current fee schedule for the account
    #[serde(rename = "feeSchedule")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_schedule: Option<String>,

    /// Current annual percentage rate (APR) for Post Purchase Installment Loans (PPIL)
    #[serde(rename = "ppilApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ppil_apr: Option<f64>,

    /// Current annual percentage rate (APR) for Balance Transfers
    #[serde(rename = "balanceTransfersApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_transfers_apr: Option<f64>,

    /// Current annual percentage rate (APR) for Target Rate Sales
    #[serde(rename = "targetRateSaleApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_rate_sale_apr: Option<f64>,

    /// Transactions on the line-of-credit account. Deprecated in release V6.3.1 and will be removed in next major release. Transactions are returned in the `searchForAccountTransactions` operation response
    #[serde(rename = "transactions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<Vec<models::LineOfCreditTransaction>>,
}

lazy_static::lazy_static! {
    static ref RE_LINEOFCREDITACCOUNT_BANK_INSTITUTION_ID: regex::Regex = regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_LINEOFCREDITACCOUNT_BANK_TRANSIT_ID: regex::Regex = regex::Regex::new(r"^[0-9]{5}$").unwrap();
}

impl LineOfCreditAccount {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> LineOfCreditAccount {
        LineOfCreditAccount {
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
            bills: None,
            scheduled_payments: None,
            charged_interest: None,
            balance_as_of: None,
            credit_line: None,
            available_credit: None,
            next_payment_amount: None,
            next_payment_date: None,
            principal_balance: None,
            current_balance: None,
            minimum_payment_amount: None,
            last_payment_amount: None,
            last_payment_date: None,
            past_due_amount: None,
            last_stmt_balance: None,
            last_stmt_date: None,
            statement_amount_due_date: None,
            purchases_apr: None,
            advances_apr: None,
            transfers_apr: None,
            cash_advance_limit: None,
            available_cash: None,
            finance_charges: None,
            card_network: None,
            card_art: None,
            cash_advance_balance: None,
            transfer_balance: None,
            ppil_balance: None,
            under_arbitration: None,
            fee_schedule: None,
            ppil_apr: None,
            balance_transfers_apr: None,
            target_rate_sale_apr: None,
            transactions: None,
        }
    }
}

/// Converts the LineOfCreditAccount value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for LineOfCreditAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping accountCategory in query parameter serialization
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            // Skipping error in query parameter serialization
            self.account_type.as_ref().map(|account_type| {
                ["accountType".to_string(), account_type.to_string()].join(",")
            }),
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
            // Skipping status in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            // Skipping accountOpenDate in query parameter serialization

            // Skipping accountCloseDate in query parameter serialization

            // Skipping currency in query parameter serialization

            // Skipping fiAttributes in query parameter serialization
            self.parent_account_id.as_ref().map(|parent_account_id| {
                ["parentAccountId".to_string(), parent_account_id.to_string()].join(",")
            }),
            self.line_of_business.as_ref().map(|line_of_business| {
                ["lineOfBusiness".to_string(), line_of_business.to_string()].join(",")
            }),
            // Skipping lineOfBusinessType in query parameter serialization
            self.routing_transit_number
                .as_ref()
                .map(|routing_transit_number| {
                    [
                        "routingTransitNumber".to_string(),
                        routing_transit_number.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping balanceType in query parameter serialization

            // Skipping contact in query parameter serialization
            self.interest_rate.as_ref().map(|interest_rate| {
                ["interestRate".to_string(), interest_rate.to_string()].join(",")
            }),
            // Skipping interestRateType in query parameter serialization

            // Skipping interestRateAsOf in query parameter serialization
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
            // Skipping billPayStatus in query parameter serialization
            self.micr_number
                .as_ref()
                .map(|micr_number| ["micrNumber".to_string(), micr_number.to_string()].join(",")),
            // Skipping lastActivityDate in query parameter serialization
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
            // Skipping domicile in query parameter serialization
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
            // Skipping bills in query parameter serialization

            // Skipping scheduledPayments in query parameter serialization

            // Skipping chargedInterest in query parameter serialization

            // Skipping balanceAsOf in query parameter serialization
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
            // Skipping nextPaymentDate in query parameter serialization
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
            self.minimum_payment_amount
                .as_ref()
                .map(|minimum_payment_amount| {
                    [
                        "minimumPaymentAmount".to_string(),
                        minimum_payment_amount.to_string(),
                    ]
                    .join(",")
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
            // Skipping lastPaymentDate in query parameter serialization
            self.past_due_amount.as_ref().map(|past_due_amount| {
                ["pastDueAmount".to_string(), past_due_amount.to_string()].join(",")
            }),
            self.last_stmt_balance.as_ref().map(|last_stmt_balance| {
                ["lastStmtBalance".to_string(), last_stmt_balance.to_string()].join(",")
            }),
            // Skipping lastStmtDate in query parameter serialization

            // Skipping statementAmountDueDate in query parameter serialization
            self.purchases_apr.as_ref().map(|purchases_apr| {
                ["purchasesApr".to_string(), purchases_apr.to_string()].join(",")
            }),
            self.advances_apr.as_ref().map(|advances_apr| {
                ["advancesApr".to_string(), advances_apr.to_string()].join(",")
            }),
            self.transfers_apr.as_ref().map(|transfers_apr| {
                ["transfersApr".to_string(), transfers_apr.to_string()].join(",")
            }),
            self.cash_advance_limit.as_ref().map(|cash_advance_limit| {
                [
                    "cashAdvanceLimit".to_string(),
                    cash_advance_limit.to_string(),
                ]
                .join(",")
            }),
            self.available_cash.as_ref().map(|available_cash| {
                ["availableCash".to_string(), available_cash.to_string()].join(",")
            }),
            self.finance_charges.as_ref().map(|finance_charges| {
                ["financeCharges".to_string(), finance_charges.to_string()].join(",")
            }),
            self.card_network.as_ref().map(|card_network| {
                ["cardNetwork".to_string(), card_network.to_string()].join(",")
            }),
            // Skipping cardArt in query parameter serialization
            self.cash_advance_balance
                .as_ref()
                .map(|cash_advance_balance| {
                    [
                        "cashAdvanceBalance".to_string(),
                        cash_advance_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.transfer_balance.as_ref().map(|transfer_balance| {
                ["transferBalance".to_string(), transfer_balance.to_string()].join(",")
            }),
            self.ppil_balance.as_ref().map(|ppil_balance| {
                ["ppilBalance".to_string(), ppil_balance.to_string()].join(",")
            }),
            self.under_arbitration.as_ref().map(|under_arbitration| {
                [
                    "underArbitration".to_string(),
                    under_arbitration.to_string(),
                ]
                .join(",")
            }),
            self.fee_schedule.as_ref().map(|fee_schedule| {
                ["feeSchedule".to_string(), fee_schedule.to_string()].join(",")
            }),
            self.ppil_apr
                .as_ref()
                .map(|ppil_apr| ["ppilApr".to_string(), ppil_apr.to_string()].join(",")),
            self.balance_transfers_apr
                .as_ref()
                .map(|balance_transfers_apr| {
                    [
                        "balanceTransfersApr".to_string(),
                        balance_transfers_apr.to_string(),
                    ]
                    .join(",")
                }),
            self.target_rate_sale_apr
                .as_ref()
                .map(|target_rate_sale_apr| {
                    [
                        "targetRateSaleApr".to_string(),
                        target_rate_sale_apr.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping transactions in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a LineOfCreditAccount value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for LineOfCreditAccount {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_category: Vec<crate::types::Object>,
            pub account_id: Vec<String>,
            pub error: Vec<models::Error1>,
            pub account_type: Vec<String>,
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
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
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
            pub domicile: Vec<models::DomicileEntity>,
            pub bank_institution_id: Vec<String>,
            pub bank_transit_id: Vec<String>,
            pub bills: Vec<Vec<models::Bills>>,
            pub scheduled_payments: Vec<Vec<models::ScheduledPayments>>,
            pub charged_interest: Vec<models::InterestRate>,
            pub balance_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub credit_line: Vec<f64>,
            pub available_credit: Vec<f64>,
            pub next_payment_amount: Vec<f64>,
            pub next_payment_date: Vec<chrono::naive::NaiveDate>,
            pub principal_balance: Vec<f64>,
            pub current_balance: Vec<f64>,
            pub minimum_payment_amount: Vec<f64>,
            pub last_payment_amount: Vec<f64>,
            pub last_payment_date: Vec<chrono::naive::NaiveDate>,
            pub past_due_amount: Vec<f64>,
            pub last_stmt_balance: Vec<f64>,
            pub last_stmt_date: Vec<chrono::naive::NaiveDate>,
            pub statement_amount_due_date: Vec<chrono::naive::NaiveDate>,
            pub purchases_apr: Vec<f64>,
            pub advances_apr: Vec<f64>,
            pub transfers_apr: Vec<f64>,
            pub cash_advance_limit: Vec<f64>,
            pub available_cash: Vec<f64>,
            pub finance_charges: Vec<f64>,
            pub card_network: Vec<String>,
            pub card_art: Vec<models::CardArt>,
            pub cash_advance_balance: Vec<f64>,
            pub transfer_balance: Vec<f64>,
            pub ppil_balance: Vec<f64>,
            pub under_arbitration: Vec<bool>,
            pub fee_schedule: Vec<String>,
            pub ppil_apr: Vec<f64>,
            pub balance_transfers_apr: Vec<f64>,
            pub target_rate_sale_apr: Vec<f64>,
            pub transactions: Vec<Vec<models::LineOfCreditTransaction>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing LineOfCreditAccount".to_string(),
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
                        <models::Error1 as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountType" => intermediate_rep.account_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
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
                    "fiAttributes" => return std::result::Result::Err(
                        "Parsing a container in this style is not supported in LineOfCreditAccount"
                            .to_string(),
                    ),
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
                        <models::DomicileEntity as std::str::FromStr>::from_str(val)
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
                    "bills" => return std::result::Result::Err(
                        "Parsing a container in this style is not supported in LineOfCreditAccount"
                            .to_string(),
                    ),
                    "scheduledPayments" => return std::result::Result::Err(
                        "Parsing a container in this style is not supported in LineOfCreditAccount"
                            .to_string(),
                    ),
                    #[allow(clippy::redundant_clone)]
                    "chargedInterest" => intermediate_rep.charged_interest.push(
                        <models::InterestRate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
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
                    "minimumPaymentAmount" => intermediate_rep.minimum_payment_amount.push(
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
                    "purchasesApr" => intermediate_rep.purchases_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "advancesApr" => intermediate_rep.advances_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transfersApr" => intermediate_rep.transfers_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cashAdvanceLimit" => intermediate_rep.cash_advance_limit.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "availableCash" => intermediate_rep.available_cash.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "financeCharges" => intermediate_rep.finance_charges.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cardNetwork" => intermediate_rep.card_network.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cardArt" => intermediate_rep.card_art.push(
                        <models::CardArt as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cashAdvanceBalance" => intermediate_rep.cash_advance_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferBalance" => intermediate_rep.transfer_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "ppilBalance" => intermediate_rep.ppil_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "underArbitration" => intermediate_rep.under_arbitration.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "feeSchedule" => intermediate_rep.fee_schedule.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "ppilApr" => intermediate_rep.ppil_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceTransfersApr" => intermediate_rep.balance_transfers_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "targetRateSaleApr" => intermediate_rep.target_rate_sale_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "transactions" => return std::result::Result::Err(
                        "Parsing a container in this style is not supported in LineOfCreditAccount"
                            .to_string(),
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing LineOfCreditAccount".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(LineOfCreditAccount {
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in LineOfCreditAccount".to_string())?,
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
            bills: intermediate_rep.bills.into_iter().next(),
            scheduled_payments: intermediate_rep.scheduled_payments.into_iter().next(),
            charged_interest: intermediate_rep.charged_interest.into_iter().next(),
            balance_as_of: intermediate_rep.balance_as_of.into_iter().next(),
            credit_line: intermediate_rep.credit_line.into_iter().next(),
            available_credit: intermediate_rep.available_credit.into_iter().next(),
            next_payment_amount: intermediate_rep.next_payment_amount.into_iter().next(),
            next_payment_date: intermediate_rep.next_payment_date.into_iter().next(),
            principal_balance: intermediate_rep.principal_balance.into_iter().next(),
            current_balance: intermediate_rep.current_balance.into_iter().next(),
            minimum_payment_amount: intermediate_rep.minimum_payment_amount.into_iter().next(),
            last_payment_amount: intermediate_rep.last_payment_amount.into_iter().next(),
            last_payment_date: intermediate_rep.last_payment_date.into_iter().next(),
            past_due_amount: intermediate_rep.past_due_amount.into_iter().next(),
            last_stmt_balance: intermediate_rep.last_stmt_balance.into_iter().next(),
            last_stmt_date: intermediate_rep.last_stmt_date.into_iter().next(),
            statement_amount_due_date: intermediate_rep
                .statement_amount_due_date
                .into_iter()
                .next(),
            purchases_apr: intermediate_rep.purchases_apr.into_iter().next(),
            advances_apr: intermediate_rep.advances_apr.into_iter().next(),
            transfers_apr: intermediate_rep.transfers_apr.into_iter().next(),
            cash_advance_limit: intermediate_rep.cash_advance_limit.into_iter().next(),
            available_cash: intermediate_rep.available_cash.into_iter().next(),
            finance_charges: intermediate_rep.finance_charges.into_iter().next(),
            card_network: intermediate_rep.card_network.into_iter().next(),
            card_art: intermediate_rep.card_art.into_iter().next(),
            cash_advance_balance: intermediate_rep.cash_advance_balance.into_iter().next(),
            transfer_balance: intermediate_rep.transfer_balance.into_iter().next(),
            ppil_balance: intermediate_rep.ppil_balance.into_iter().next(),
            under_arbitration: intermediate_rep.under_arbitration.into_iter().next(),
            fee_schedule: intermediate_rep.fee_schedule.into_iter().next(),
            ppil_apr: intermediate_rep.ppil_apr.into_iter().next(),
            balance_transfers_apr: intermediate_rep.balance_transfers_apr.into_iter().next(),
            target_rate_sale_apr: intermediate_rep.target_rate_sale_apr.into_iter().next(),
            transactions: intermediate_rep.transactions.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<LineOfCreditAccount> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<LineOfCreditAccount>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<LineOfCreditAccount>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for LineOfCreditAccount - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<LineOfCreditAccount> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <LineOfCreditAccount as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into LineOfCreditAccount - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The static terms and conditions data elements for a loan or line of credit account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LineOfCreditAccountTermsAndConditions {
    /// Date that the document or content became effective
    #[serde(rename = "effectiveDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_date: Option<chrono::naive::NaiveDate>,

    /// A terms and conditions clause that requires the parties to resolve their disputes through an arbitration process. If `true`, the terms and conditions have an Arbitration Provision
    #[serde(rename = "arbitrationProvision")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arbitration_provision: Option<bool>,

    /// Fee for replacement of debit or credit card (Rush order?). The value is zero if not charged on this account
    #[serde(rename = "cardReplacementFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_replacement_fee: Option<f64>,

    /// Fee for paper statements. The value is zero if not charged on this account
    #[serde(rename = "paperStatementsFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper_statements_fee: Option<f64>,

    /// Fee for ATM withdrawal or advance in account-holder's own country and currency. The value is zero if not charged on this account
    #[serde(rename = "domesticAtmFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domestic_atm_fee: Option<f64>,

    /// Fee for foreign transaction ATM withdrawal or advance in foreign currency. The value is zero if not charged on this account
    #[serde(rename = "foreignAtmForeignCurrencyAdvanceFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_atm_foreign_currency_advance_fee: Option<f64>,

    /// Fee for foreign transaction ATM withdrawal or advance in US Dollars. The value is zero if not charged on this account
    #[serde(rename = "foreignAtmUsDollarAdvanceFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_atm_us_dollar_advance_fee: Option<f64>,

    /// Fee for foreign transaction purchase in foreign currency. The value is zero if not charged on this account
    #[serde(rename = "foreignPurchaseForeignCurrencyFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_purchase_foreign_currency_fee: Option<f64>,

    /// The various maximum amounts on different types of account transactions
    #[serde(rename = "transactionLimits")]
    #[validate(length(min = 1), nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_limits: Option<Vec<models::TransactionLimit>>,

    /// The promotions originally defined in Terms and Conditions or currently active on the account
    #[serde(rename = "promotions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promotions: Option<Vec<models::Promotion>>,

    /// Array of Financial institution-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Fee for annual membership. The value is zero if not charged on this account
    #[serde(rename = "annualMembershipFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annual_membership_fee: Option<f64>,

    /// Fee for travel membership. The value is zero if not charged on this account
    #[serde(rename = "travelMembershipFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub travel_membership_fee: Option<f64>,

    /// Annual percentage rate (APR) for Purchases
    #[serde(rename = "purchaseApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_apr: Option<f64>,

    /// Fee for convenience checks (per set). The value is zero if not charged on this account
    #[serde(rename = "convenienceChecksFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub convenience_checks_fee: Option<f64>,

    /// Minimum Interest Charge
    #[serde(rename = "minimumInterestCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_interest_charge: Option<f64>,

    /// Penalty annual percentage rate (APR)
    #[serde(rename = "penaltyApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalty_apr: Option<f64>,

    /// Whether or not consumer is paying the penalty annual percentage rate (APR)
    #[serde(rename = "penaltyAprApplies")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalty_apr_applies: Option<bool>,

    /// Fee for a late payment. The value is zero if not charged on this account
    #[serde(rename = "latePaymentFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub late_payment_fee: Option<f64>,

    /// Fee for an overlimit balance. The value is zero if not charged on this account
    #[serde(rename = "overlimitFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlimit_fee: Option<f64>,

    /// Array of all the different categories of balance transfers and cash advances and their associated annual percentage rates (APRs) and fees
    #[serde(rename = "balanceTransfersAndCashAdvances")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_transfers_and_cash_advances: Option<Vec<models::BalanceTransferOrCashAdvance>>,
}

impl LineOfCreditAccountTermsAndConditions {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> LineOfCreditAccountTermsAndConditions {
        LineOfCreditAccountTermsAndConditions {
            effective_date: None,
            arbitration_provision: None,
            card_replacement_fee: Some(0.0),
            paper_statements_fee: Some(0.0),
            domestic_atm_fee: Some(0.0),
            foreign_atm_foreign_currency_advance_fee: Some(0.0),
            foreign_atm_us_dollar_advance_fee: Some(0.0),
            foreign_purchase_foreign_currency_fee: Some(0.0),
            transaction_limits: None,
            promotions: None,
            fi_attributes: None,
            annual_membership_fee: Some(0.0),
            travel_membership_fee: Some(0.0),
            purchase_apr: None,
            convenience_checks_fee: Some(0.0),
            minimum_interest_charge: None,
            penalty_apr: None,
            penalty_apr_applies: None,
            late_payment_fee: Some(0.0),
            overlimit_fee: Some(0.0),
            balance_transfers_and_cash_advances: None,
        }
    }
}

/// Converts the LineOfCreditAccountTermsAndConditions value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for LineOfCreditAccountTermsAndConditions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping effectiveDate in query parameter serialization
            self.arbitration_provision
                .as_ref()
                .map(|arbitration_provision| {
                    [
                        "arbitrationProvision".to_string(),
                        arbitration_provision.to_string(),
                    ]
                    .join(",")
                }),
            self.card_replacement_fee
                .as_ref()
                .map(|card_replacement_fee| {
                    [
                        "cardReplacementFee".to_string(),
                        card_replacement_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.paper_statements_fee
                .as_ref()
                .map(|paper_statements_fee| {
                    [
                        "paperStatementsFee".to_string(),
                        paper_statements_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.domestic_atm_fee.as_ref().map(|domestic_atm_fee| {
                ["domesticAtmFee".to_string(), domestic_atm_fee.to_string()].join(",")
            }),
            self.foreign_atm_foreign_currency_advance_fee.as_ref().map(
                |foreign_atm_foreign_currency_advance_fee| {
                    [
                        "foreignAtmForeignCurrencyAdvanceFee".to_string(),
                        foreign_atm_foreign_currency_advance_fee.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.foreign_atm_us_dollar_advance_fee.as_ref().map(
                |foreign_atm_us_dollar_advance_fee| {
                    [
                        "foreignAtmUsDollarAdvanceFee".to_string(),
                        foreign_atm_us_dollar_advance_fee.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.foreign_purchase_foreign_currency_fee.as_ref().map(
                |foreign_purchase_foreign_currency_fee| {
                    [
                        "foreignPurchaseForeignCurrencyFee".to_string(),
                        foreign_purchase_foreign_currency_fee.to_string(),
                    ]
                    .join(",")
                },
            ),
            // Skipping transactionLimits in query parameter serialization

            // Skipping promotions in query parameter serialization

            // Skipping fiAttributes in query parameter serialization
            self.annual_membership_fee
                .as_ref()
                .map(|annual_membership_fee| {
                    [
                        "annualMembershipFee".to_string(),
                        annual_membership_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.travel_membership_fee
                .as_ref()
                .map(|travel_membership_fee| {
                    [
                        "travelMembershipFee".to_string(),
                        travel_membership_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.purchase_apr.as_ref().map(|purchase_apr| {
                ["purchaseApr".to_string(), purchase_apr.to_string()].join(",")
            }),
            self.convenience_checks_fee
                .as_ref()
                .map(|convenience_checks_fee| {
                    [
                        "convenienceChecksFee".to_string(),
                        convenience_checks_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.minimum_interest_charge
                .as_ref()
                .map(|minimum_interest_charge| {
                    [
                        "minimumInterestCharge".to_string(),
                        minimum_interest_charge.to_string(),
                    ]
                    .join(",")
                }),
            self.penalty_apr
                .as_ref()
                .map(|penalty_apr| ["penaltyApr".to_string(), penalty_apr.to_string()].join(",")),
            self.penalty_apr_applies
                .as_ref()
                .map(|penalty_apr_applies| {
                    [
                        "penaltyAprApplies".to_string(),
                        penalty_apr_applies.to_string(),
                    ]
                    .join(",")
                }),
            self.late_payment_fee.as_ref().map(|late_payment_fee| {
                ["latePaymentFee".to_string(), late_payment_fee.to_string()].join(",")
            }),
            self.overlimit_fee.as_ref().map(|overlimit_fee| {
                ["overlimitFee".to_string(), overlimit_fee.to_string()].join(",")
            }),
            // Skipping balanceTransfersAndCashAdvances in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a LineOfCreditAccountTermsAndConditions value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for LineOfCreditAccountTermsAndConditions {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub effective_date: Vec<chrono::naive::NaiveDate>,
            pub arbitration_provision: Vec<bool>,
            pub card_replacement_fee: Vec<f64>,
            pub paper_statements_fee: Vec<f64>,
            pub domestic_atm_fee: Vec<f64>,
            pub foreign_atm_foreign_currency_advance_fee: Vec<f64>,
            pub foreign_atm_us_dollar_advance_fee: Vec<f64>,
            pub foreign_purchase_foreign_currency_fee: Vec<f64>,
            pub transaction_limits: Vec<Vec<models::TransactionLimit>>,
            pub promotions: Vec<Vec<models::Promotion>>,
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
            pub annual_membership_fee: Vec<f64>,
            pub travel_membership_fee: Vec<f64>,
            pub purchase_apr: Vec<f64>,
            pub convenience_checks_fee: Vec<f64>,
            pub minimum_interest_charge: Vec<f64>,
            pub penalty_apr: Vec<f64>,
            pub penalty_apr_applies: Vec<bool>,
            pub late_payment_fee: Vec<f64>,
            pub overlimit_fee: Vec<f64>,
            pub balance_transfers_and_cash_advances: Vec<Vec<models::BalanceTransferOrCashAdvance>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing LineOfCreditAccountTermsAndConditions"
                            .to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "effectiveDate" => intermediate_rep.effective_date.push(<chrono::naive::NaiveDate as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "arbitrationProvision" => intermediate_rep.arbitration_provision.push(<bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "cardReplacementFee" => intermediate_rep.card_replacement_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "paperStatementsFee" => intermediate_rep.paper_statements_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "domesticAtmFee" => intermediate_rep.domestic_atm_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "foreignAtmForeignCurrencyAdvanceFee" => intermediate_rep.foreign_atm_foreign_currency_advance_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "foreignAtmUsDollarAdvanceFee" => intermediate_rep.foreign_atm_us_dollar_advance_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "foreignPurchaseForeignCurrencyFee" => intermediate_rep.foreign_purchase_foreign_currency_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    "transactionLimits" => return std::result::Result::Err("Parsing a container in this style is not supported in LineOfCreditAccountTermsAndConditions".to_string()),
                    "promotions" => return std::result::Result::Err("Parsing a container in this style is not supported in LineOfCreditAccountTermsAndConditions".to_string()),
                    "fiAttributes" => return std::result::Result::Err("Parsing a container in this style is not supported in LineOfCreditAccountTermsAndConditions".to_string()),
                    #[allow(clippy::redundant_clone)]
                    "annualMembershipFee" => intermediate_rep.annual_membership_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "travelMembershipFee" => intermediate_rep.travel_membership_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "purchaseApr" => intermediate_rep.purchase_apr.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "convenienceChecksFee" => intermediate_rep.convenience_checks_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "minimumInterestCharge" => intermediate_rep.minimum_interest_charge.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "penaltyApr" => intermediate_rep.penalty_apr.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "penaltyAprApplies" => intermediate_rep.penalty_apr_applies.push(<bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "latePaymentFee" => intermediate_rep.late_payment_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "overlimitFee" => intermediate_rep.overlimit_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    "balanceTransfersAndCashAdvances" => return std::result::Result::Err("Parsing a container in this style is not supported in LineOfCreditAccountTermsAndConditions".to_string()),
                    _ => return std::result::Result::Err("Unexpected key while parsing LineOfCreditAccountTermsAndConditions".to_string())
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(LineOfCreditAccountTermsAndConditions {
            effective_date: intermediate_rep.effective_date.into_iter().next(),
            arbitration_provision: intermediate_rep.arbitration_provision.into_iter().next(),
            card_replacement_fee: intermediate_rep.card_replacement_fee.into_iter().next(),
            paper_statements_fee: intermediate_rep.paper_statements_fee.into_iter().next(),
            domestic_atm_fee: intermediate_rep.domestic_atm_fee.into_iter().next(),
            foreign_atm_foreign_currency_advance_fee: intermediate_rep
                .foreign_atm_foreign_currency_advance_fee
                .into_iter()
                .next(),
            foreign_atm_us_dollar_advance_fee: intermediate_rep
                .foreign_atm_us_dollar_advance_fee
                .into_iter()
                .next(),
            foreign_purchase_foreign_currency_fee: intermediate_rep
                .foreign_purchase_foreign_currency_fee
                .into_iter()
                .next(),
            transaction_limits: intermediate_rep.transaction_limits.into_iter().next(),
            promotions: intermediate_rep.promotions.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
            annual_membership_fee: intermediate_rep.annual_membership_fee.into_iter().next(),
            travel_membership_fee: intermediate_rep.travel_membership_fee.into_iter().next(),
            purchase_apr: intermediate_rep.purchase_apr.into_iter().next(),
            convenience_checks_fee: intermediate_rep.convenience_checks_fee.into_iter().next(),
            minimum_interest_charge: intermediate_rep.minimum_interest_charge.into_iter().next(),
            penalty_apr: intermediate_rep.penalty_apr.into_iter().next(),
            penalty_apr_applies: intermediate_rep.penalty_apr_applies.into_iter().next(),
            late_payment_fee: intermediate_rep.late_payment_fee.into_iter().next(),
            overlimit_fee: intermediate_rep.overlimit_fee.into_iter().next(),
            balance_transfers_and_cash_advances: intermediate_rep
                .balance_transfers_and_cash_advances
                .into_iter()
                .next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<LineOfCreditAccountTermsAndConditions> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<LineOfCreditAccountTermsAndConditions>>
    for HeaderValue
{
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<LineOfCreditAccountTermsAndConditions>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for LineOfCreditAccountTermsAndConditions - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue>
    for header::IntoHeaderValue<LineOfCreditAccountTermsAndConditions>
{
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <LineOfCreditAccountTermsAndConditions as std::str::FromStr>::from_str(value)
                {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into LineOfCreditAccountTermsAndConditions - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// A line of credit transaction
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LineOfCreditTransaction {
    /// Corresponds to AccountId in Account
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    /// Long term persistent identity of the transaction (unique to account)
    #[serde(rename = "transactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,

    /// Date and time of current loan balance
    #[serde(rename = "postedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_timestamp: Option<chrono::DateTime<chrono::Utc>>,

    /// The date and time that the transaction was added to the server backend systems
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

    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Links (unique to this transaction) used to retrieve full transaction details or images of checks or transaction receipts
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink2>>,

    #[serde(rename = "accountCategory")]
    pub account_category: crate::types::Object,

    /// For reverse postings, the identity of the transaction being reversed. For the correction transaction, the identity of the reversing post. For credit card posting transactions, the identity of the authorization transaction
    #[serde(rename = "referenceTransactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_transaction_id: Option<String>,

    /// The payment card number (e.g. debit, credit or digital), suitably masked, used to originate the transaction. May differ from primary account number as a secondary or employee card or a one-time use number. This is an optional field and won't be returned for certain types of transactions such as cash or check deposits
    #[serde(rename = "cardNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_number_display: Option<String>,

    /// Secondary transaction description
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
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "foreignCurrency")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_currency: Option<String>,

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

    /// CHECK, WITHDRAWAL, PAYMENT, FEE, ADJUSTMENT, INTEREST, PURCHASE
    #[serde(rename = "transactionType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<models::LineOfCreditTransactionType>,

    /// Check number
    #[serde(rename = "checkNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_number: Option<i32>,

    #[serde(rename = "paymentDetails")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_details: Option<models::PaymentDetailsEntity>,
}

impl LineOfCreditTransaction {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> LineOfCreditTransaction {
        LineOfCreditTransaction {
            account_id: None,
            transaction_id: None,
            posted_timestamp: None,
            transaction_timestamp: None,
            description: None,
            transaction_payee: None,
            debit_credit_memo: None,
            status: None,
            amount: None,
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
            check_number: None,
            payment_details: None,
        }
    }
}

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
            // Skipping postedTimestamp in query parameter serialization

            // Skipping transactionTimestamp in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            // Skipping transactionPayee in query parameter serialization

            // Skipping debitCreditMemo in query parameter serialization

            // Skipping status in query parameter serialization
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            // Skipping fiAttributes in query parameter serialization

            // Skipping links in query parameter serialization

            // Skipping accountCategory in query parameter serialization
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
            self.foreign_currency.as_ref().map(|foreign_currency| {
                ["foreignCurrency".to_string(), foreign_currency.to_string()].join(",")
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
            // Skipping lineItem in query parameter serialization

            // Skipping transactionType in query parameter serialization
            self.check_number.as_ref().map(|check_number| {
                ["checkNumber".to_string(), check_number.to_string()].join(",")
            }),
            // Skipping paymentDetails in query parameter serialization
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
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
            pub links: Vec<Vec<models::HateoasLink2>>,
            pub account_category: Vec<crate::types::Object>,
            pub reference_transaction_id: Vec<String>,
            pub card_number_display: Vec<String>,
            pub memo: Vec<String>,
            pub category: Vec<String>,
            pub sub_category: Vec<String>,
            pub reference: Vec<String>,
            pub foreign_amount: Vec<f64>,
            pub foreign_currency: Vec<String>,
            pub image_ids: Vec<Vec<String>>,
            pub line_item: Vec<Vec<models::LineItem>>,
            pub transaction_type: Vec<models::LineOfCreditTransactionType>,
            pub check_number: Vec<i32>,
            pub payment_details: Vec<models::PaymentDetailsEntity>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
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
                    "accountId" => intermediate_rep.account_id.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "transactionId" => intermediate_rep.transaction_id.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "postedTimestamp" => intermediate_rep.posted_timestamp.push(<chrono::DateTime::<chrono::Utc> as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "transactionTimestamp" => intermediate_rep.transaction_timestamp.push(<chrono::DateTime::<chrono::Utc> as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "transactionPayee" => intermediate_rep.transaction_payee.push(<models::TransactionPayee as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "debitCreditMemo" => intermediate_rep.debit_credit_memo.push(<models::DebitCreditMemo as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "status" => intermediate_rep.status.push(<models::TransactionStatus as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    "fiAttributes" => return std::result::Result::Err("Parsing a container in this style is not supported in LineOfCreditTransaction".to_string()),
                    "links" => return std::result::Result::Err("Parsing a container in this style is not supported in LineOfCreditTransaction".to_string()),
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(<crate::types::Object as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "referenceTransactionId" => intermediate_rep.reference_transaction_id.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "cardNumberDisplay" => intermediate_rep.card_number_display.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "memo" => intermediate_rep.memo.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "category" => intermediate_rep.category.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "subCategory" => intermediate_rep.sub_category.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "reference" => intermediate_rep.reference.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "foreignAmount" => intermediate_rep.foreign_amount.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "foreignCurrency" => intermediate_rep.foreign_currency.push(<String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    "imageIds" => return std::result::Result::Err("Parsing a container in this style is not supported in LineOfCreditTransaction".to_string()),
                    "lineItem" => return std::result::Result::Err("Parsing a container in this style is not supported in LineOfCreditTransaction".to_string()),
                    #[allow(clippy::redundant_clone)]
                    "transactionType" => intermediate_rep.transaction_type.push(<models::LineOfCreditTransactionType as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "checkNumber" => intermediate_rep.check_number.push(<i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "paymentDetails" => intermediate_rep.payment_details.push(<models::PaymentDetailsEntity as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    _ => return std::result::Result::Err("Unexpected key while parsing LineOfCreditTransaction".to_string())
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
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

// Methods for converting between header::IntoHeaderValue<LineOfCreditTransaction> and HeaderValue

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

    /// Long-term persistent identity of the account, though not an account number. This identity must be unique to the owning institution
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    #[serde(rename = "error")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<models::Error1>,

    /// Account type
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "accountType")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,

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

    /// Unique ID of the marketed product for this account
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

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "accountOpenDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_open_date: Option<chrono::naive::NaiveDate>,

    /// Account closing date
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
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Long-term persistent identity of the parent account. This is used to group accounts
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

    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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

    /// MICR Number
    #[serde(rename = "micrNumber")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub micr_number: Option<String>,

    /// Date that last transaction occurred on account
    #[serde(rename = "lastActivityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity_date: Option<chrono::naive::NaiveDate>,

    /// Long-term persistent identity of rewards program associated with this account
    #[serde(rename = "rewardProgramId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_program_id: Option<String>,

    /// Default is false. If present and true, a call to retrieve transactions will not return any further details about this account. This is an optimization that allows an FDX API server to return transactions and account details in a single call
    #[serde(rename = "transactionsIncluded")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions_included: Option<bool>,

    #[serde(rename = "domicile")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domicile: Option<models::DomicileEntity>,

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

    /// As-of date for balances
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

    /// Maturity date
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

    /// Maturity date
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

    /// Maturity date
    #[serde(rename = "lastPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::naive::NaiveDate>,

    /// Maturity date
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

lazy_static::lazy_static! {
    static ref RE_LOANACCOUNT_BANK_INSTITUTION_ID: regex::Regex = regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_LOANACCOUNT_BANK_TRANSIT_ID: regex::Regex = regex::Regex::new(r"^[0-9]{5}$").unwrap();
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
            // Skipping accountCategory in query parameter serialization
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            // Skipping error in query parameter serialization
            self.account_type.as_ref().map(|account_type| {
                ["accountType".to_string(), account_type.to_string()].join(",")
            }),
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
            // Skipping status in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            // Skipping accountOpenDate in query parameter serialization

            // Skipping accountCloseDate in query parameter serialization

            // Skipping currency in query parameter serialization

            // Skipping fiAttributes in query parameter serialization
            self.parent_account_id.as_ref().map(|parent_account_id| {
                ["parentAccountId".to_string(), parent_account_id.to_string()].join(",")
            }),
            self.line_of_business.as_ref().map(|line_of_business| {
                ["lineOfBusiness".to_string(), line_of_business.to_string()].join(",")
            }),
            // Skipping lineOfBusinessType in query parameter serialization
            self.routing_transit_number
                .as_ref()
                .map(|routing_transit_number| {
                    [
                        "routingTransitNumber".to_string(),
                        routing_transit_number.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping balanceType in query parameter serialization

            // Skipping contact in query parameter serialization
            self.interest_rate.as_ref().map(|interest_rate| {
                ["interestRate".to_string(), interest_rate.to_string()].join(",")
            }),
            // Skipping interestRateType in query parameter serialization

            // Skipping interestRateAsOf in query parameter serialization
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
            // Skipping billPayStatus in query parameter serialization
            self.micr_number
                .as_ref()
                .map(|micr_number| ["micrNumber".to_string(), micr_number.to_string()].join(",")),
            // Skipping lastActivityDate in query parameter serialization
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
            // Skipping domicile in query parameter serialization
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
            // Skipping chargedInterest in query parameter serialization
            self.annual_percentage_rate
                .as_ref()
                .map(|annual_percentage_rate| {
                    [
                        "annualPercentageRate".to_string(),
                        annual_percentage_rate.to_string(),
                    ]
                    .join(",")
                }),
            // Skipping balanceAsOf in query parameter serialization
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
            // Skipping originatingDate in query parameter serialization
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
            // Skipping nextPaymentDate in query parameter serialization

            // Skipping paymentFrequency in query parameter serialization

            // Skipping compoundingPeriod in query parameter serialization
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
            // Skipping lastPaymentDate in query parameter serialization

            // Skipping maturityDate in query parameter serialization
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
            // Skipping transactions in query parameter serialization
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
            pub error: Vec<models::Error1>,
            pub account_type: Vec<String>,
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
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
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
            pub domicile: Vec<models::DomicileEntity>,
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

        // Parse into intermediate representation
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
                        <models::Error1 as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountType" => intermediate_rep.account_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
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
                        <models::DomicileEntity as std::str::FromStr>::from_str(val)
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

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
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
            transactions: intermediate_rep.transactions.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<LoanAccount> and HeaderValue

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
    /// Corresponds to AccountId in Account
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    /// Long term persistent identity of the transaction (unique to account)
    #[serde(rename = "transactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,

    /// Date and time of current loan balance
    #[serde(rename = "postedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_timestamp: Option<chrono::DateTime<chrono::Utc>>,

    /// The date and time that the transaction was added to the server backend systems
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

    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Links (unique to this transaction) used to retrieve full transaction details or images of checks or transaction receipts
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink2>>,

    #[serde(rename = "accountCategory")]
    pub account_category: crate::types::Object,

    /// For reverse postings, the identity of the transaction being reversed. For the correction transaction, the identity of the reversing post. For credit card posting transactions, the identity of the authorization transaction
    #[serde(rename = "referenceTransactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_transaction_id: Option<String>,

    /// The payment card number (e.g. debit, credit or digital), suitably masked, used to originate the transaction. May differ from primary account number as a secondary or employee card or a one-time use number. This is an optional field and won't be returned for certain types of transactions such as cash or check deposits
    #[serde(rename = "cardNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_number_display: Option<String>,

    /// Secondary transaction description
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
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "foreignCurrency")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_currency: Option<String>,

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

    #[serde(rename = "paymentDetails")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_details: Option<models::PaymentDetailsEntity1>,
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
            // Skipping postedTimestamp in query parameter serialization

            // Skipping transactionTimestamp in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            // Skipping transactionPayee in query parameter serialization

            // Skipping debitCreditMemo in query parameter serialization

            // Skipping status in query parameter serialization
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            // Skipping fiAttributes in query parameter serialization

            // Skipping links in query parameter serialization

            // Skipping accountCategory in query parameter serialization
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
            self.foreign_currency.as_ref().map(|foreign_currency| {
                ["foreignCurrency".to_string(), foreign_currency.to_string()].join(",")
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
            // Skipping lineItem in query parameter serialization

            // Skipping transactionType in query parameter serialization

            // Skipping paymentDetails in query parameter serialization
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
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
            pub links: Vec<Vec<models::HateoasLink2>>,
            pub account_category: Vec<crate::types::Object>,
            pub reference_transaction_id: Vec<String>,
            pub card_number_display: Vec<String>,
            pub memo: Vec<String>,
            pub category: Vec<String>,
            pub sub_category: Vec<String>,
            pub reference: Vec<String>,
            pub foreign_amount: Vec<f64>,
            pub foreign_currency: Vec<String>,
            pub image_ids: Vec<Vec<String>>,
            pub line_item: Vec<Vec<models::LineItem>>,
            pub transaction_type: Vec<models::LoanTransactionType>,
            pub payment_details: Vec<models::PaymentDetailsEntity1>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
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
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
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
                        <models::PaymentDetailsEntity1 as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing LoanTransaction".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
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

// Methods for converting between header::IntoHeaderValue<LoanTransaction> and HeaderValue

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

    /// As-of date for yield value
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

/// Converts the MutualFundSecurity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for MutualFundSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping securityCategory in query parameter serialization

            // Skipping mutualFundType in query parameter serialization
            self.units_street.as_ref().map(|units_street| {
                ["unitsStreet".to_string(), units_street.to_string()].join(",")
            }),
            self.units_user
                .as_ref()
                .map(|units_user| ["unitsUser".to_string(), units_user.to_string()].join(",")),
            self.reinvest_dividends.as_ref().map(|reinvest_dividends| {
                [
                    "reinvestDividends".to_string(),
                    reinvest_dividends.to_string(),
                ]
                .join(",")
            }),
            self.reinvest_capital_gains
                .as_ref()
                .map(|reinvest_capital_gains| {
                    [
                        "reinvestCapitalGains".to_string(),
                        reinvest_capital_gains.to_string(),
                    ]
                    .join(",")
                }),
            self.r_yield
                .as_ref()
                .map(|r_yield| ["yield".to_string(), r_yield.to_string()].join(",")),
            // Skipping yieldAsOfDate in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a MutualFundSecurity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for MutualFundSecurity {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub security_category: Vec<crate::types::Object>,
            pub mutual_fund_type: Vec<models::MutualFundType>,
            pub units_street: Vec<f64>,
            pub units_user: Vec<f64>,
            pub reinvest_dividends: Vec<bool>,
            pub reinvest_capital_gains: Vec<bool>,
            pub r_yield: Vec<f64>,
            pub yield_as_of_date: Vec<chrono::naive::NaiveDate>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing MutualFundSecurity".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "securityCategory" => intermediate_rep.security_category.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "mutualFundType" => intermediate_rep.mutual_fund_type.push(
                        <models::MutualFundType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unitsStreet" => intermediate_rep.units_street.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unitsUser" => intermediate_rep.units_user.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "reinvestDividends" => intermediate_rep.reinvest_dividends.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "reinvestCapitalGains" => intermediate_rep.reinvest_capital_gains.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "yield" => intermediate_rep.r_yield.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "yieldAsOfDate" => intermediate_rep.yield_as_of_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing MutualFundSecurity".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(MutualFundSecurity {
            security_category: intermediate_rep
                .security_category
                .into_iter()
                .next()
                .ok_or_else(|| "securityCategory missing in MutualFundSecurity".to_string())?,
            mutual_fund_type: intermediate_rep.mutual_fund_type.into_iter().next(),
            units_street: intermediate_rep.units_street.into_iter().next(),
            units_user: intermediate_rep.units_user.into_iter().next(),
            reinvest_dividends: intermediate_rep.reinvest_dividends.into_iter().next(),
            reinvest_capital_gains: intermediate_rep.reinvest_capital_gains.into_iter().next(),
            r_yield: intermediate_rep.r_yield.into_iter().next(),
            yield_as_of_date: intermediate_rep.yield_as_of_date.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<MutualFundSecurity> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<MutualFundSecurity>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<MutualFundSecurity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for MutualFundSecurity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<MutualFundSecurity> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <MutualFundSecurity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into MutualFundSecurity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of a mutual fund
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum MutualFundType {
    #[serde(rename = "CLOSEEND")]
    Closeend,
    #[serde(rename = "OPENEND")]
    Openend,
    #[serde(rename = "OTHER")]
    Other,
}

impl validator::Validate for MutualFundType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for MutualFundType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            MutualFundType::Closeend => write!(f, "CLOSEEND"),
            MutualFundType::Openend => write!(f, "OPENEND"),
            MutualFundType::Other => write!(f, "OTHER"),
        }
    }
}

impl std::str::FromStr for MutualFundType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CLOSEEND" => std::result::Result::Ok(MutualFundType::Closeend),
            "OPENEND" => std::result::Result::Ok(MutualFundType::Openend),
            "OTHER" => std::result::Result::Ok(MutualFundType::Other),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// An open investment transaction order
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct OpenOrder {
    /// Long-term persistent identity of the order. Id for this order transaction
    #[serde(rename = "orderId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<String>,

    /// Unique identifier of security
    #[serde(rename = "securityId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_id: Option<String>,

    /// CINS, CMC, CME, CUSIP, ISIN, ITSA, NASDAQ, SEDOL, SICC, VALOR, WKN
    #[serde(rename = "securityIdType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_id_type: Option<models::SecurityIdType>,

    /// Market symbol
    #[serde(rename = "symbol")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,

    /// Description of order
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Number of units (shares or bonds etc.)
    #[serde(rename = "units")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units: Option<f64>,

    /// Type of order. One of BUY, SELL, BUYTOCOVER, BUYTOOPEN, SELLTOCOVER, SELLTOOPEN,  SELLSHORT, SELLCLOSE
    #[serde(rename = "orderType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_type: Option<models::OrderType>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "orderDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_date: Option<chrono::naive::NaiveDate>,

    /// Unit price
    #[serde(rename = "unitPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price: Option<f64>,

    /// Type of unit. One of SHARES, CURRENCY
    #[serde(rename = "unitType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_type: Option<models::UnitType>,

    /// This order is good for DAY, GOODTILLCANCEL, IMMEDIATE
    #[serde(rename = "orderDuration")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_duration: Option<models::OrderDuration>,

    /// CASH, MARGIN, SHORT, OTHER
    #[serde(rename = "subAccount")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_account: Option<models::SubAccountType>,

    /// Limit price
    #[serde(rename = "limitPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_price: Option<f64>,

    /// Stop price
    #[serde(rename = "stopPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_price: Option<f64>,

    /// For 401(k) accounts, source of money for this order. PRETAX, AFTERTAX, MATCH, PROFITSHARING, ROLLOVER, OTHERVEST, OTHERNONVEST. Default if not present is OTHERNONVEST
    #[serde(rename = "inv401kSource")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inv401k_source: Option<models::Inv401kSourceType>,
}

impl OpenOrder {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> OpenOrder {
        OpenOrder {
            order_id: None,
            security_id: None,
            security_id_type: None,
            symbol: None,
            description: None,
            units: None,
            order_type: None,
            order_date: None,
            unit_price: None,
            unit_type: None,
            order_duration: None,
            sub_account: None,
            limit_price: None,
            stop_price: None,
            inv401k_source: None,
        }
    }
}

/// Converts the OpenOrder value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for OpenOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.order_id
                .as_ref()
                .map(|order_id| ["orderId".to_string(), order_id.to_string()].join(",")),
            self.security_id
                .as_ref()
                .map(|security_id| ["securityId".to_string(), security_id.to_string()].join(",")),
            // Skipping securityIdType in query parameter serialization
            self.symbol
                .as_ref()
                .map(|symbol| ["symbol".to_string(), symbol.to_string()].join(",")),
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.units
                .as_ref()
                .map(|units| ["units".to_string(), units.to_string()].join(",")),
            // Skipping orderType in query parameter serialization

            // Skipping orderDate in query parameter serialization
            self.unit_price
                .as_ref()
                .map(|unit_price| ["unitPrice".to_string(), unit_price.to_string()].join(",")),
            // Skipping unitType in query parameter serialization

            // Skipping orderDuration in query parameter serialization

            // Skipping subAccount in query parameter serialization
            self.limit_price
                .as_ref()
                .map(|limit_price| ["limitPrice".to_string(), limit_price.to_string()].join(",")),
            self.stop_price
                .as_ref()
                .map(|stop_price| ["stopPrice".to_string(), stop_price.to_string()].join(",")),
            // Skipping inv401kSource in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a OpenOrder value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for OpenOrder {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub order_id: Vec<String>,
            pub security_id: Vec<String>,
            pub security_id_type: Vec<models::SecurityIdType>,
            pub symbol: Vec<String>,
            pub description: Vec<String>,
            pub units: Vec<f64>,
            pub order_type: Vec<models::OrderType>,
            pub order_date: Vec<chrono::naive::NaiveDate>,
            pub unit_price: Vec<f64>,
            pub unit_type: Vec<models::UnitType>,
            pub order_duration: Vec<models::OrderDuration>,
            pub sub_account: Vec<models::SubAccountType>,
            pub limit_price: Vec<f64>,
            pub stop_price: Vec<f64>,
            pub inv401k_source: Vec<models::Inv401kSourceType>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing OpenOrder".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "orderId" => intermediate_rep.order_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "securityId" => intermediate_rep.security_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "securityIdType" => intermediate_rep.security_id_type.push(
                        <models::SecurityIdType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "symbol" => intermediate_rep.symbol.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "units" => intermediate_rep.units.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "orderType" => intermediate_rep.order_type.push(
                        <models::OrderType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "orderDate" => intermediate_rep.order_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unitPrice" => intermediate_rep.unit_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unitType" => intermediate_rep.unit_type.push(
                        <models::UnitType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "orderDuration" => intermediate_rep.order_duration.push(
                        <models::OrderDuration as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "subAccount" => intermediate_rep.sub_account.push(
                        <models::SubAccountType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "limitPrice" => intermediate_rep.limit_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "stopPrice" => intermediate_rep.stop_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "inv401kSource" => intermediate_rep.inv401k_source.push(
                        <models::Inv401kSourceType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing OpenOrder".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(OpenOrder {
            order_id: intermediate_rep.order_id.into_iter().next(),
            security_id: intermediate_rep.security_id.into_iter().next(),
            security_id_type: intermediate_rep.security_id_type.into_iter().next(),
            symbol: intermediate_rep.symbol.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            units: intermediate_rep.units.into_iter().next(),
            order_type: intermediate_rep.order_type.into_iter().next(),
            order_date: intermediate_rep.order_date.into_iter().next(),
            unit_price: intermediate_rep.unit_price.into_iter().next(),
            unit_type: intermediate_rep.unit_type.into_iter().next(),
            order_duration: intermediate_rep.order_duration.into_iter().next(),
            sub_account: intermediate_rep.sub_account.into_iter().next(),
            limit_price: intermediate_rep.limit_price.into_iter().next(),
            stop_price: intermediate_rep.stop_price.into_iter().next(),
            inv401k_source: intermediate_rep.inv401k_source.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<OpenOrder> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<OpenOrder>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<OpenOrder>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for OpenOrder - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<OpenOrder> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <OpenOrder as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into OpenOrder - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// An option
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct OptionSecurity {
    #[serde(rename = "securityCategory")]
    pub security_category: crate::types::Object,

    /// How the option is secured. One of NAKED, COVERED
    #[serde(rename = "secured")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secured: Option<models::Secured>,

    /// Option type. One of PUT, CALL
    #[serde(rename = "optionType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_type: Option<models::OptionType>,

    /// Strike price / Unit price
    #[serde(rename = "strikePrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike_price: Option<f64>,

    /// Expiration date of option
    #[serde(rename = "expireDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_date: Option<chrono::naive::NaiveDate>,

    /// Shares per contract
    #[serde(rename = "sharesPerContract")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares_per_contract: Option<f64>,
}

impl OptionSecurity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(security_category: crate::types::Object) -> OptionSecurity {
        OptionSecurity {
            security_category,
            secured: None,
            option_type: None,
            strike_price: None,
            expire_date: None,
            shares_per_contract: None,
        }
    }
}

/// Converts the OptionSecurity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for OptionSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping securityCategory in query parameter serialization

            // Skipping secured in query parameter serialization

            // Skipping optionType in query parameter serialization
            self.strike_price.as_ref().map(|strike_price| {
                ["strikePrice".to_string(), strike_price.to_string()].join(",")
            }),
            // Skipping expireDate in query parameter serialization
            self.shares_per_contract
                .as_ref()
                .map(|shares_per_contract| {
                    [
                        "sharesPerContract".to_string(),
                        shares_per_contract.to_string(),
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

/// Converts Query Parameters representation (style=form, explode=false) to a OptionSecurity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for OptionSecurity {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub security_category: Vec<crate::types::Object>,
            pub secured: Vec<models::Secured>,
            pub option_type: Vec<models::OptionType>,
            pub strike_price: Vec<f64>,
            pub expire_date: Vec<chrono::naive::NaiveDate>,
            pub shares_per_contract: Vec<f64>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing OptionSecurity".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "securityCategory" => intermediate_rep.security_category.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "secured" => intermediate_rep.secured.push(
                        <models::Secured as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "optionType" => intermediate_rep.option_type.push(
                        <models::OptionType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "strikePrice" => intermediate_rep.strike_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "expireDate" => intermediate_rep.expire_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "sharesPerContract" => intermediate_rep.shares_per_contract.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing OptionSecurity".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(OptionSecurity {
            security_category: intermediate_rep
                .security_category
                .into_iter()
                .next()
                .ok_or_else(|| "securityCategory missing in OptionSecurity".to_string())?,
            secured: intermediate_rep.secured.into_iter().next(),
            option_type: intermediate_rep.option_type.into_iter().next(),
            strike_price: intermediate_rep.strike_price.into_iter().next(),
            expire_date: intermediate_rep.expire_date.into_iter().next(),
            shares_per_contract: intermediate_rep.shares_per_contract.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<OptionSecurity> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<OptionSecurity>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<OptionSecurity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for OptionSecurity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<OptionSecurity> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <OptionSecurity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into OptionSecurity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of a stock option
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum OptionType {
    #[serde(rename = "CALL")]
    Call,
    #[serde(rename = "PUT")]
    Put,
}

impl validator::Validate for OptionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for OptionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            OptionType::Call => write!(f, "CALL"),
            OptionType::Put => write!(f, "PUT"),
        }
    }
}

impl std::str::FromStr for OptionType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CALL" => std::result::Result::Ok(OptionType::Call),
            "PUT" => std::result::Result::Ok(OptionType::Put),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The duration of the order
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum OrderDuration {
    #[serde(rename = "DAY")]
    Day,
    #[serde(rename = "GOODTILLCANCEL")]
    Goodtillcancel,
    #[serde(rename = "IMMEDIATE")]
    Immediate,
}

impl validator::Validate for OrderDuration {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for OrderDuration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            OrderDuration::Day => write!(f, "DAY"),
            OrderDuration::Goodtillcancel => write!(f, "GOODTILLCANCEL"),
            OrderDuration::Immediate => write!(f, "IMMEDIATE"),
        }
    }
}

impl std::str::FromStr for OrderDuration {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "DAY" => std::result::Result::Ok(OrderDuration::Day),
            "GOODTILLCANCEL" => std::result::Result::Ok(OrderDuration::Goodtillcancel),
            "IMMEDIATE" => std::result::Result::Ok(OrderDuration::Immediate),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The type of the order
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum OrderType {
    #[serde(rename = "BUY")]
    Buy,
    #[serde(rename = "BUYTOCOVER")]
    Buytocover,
    #[serde(rename = "BUYTOOPEN")]
    Buytoopen,
    #[serde(rename = "SELL")]
    Sell,
    #[serde(rename = "SELLCLOSE")]
    Sellclose,
    #[serde(rename = "SELLSHORT")]
    Sellshort,
    #[serde(rename = "SELLTOCOVER")]
    Selltocover,
    #[serde(rename = "SELLTOOPEN")]
    Selltoopen,
}

impl validator::Validate for OrderType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for OrderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            OrderType::Buy => write!(f, "BUY"),
            OrderType::Buytocover => write!(f, "BUYTOCOVER"),
            OrderType::Buytoopen => write!(f, "BUYTOOPEN"),
            OrderType::Sell => write!(f, "SELL"),
            OrderType::Sellclose => write!(f, "SELLCLOSE"),
            OrderType::Sellshort => write!(f, "SELLSHORT"),
            OrderType::Selltocover => write!(f, "SELLTOCOVER"),
            OrderType::Selltoopen => write!(f, "SELLTOOPEN"),
        }
    }
}

impl std::str::FromStr for OrderType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BUY" => std::result::Result::Ok(OrderType::Buy),
            "BUYTOCOVER" => std::result::Result::Ok(OrderType::Buytocover),
            "BUYTOOPEN" => std::result::Result::Ok(OrderType::Buytoopen),
            "SELL" => std::result::Result::Ok(OrderType::Sell),
            "SELLCLOSE" => std::result::Result::Ok(OrderType::Sellclose),
            "SELLSHORT" => std::result::Result::Ok(OrderType::Sellshort),
            "SELLTOCOVER" => std::result::Result::Ok(OrderType::Selltocover),
            "SELLTOOPEN" => std::result::Result::Ok(OrderType::Selltoopen),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Any other kind of security
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct OtherSecurity {
    #[serde(rename = "securityCategory")]
    pub security_category: crate::types::Object,

    /// Description of other security
    #[serde(rename = "typeDescription")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_description: Option<String>,
}

impl OtherSecurity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(security_category: crate::types::Object) -> OtherSecurity {
        OtherSecurity {
            security_category,
            type_description: None,
        }
    }
}

/// Converts the OtherSecurity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for OtherSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping securityCategory in query parameter serialization
            self.type_description.as_ref().map(|type_description| {
                ["typeDescription".to_string(), type_description.to_string()].join(",")
            }),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a OtherSecurity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for OtherSecurity {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub security_category: Vec<crate::types::Object>,
            pub type_description: Vec<String>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing OtherSecurity".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "securityCategory" => intermediate_rep.security_category.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "typeDescription" => intermediate_rep.type_description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing OtherSecurity".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(OtherSecurity {
            security_category: intermediate_rep
                .security_category
                .into_iter()
                .next()
                .ok_or_else(|| "securityCategory missing in OtherSecurity".to_string())?,
            type_description: intermediate_rep.type_description.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<OtherSecurity> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<OtherSecurity>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<OtherSecurity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for OtherSecurity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<OtherSecurity> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <OtherSecurity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into OtherSecurity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Offset IDs for navigating result sets
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PageMetadata {
    /// Opaque identifier. Does not need to be numeric or have any specific pattern. Deprecated in favor of nextPageKey, will be removed with a future major release
    #[serde(rename = "nextOffset")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<String>,

    /// Opaque identifier. Does not need to be numeric or have any specific pattern. Implementation specific
    #[serde(rename = "nextPageKey")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_key: Option<String>,

    /// Opaque identifier. Does not need to be numeric or have any specific pattern. Deprecated in favor of previousPageKey, will be removed with a future major release
    #[serde(rename = "prevOffset")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_offset: Option<String>,

    /// Opaque identifier. Does not need to be numeric or have any specific pattern. Implementation specific
    #[serde(rename = "previousPageKey")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_page_key: Option<String>,

    /// Total number of elements
    #[serde(rename = "totalElements")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_elements: Option<i32>,
}

impl PageMetadata {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PageMetadata {
        PageMetadata {
            next_offset: None,
            next_page_key: None,
            prev_offset: None,
            previous_page_key: None,
            total_elements: None,
        }
    }
}

/// Converts the PageMetadata value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PageMetadata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.next_offset
                .as_ref()
                .map(|next_offset| ["nextOffset".to_string(), next_offset.to_string()].join(",")),
            self.next_page_key.as_ref().map(|next_page_key| {
                ["nextPageKey".to_string(), next_page_key.to_string()].join(",")
            }),
            self.prev_offset
                .as_ref()
                .map(|prev_offset| ["prevOffset".to_string(), prev_offset.to_string()].join(",")),
            self.previous_page_key.as_ref().map(|previous_page_key| {
                ["previousPageKey".to_string(), previous_page_key.to_string()].join(",")
            }),
            self.total_elements.as_ref().map(|total_elements| {
                ["totalElements".to_string(), total_elements.to_string()].join(",")
            }),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a PageMetadata value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PageMetadata {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub next_offset: Vec<String>,
            pub next_page_key: Vec<String>,
            pub prev_offset: Vec<String>,
            pub previous_page_key: Vec<String>,
            pub total_elements: Vec<i32>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PageMetadata".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "nextOffset" => intermediate_rep.next_offset.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nextPageKey" => intermediate_rep.next_page_key.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "prevOffset" => intermediate_rep.prev_offset.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "previousPageKey" => intermediate_rep.previous_page_key.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "totalElements" => intermediate_rep.total_elements.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PageMetadata".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(PageMetadata {
            next_offset: intermediate_rep.next_offset.into_iter().next(),
            next_page_key: intermediate_rep.next_page_key.into_iter().next(),
            prev_offset: intermediate_rep.prev_offset.into_iter().next(),
            previous_page_key: intermediate_rep.previous_page_key.into_iter().next(),
            total_elements: intermediate_rep.total_elements.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<PageMetadata> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PageMetadata>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<PageMetadata>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PageMetadata - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PageMetadata> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PageMetadata as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PageMetadata - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Resource URLs for navigating result sets
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PageMetadataLinks {
    #[serde(rename = "next")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<models::HateoasLink>,

    #[serde(rename = "prev")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<models::HateoasLink1>,
}

impl PageMetadataLinks {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PageMetadataLinks {
        PageMetadataLinks {
            next: None,
            prev: None,
        }
    }
}

/// Converts the PageMetadataLinks value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PageMetadataLinks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping next in query parameter serialization

            // Skipping prev in query parameter serialization

        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a PageMetadataLinks value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PageMetadataLinks {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub next: Vec<models::HateoasLink>,
            pub prev: Vec<models::HateoasLink1>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PageMetadataLinks".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "next" => intermediate_rep.next.push(
                        <models::HateoasLink as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "prev" => intermediate_rep.prev.push(
                        <models::HateoasLink1 as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PageMetadataLinks".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(PageMetadataLinks {
            next: intermediate_rep.next.into_iter().next(),
            prev: intermediate_rep.prev.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<PageMetadataLinks> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PageMetadataLinks>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<PageMetadataLinks>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PageMetadataLinks - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PageMetadataLinks> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PageMetadataLinks as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PageMetadataLinks - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Breakdown of payment details
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaymentDetailsEntity {
    /// The amount of payment applied to principal
    #[serde(rename = "principalAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_amount: Option<f64>,

    /// The amount of payment applied to interest
    #[serde(rename = "interestAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_amount: Option<f64>,

    /// The amount of payment applied to life/health/accident insurance on the loan
    #[serde(rename = "insuranceAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_amount: Option<f64>,

    /// The amount of payment applied to escrow
    #[serde(rename = "escrowAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escrow_amount: Option<f64>,

    /// The amount of payment applied to PMI
    #[serde(rename = "pmiAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pmi_amount: Option<f64>,

    /// The amount of payment applied to fees
    #[serde(rename = "feesAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fees_amount: Option<f64>,
}

impl PaymentDetailsEntity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaymentDetailsEntity {
        PaymentDetailsEntity {
            principal_amount: None,
            interest_amount: None,
            insurance_amount: None,
            escrow_amount: None,
            pmi_amount: None,
            fees_amount: None,
        }
    }
}

/// Converts the PaymentDetailsEntity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaymentDetailsEntity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.principal_amount.as_ref().map(|principal_amount| {
                ["principalAmount".to_string(), principal_amount.to_string()].join(",")
            }),
            self.interest_amount.as_ref().map(|interest_amount| {
                ["interestAmount".to_string(), interest_amount.to_string()].join(",")
            }),
            self.insurance_amount.as_ref().map(|insurance_amount| {
                ["insuranceAmount".to_string(), insurance_amount.to_string()].join(",")
            }),
            self.escrow_amount.as_ref().map(|escrow_amount| {
                ["escrowAmount".to_string(), escrow_amount.to_string()].join(",")
            }),
            self.pmi_amount
                .as_ref()
                .map(|pmi_amount| ["pmiAmount".to_string(), pmi_amount.to_string()].join(",")),
            self.fees_amount
                .as_ref()
                .map(|fees_amount| ["feesAmount".to_string(), fees_amount.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a PaymentDetailsEntity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaymentDetailsEntity {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub principal_amount: Vec<f64>,
            pub interest_amount: Vec<f64>,
            pub insurance_amount: Vec<f64>,
            pub escrow_amount: Vec<f64>,
            pub pmi_amount: Vec<f64>,
            pub fees_amount: Vec<f64>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaymentDetailsEntity".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "principalAmount" => intermediate_rep.principal_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestAmount" => intermediate_rep.interest_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "insuranceAmount" => intermediate_rep.insurance_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "escrowAmount" => intermediate_rep.escrow_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "pmiAmount" => intermediate_rep.pmi_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "feesAmount" => intermediate_rep.fees_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PaymentDetailsEntity".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(PaymentDetailsEntity {
            principal_amount: intermediate_rep.principal_amount.into_iter().next(),
            interest_amount: intermediate_rep.interest_amount.into_iter().next(),
            insurance_amount: intermediate_rep.insurance_amount.into_iter().next(),
            escrow_amount: intermediate_rep.escrow_amount.into_iter().next(),
            pmi_amount: intermediate_rep.pmi_amount.into_iter().next(),
            fees_amount: intermediate_rep.fees_amount.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<PaymentDetailsEntity> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaymentDetailsEntity>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<PaymentDetailsEntity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaymentDetailsEntity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PaymentDetailsEntity> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaymentDetailsEntity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaymentDetailsEntity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Breakdown of payment details
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaymentDetailsEntity1 {
    /// The amount of payment applied to principal
    #[serde(rename = "principalAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_amount: Option<f64>,

    /// The amount of payment applied to interest
    #[serde(rename = "interestAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_amount: Option<f64>,

    /// The amount of payment applied to life/health/accident insurance on the loan
    #[serde(rename = "insuranceAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_amount: Option<f64>,

    /// The amount of payment applied to escrow
    #[serde(rename = "escrowAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escrow_amount: Option<f64>,

    /// The amount of payment applied to PMI
    #[serde(rename = "pmiAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pmi_amount: Option<f64>,

    /// The amount of payment applied to fees
    #[serde(rename = "feesAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fees_amount: Option<f64>,
}

impl PaymentDetailsEntity1 {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaymentDetailsEntity1 {
        PaymentDetailsEntity1 {
            principal_amount: None,
            interest_amount: None,
            insurance_amount: None,
            escrow_amount: None,
            pmi_amount: None,
            fees_amount: None,
        }
    }
}

/// Converts the PaymentDetailsEntity1 value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaymentDetailsEntity1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.principal_amount.as_ref().map(|principal_amount| {
                ["principalAmount".to_string(), principal_amount.to_string()].join(",")
            }),
            self.interest_amount.as_ref().map(|interest_amount| {
                ["interestAmount".to_string(), interest_amount.to_string()].join(",")
            }),
            self.insurance_amount.as_ref().map(|insurance_amount| {
                ["insuranceAmount".to_string(), insurance_amount.to_string()].join(",")
            }),
            self.escrow_amount.as_ref().map(|escrow_amount| {
                ["escrowAmount".to_string(), escrow_amount.to_string()].join(",")
            }),
            self.pmi_amount
                .as_ref()
                .map(|pmi_amount| ["pmiAmount".to_string(), pmi_amount.to_string()].join(",")),
            self.fees_amount
                .as_ref()
                .map(|fees_amount| ["feesAmount".to_string(), fees_amount.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a PaymentDetailsEntity1 value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaymentDetailsEntity1 {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub principal_amount: Vec<f64>,
            pub interest_amount: Vec<f64>,
            pub insurance_amount: Vec<f64>,
            pub escrow_amount: Vec<f64>,
            pub pmi_amount: Vec<f64>,
            pub fees_amount: Vec<f64>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaymentDetailsEntity1".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "principalAmount" => intermediate_rep.principal_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestAmount" => intermediate_rep.interest_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "insuranceAmount" => intermediate_rep.insurance_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "escrowAmount" => intermediate_rep.escrow_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "pmiAmount" => intermediate_rep.pmi_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "feesAmount" => intermediate_rep.fees_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PaymentDetailsEntity1".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(PaymentDetailsEntity1 {
            principal_amount: intermediate_rep.principal_amount.into_iter().next(),
            interest_amount: intermediate_rep.interest_amount.into_iter().next(),
            insurance_amount: intermediate_rep.insurance_amount.into_iter().next(),
            escrow_amount: intermediate_rep.escrow_amount.into_iter().next(),
            pmi_amount: intermediate_rep.pmi_amount.into_iter().next(),
            fees_amount: intermediate_rep.fees_amount.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<PaymentDetailsEntity1> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaymentDetailsEntity1>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<PaymentDetailsEntity1>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaymentDetailsEntity1 - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PaymentDetailsEntity1> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaymentDetailsEntity1 as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaymentDetailsEntity1 - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The frequency of payments
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PaymentFrequency {
    #[serde(rename = "ANNUALLY")]
    Annually,
    #[serde(rename = "BIWEEKLY")]
    Biweekly,
    #[serde(rename = "DAILY")]
    Daily,
    #[serde(rename = "MONTHLY")]
    Monthly,
    #[serde(rename = "SEMIANNUALLY")]
    Semiannually,
    #[serde(rename = "SEMIMONTHLY")]
    Semimonthly,
    #[serde(rename = "WEEKLY")]
    Weekly,
}

impl validator::Validate for PaymentFrequency {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for PaymentFrequency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PaymentFrequency::Annually => write!(f, "ANNUALLY"),
            PaymentFrequency::Biweekly => write!(f, "BIWEEKLY"),
            PaymentFrequency::Daily => write!(f, "DAILY"),
            PaymentFrequency::Monthly => write!(f, "MONTHLY"),
            PaymentFrequency::Semiannually => write!(f, "SEMIANNUALLY"),
            PaymentFrequency::Semimonthly => write!(f, "SEMIMONTHLY"),
            PaymentFrequency::Weekly => write!(f, "WEEKLY"),
        }
    }
}

impl std::str::FromStr for PaymentFrequency {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUALLY" => std::result::Result::Ok(PaymentFrequency::Annually),
            "BIWEEKLY" => std::result::Result::Ok(PaymentFrequency::Biweekly),
            "DAILY" => std::result::Result::Ok(PaymentFrequency::Daily),
            "MONTHLY" => std::result::Result::Ok(PaymentFrequency::Monthly),
            "SEMIANNUALLY" => std::result::Result::Ok(PaymentFrequency::Semiannually),
            "SEMIMONTHLY" => std::result::Result::Ok(PaymentFrequency::Semimonthly),
            "WEEKLY" => std::result::Result::Ok(PaymentFrequency::Weekly),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Suggested values for Payment Initiation Identifier Type
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PaymentNetworkIdentifierType {
    #[serde(rename = "ACCOUNT_NUMBER")]
    AccountNumber,
    #[serde(rename = "TOKENIZED_ACCOUNT_NUMBER")]
    TokenizedAccountNumber,
}

impl validator::Validate for PaymentNetworkIdentifierType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for PaymentNetworkIdentifierType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PaymentNetworkIdentifierType::AccountNumber => write!(f, "ACCOUNT_NUMBER"),
            PaymentNetworkIdentifierType::TokenizedAccountNumber => {
                write!(f, "TOKENIZED_ACCOUNT_NUMBER")
            }
        }
    }
}

impl std::str::FromStr for PaymentNetworkIdentifierType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ACCOUNT_NUMBER" => {
                std::result::Result::Ok(PaymentNetworkIdentifierType::AccountNumber)
            }
            "TOKENIZED_ACCOUNT_NUMBER" => {
                std::result::Result::Ok(PaymentNetworkIdentifierType::TokenizedAccountNumber)
            }
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// This provides the occurrence-based limits applied to the account within the payment network
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaymentNetworkOccurrenceTransferLimits {
    /// Maximum limit of funds that can be transferred to/from the account using the timeframe limits
    #[serde(rename = "transferMaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_max_amount: Option<f64>,

    /// Remaining value of the maximum limit of funds that can be transferred to/from the account using the timeframe limits
    #[serde(rename = "transferRemainingAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_remaining_amount: Option<f64>,
}

impl PaymentNetworkOccurrenceTransferLimits {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaymentNetworkOccurrenceTransferLimits {
        PaymentNetworkOccurrenceTransferLimits {
            transfer_max_amount: None,
            transfer_remaining_amount: None,
        }
    }
}

/// Converts the PaymentNetworkOccurrenceTransferLimits value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaymentNetworkOccurrenceTransferLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.transfer_max_amount
                .as_ref()
                .map(|transfer_max_amount| {
                    [
                        "transferMaxAmount".to_string(),
                        transfer_max_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.transfer_remaining_amount
                .as_ref()
                .map(|transfer_remaining_amount| {
                    [
                        "transferRemainingAmount".to_string(),
                        transfer_remaining_amount.to_string(),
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

/// Converts Query Parameters representation (style=form, explode=false) to a PaymentNetworkOccurrenceTransferLimits value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaymentNetworkOccurrenceTransferLimits {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub transfer_max_amount: Vec<f64>,
            pub transfer_remaining_amount: Vec<f64>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaymentNetworkOccurrenceTransferLimits"
                            .to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "transferMaxAmount" => intermediate_rep.transfer_max_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferRemainingAmount" => intermediate_rep.transfer_remaining_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PaymentNetworkOccurrenceTransferLimits"
                                .to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(PaymentNetworkOccurrenceTransferLimits {
            transfer_max_amount: intermediate_rep.transfer_max_amount.into_iter().next(),
            transfer_remaining_amount: intermediate_rep
                .transfer_remaining_amount
                .into_iter()
                .next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<PaymentNetworkOccurrenceTransferLimits> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaymentNetworkOccurrenceTransferLimits>>
    for HeaderValue
{
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<PaymentNetworkOccurrenceTransferLimits>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaymentNetworkOccurrenceTransferLimits - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue>
    for header::IntoHeaderValue<PaymentNetworkOccurrenceTransferLimits>
{
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaymentNetworkOccurrenceTransferLimits as std::str::FromStr>::from_str(value)
                {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaymentNetworkOccurrenceTransferLimits - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// This provides the time-based limits applied to the account within the payment network
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaymentNetworkTimeframeTransferLimits {
    /// Date/time at which this timeframe will reset next
    #[serde(rename = "resetsOn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resets_on: Option<chrono::DateTime<chrono::Utc>>,

    /// Maximum limit of funds that can be transferred to/from the account in this timeframe
    #[serde(rename = "transferMaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_max_amount: Option<f64>,

    /// Remaining value of the maximum limit of funds that can be transferred to/from the account in this timeframe
    #[serde(rename = "transferRemainingAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_remaining_amount: Option<f64>,

    /// Maximum number of transfers that can be made in this direction for this timeframe
    #[serde(rename = "maxOccurrence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_occurrence: Option<i32>,

    /// Remaining number of transfers that can be made in this direction for this timeframe
    #[serde(rename = "remainingOccurrence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_occurrence: Option<i32>,
}

impl PaymentNetworkTimeframeTransferLimits {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaymentNetworkTimeframeTransferLimits {
        PaymentNetworkTimeframeTransferLimits {
            resets_on: None,
            transfer_max_amount: None,
            transfer_remaining_amount: None,
            max_occurrence: None,
            remaining_occurrence: None,
        }
    }
}

/// Converts the PaymentNetworkTimeframeTransferLimits value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaymentNetworkTimeframeTransferLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping resetsOn in query parameter serialization
            self.transfer_max_amount
                .as_ref()
                .map(|transfer_max_amount| {
                    [
                        "transferMaxAmount".to_string(),
                        transfer_max_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.transfer_remaining_amount
                .as_ref()
                .map(|transfer_remaining_amount| {
                    [
                        "transferRemainingAmount".to_string(),
                        transfer_remaining_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.max_occurrence.as_ref().map(|max_occurrence| {
                ["maxOccurrence".to_string(), max_occurrence.to_string()].join(",")
            }),
            self.remaining_occurrence
                .as_ref()
                .map(|remaining_occurrence| {
                    [
                        "remainingOccurrence".to_string(),
                        remaining_occurrence.to_string(),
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

/// Converts Query Parameters representation (style=form, explode=false) to a PaymentNetworkTimeframeTransferLimits value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaymentNetworkTimeframeTransferLimits {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub resets_on: Vec<chrono::DateTime<chrono::Utc>>,
            pub transfer_max_amount: Vec<f64>,
            pub transfer_remaining_amount: Vec<f64>,
            pub max_occurrence: Vec<i32>,
            pub remaining_occurrence: Vec<i32>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaymentNetworkTimeframeTransferLimits"
                            .to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "resetsOn" => intermediate_rep.resets_on.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferMaxAmount" => intermediate_rep.transfer_max_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferRemainingAmount" => intermediate_rep.transfer_remaining_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "maxOccurrence" => intermediate_rep.max_occurrence.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "remainingOccurrence" => intermediate_rep.remaining_occurrence.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PaymentNetworkTimeframeTransferLimits"
                                .to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(PaymentNetworkTimeframeTransferLimits {
            resets_on: intermediate_rep.resets_on.into_iter().next(),
            transfer_max_amount: intermediate_rep.transfer_max_amount.into_iter().next(),
            transfer_remaining_amount: intermediate_rep
                .transfer_remaining_amount
                .into_iter()
                .next(),
            max_occurrence: intermediate_rep.max_occurrence.into_iter().next(),
            remaining_occurrence: intermediate_rep.remaining_occurrence.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<PaymentNetworkTimeframeTransferLimits> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaymentNetworkTimeframeTransferLimits>>
    for HeaderValue
{
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<PaymentNetworkTimeframeTransferLimits>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaymentNetworkTimeframeTransferLimits - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue>
    for header::IntoHeaderValue<PaymentNetworkTimeframeTransferLimits>
{
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(value)
                {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaymentNetworkTimeframeTransferLimits - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The transfer amount limits for each timeframe or occurrence
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaymentNetworkTransferLimits {
    /// The transfer limits for the current day
    #[serde(rename = "day")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day: Option<models::PaymentNetworkTimeframeTransferLimits>,

    /// The transfer limits for the current week
    #[serde(rename = "week")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week: Option<models::PaymentNetworkTimeframeTransferLimits>,

    /// The transfer limits for the current month
    #[serde(rename = "month")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub month: Option<models::PaymentNetworkTimeframeTransferLimits>,

    /// The transfer limits for the current year
    #[serde(rename = "year")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<models::PaymentNetworkTimeframeTransferLimits>,

    /// The transfer limits taking effect from all the timeframe limits
    #[serde(rename = "transaction")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction: Option<models::PaymentNetworkOccurrenceTransferLimits>,
}

impl PaymentNetworkTransferLimits {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaymentNetworkTransferLimits {
        PaymentNetworkTransferLimits {
            day: None,
            week: None,
            month: None,
            year: None,
            transaction: None,
        }
    }
}

/// Converts the PaymentNetworkTransferLimits value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaymentNetworkTransferLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping day in query parameter serialization

            // Skipping week in query parameter serialization

            // Skipping month in query parameter serialization

            // Skipping year in query parameter serialization

            // Skipping transaction in query parameter serialization

        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a PaymentNetworkTransferLimits value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaymentNetworkTransferLimits {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub day: Vec<models::PaymentNetworkTimeframeTransferLimits>,
            pub week: Vec<models::PaymentNetworkTimeframeTransferLimits>,
            pub month: Vec<models::PaymentNetworkTimeframeTransferLimits>,
            pub year: Vec<models::PaymentNetworkTimeframeTransferLimits>,
            pub transaction: Vec<models::PaymentNetworkOccurrenceTransferLimits>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaymentNetworkTransferLimits".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "day" => intermediate_rep.day.push(<models::PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "week" => intermediate_rep.week.push(<models::PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "month" => intermediate_rep.month.push(<models::PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "year" => intermediate_rep.year.push(<models::PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "transaction" => intermediate_rep.transaction.push(<models::PaymentNetworkOccurrenceTransferLimits as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    _ => return std::result::Result::Err("Unexpected key while parsing PaymentNetworkTransferLimits".to_string())
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(PaymentNetworkTransferLimits {
            day: intermediate_rep.day.into_iter().next(),
            week: intermediate_rep.week.into_iter().next(),
            month: intermediate_rep.month.into_iter().next(),
            year: intermediate_rep.year.into_iter().next(),
            transaction: intermediate_rep.transaction.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<PaymentNetworkTransferLimits> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaymentNetworkTransferLimits>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<PaymentNetworkTransferLimits>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaymentNetworkTransferLimits - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PaymentNetworkTransferLimits> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaymentNetworkTransferLimits as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaymentNetworkTransferLimits - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Suggested values for Payment Network Type.    | Value | Description |   |-----|-----|   | CA_ACSS | Automated Clearing House Settlement System |   | CA_LVTS | Large-Value Transfer System |   | US_ACH | Automated Clearing House |   | US_CHIPS | Clearinghouse Interbank Payments System |   | US_FEDNOW | Federal Reserve Instant Payment System |   | US_FEDWIRE | Fedwire Funds Service |   | US_RTP | US Real Time Payments System |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PaymentNetworkType {
    #[serde(rename = "CA_ACSS")]
    CaAcss,
    #[serde(rename = "CA_LVTS")]
    CaLvts,
    #[serde(rename = "US_ACH")]
    UsAch,
    #[serde(rename = "US_CHIPS")]
    UsChips,
    #[serde(rename = "US_FEDNOW")]
    UsFednow,
    #[serde(rename = "US_FEDWIRE")]
    UsFedwire,
    #[serde(rename = "US_RTP")]
    UsRtp,
}

impl validator::Validate for PaymentNetworkType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for PaymentNetworkType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PaymentNetworkType::CaAcss => write!(f, "CA_ACSS"),
            PaymentNetworkType::CaLvts => write!(f, "CA_LVTS"),
            PaymentNetworkType::UsAch => write!(f, "US_ACH"),
            PaymentNetworkType::UsChips => write!(f, "US_CHIPS"),
            PaymentNetworkType::UsFednow => write!(f, "US_FEDNOW"),
            PaymentNetworkType::UsFedwire => write!(f, "US_FEDWIRE"),
            PaymentNetworkType::UsRtp => write!(f, "US_RTP"),
        }
    }
}

impl std::str::FromStr for PaymentNetworkType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CA_ACSS" => std::result::Result::Ok(PaymentNetworkType::CaAcss),
            "CA_LVTS" => std::result::Result::Ok(PaymentNetworkType::CaLvts),
            "US_ACH" => std::result::Result::Ok(PaymentNetworkType::UsAch),
            "US_CHIPS" => std::result::Result::Ok(PaymentNetworkType::UsChips),
            "US_FEDNOW" => std::result::Result::Ok(PaymentNetworkType::UsFednow),
            "US_FEDWIRE" => std::result::Result::Ok(PaymentNetworkType::UsFedwire),
            "US_RTP" => std::result::Result::Ok(PaymentNetworkType::UsRtp),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Frequency of annuity payments.    | Value | Description |   |-----|-----|   | ANNUALLY | Paid Annually |   | BIWEEKLY | Paid Bi-weekly |   | DAILY | Paid Daily |   | MONTHLY | Paid Monthly |   | SEMIANNUALLY | Paid Semi-annually |   | SEMIMONTHLY | Paid Semi-monthly |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PayoutMode {
    #[serde(rename = "ANNUALLY")]
    Annually,
    #[serde(rename = "BIWEEKLY")]
    Biweekly,
    #[serde(rename = "DAILY")]
    Daily,
    #[serde(rename = "MONTHLY")]
    Monthly,
    #[serde(rename = "SEMIANNUALLY")]
    Semiannually,
    #[serde(rename = "SEMIMONTHLY")]
    Semimonthly,
    #[serde(rename = "WEEKLY")]
    Weekly,
}

impl validator::Validate for PayoutMode {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for PayoutMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PayoutMode::Annually => write!(f, "ANNUALLY"),
            PayoutMode::Biweekly => write!(f, "BIWEEKLY"),
            PayoutMode::Daily => write!(f, "DAILY"),
            PayoutMode::Monthly => write!(f, "MONTHLY"),
            PayoutMode::Semiannually => write!(f, "SEMIANNUALLY"),
            PayoutMode::Semimonthly => write!(f, "SEMIMONTHLY"),
            PayoutMode::Weekly => write!(f, "WEEKLY"),
        }
    }
}

impl std::str::FromStr for PayoutMode {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUALLY" => std::result::Result::Ok(PayoutMode::Annually),
            "BIWEEKLY" => std::result::Result::Ok(PayoutMode::Biweekly),
            "DAILY" => std::result::Result::Ok(PayoutMode::Daily),
            "MONTHLY" => std::result::Result::Ok(PayoutMode::Monthly),
            "SEMIANNUALLY" => std::result::Result::Ok(PayoutMode::Semiannually),
            "SEMIMONTHLY" => std::result::Result::Ok(PayoutMode::Semimonthly),
            "WEEKLY" => std::result::Result::Ok(PayoutMode::Weekly),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Indicates a type of payout such as immediate or deferred.    | Value | Description |   |-----|-----|   | DEFERRED | Deferred payout starts at a predetermined date in the future |   | IMMEDIATE | Immediate payout begins paying out shortly after the annuity is purchased |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PayoutType {
    #[serde(rename = "DEFERRED")]
    Deferred,
    #[serde(rename = "IMMEDIATE")]
    Immediate,
}

impl validator::Validate for PayoutType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for PayoutType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PayoutType::Deferred => write!(f, "DEFERRED"),
            PayoutType::Immediate => write!(f, "IMMEDIATE"),
        }
    }
}

impl std::str::FromStr for PayoutType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "DEFERRED" => std::result::Result::Ok(PayoutType::Deferred),
            "IMMEDIATE" => std::result::Result::Ok(PayoutType::Immediate),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The source of pension funds
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PensionSource {
    /// Name of the source
    #[serde(rename = "displayName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    /// Benefit Amount
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,

    /// Form of payment
    #[serde(rename = "paymentOption")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_option: Option<String>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "asOfDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of_date: Option<chrono::naive::NaiveDate>,

    /// ANNUALLY, BIWEEKLY, DAILY, MONTHLY, SEMIANNUALLY, SEMIMONTHLY, WEEKLY
    #[serde(rename = "frequency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<models::PaymentFrequency>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "startDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::naive::NaiveDate>,
}

impl PensionSource {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PensionSource {
        PensionSource {
            display_name: None,
            amount: None,
            payment_option: None,
            as_of_date: None,
            frequency: None,
            start_date: None,
        }
    }
}

/// Converts the PensionSource value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PensionSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.display_name.as_ref().map(|display_name| {
                ["displayName".to_string(), display_name.to_string()].join(",")
            }),
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            self.payment_option.as_ref().map(|payment_option| {
                ["paymentOption".to_string(), payment_option.to_string()].join(",")
            }),
            // Skipping asOfDate in query parameter serialization

            // Skipping frequency in query parameter serialization

            // Skipping startDate in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a PensionSource value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PensionSource {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub display_name: Vec<String>,
            pub amount: Vec<f64>,
            pub payment_option: Vec<String>,
            pub as_of_date: Vec<chrono::naive::NaiveDate>,
            pub frequency: Vec<models::PaymentFrequency>,
            pub start_date: Vec<chrono::naive::NaiveDate>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PensionSource".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "displayName" => intermediate_rep.display_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "paymentOption" => intermediate_rep.payment_option.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "asOfDate" => intermediate_rep.as_of_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "frequency" => intermediate_rep.frequency.push(
                        <models::PaymentFrequency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "startDate" => intermediate_rep.start_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PensionSource".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(PensionSource {
            display_name: intermediate_rep.display_name.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            payment_option: intermediate_rep.payment_option.into_iter().next(),
            as_of_date: intermediate_rep.as_of_date.into_iter().next(),
            frequency: intermediate_rep.frequency.into_iter().next(),
            start_date: intermediate_rep.start_date.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<PensionSource> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PensionSource>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<PensionSource>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PensionSource - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PensionSource> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PensionSource as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PensionSource - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The number of modal periods comprising the duration of the certain period of an annuity payout.    | Value | Description |   |-----|-----|   | 5_YEAR | Five year duration |   | 10_YEAR | Ten year duration |   | 20_YEAR | Twenty year duration |   | 30_YEAR | Thirty year duration |   | NONE | Not a Period Certain |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PeriodCertainType {
    #[serde(rename = "5_YEAR")]
    Variant5Year,
    #[serde(rename = "10_YEAR")]
    Variant10Year,
    #[serde(rename = "20_YEAR")]
    Variant20Year,
    #[serde(rename = "30_YEAR")]
    Variant30Year,
    #[serde(rename = "NONE")]
    None,
}

impl validator::Validate for PeriodCertainType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for PeriodCertainType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PeriodCertainType::Variant5Year => write!(f, "5_YEAR"),
            PeriodCertainType::Variant10Year => write!(f, "10_YEAR"),
            PeriodCertainType::Variant20Year => write!(f, "20_YEAR"),
            PeriodCertainType::Variant30Year => write!(f, "30_YEAR"),
            PeriodCertainType::None => write!(f, "NONE"),
        }
    }
}

impl std::str::FromStr for PeriodCertainType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "5_YEAR" => std::result::Result::Ok(PeriodCertainType::Variant5Year),
            "10_YEAR" => std::result::Result::Ok(PeriodCertainType::Variant10Year),
            "20_YEAR" => std::result::Result::Ok(PeriodCertainType::Variant20Year),
            "30_YEAR" => std::result::Result::Ok(PeriodCertainType::Variant30Year),
            "NONE" => std::result::Result::Ok(PeriodCertainType::None),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Distinguishes options in annuity payouts; values are defined by the carrier.    | Value | Description |   |-----|-----|   | FIXED | Payout is based on a guaranteed rate of return by the carrier |   | VARIABLE | Payout is based on the variable performance of the investments the buyer chooses |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PolicyProductType {
    #[serde(rename = "FIXED")]
    Fixed,
    #[serde(rename = "VARIABLE")]
    Variable,
}

impl validator::Validate for PolicyProductType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for PolicyProductType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PolicyProductType::Fixed => write!(f, "FIXED"),
            PolicyProductType::Variable => write!(f, "VARIABLE"),
        }
    }
}

impl std::str::FromStr for PolicyProductType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "FIXED" => std::result::Result::Ok(PolicyProductType::Fixed),
            "VARIABLE" => std::result::Result::Ok(PolicyProductType::Variable),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The status of an insurance policy account.    | Value | Description |   |-----|-----|   | ACTIVE | At least one component of the insurance policy is in force |   | DEATH_CLAIM_PAID | Benefits for a death claim have been settled with the insured |   | DEATH_CLAIM_PENDING | A death claim has been submitted but not yet settled |   | EXPIRED | Nonpayment of premium has exhausted the policy's Grace Period |   | GRACE_PERIOD | A premium is due but before lapse in coverage begins |   | LAPSE_PENDING | After the Grace Period has been exhausted but before final expiration; during Lapse Pending, policy reinstatement may still be possible |   | TERMINATED | Either the insurance company or the insured cancel the coverage of a cancellable insurance policy |   | WAIVER | A premium payment is waived under certain conditions due to a payer benefit clause |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PolicyStatus {
    #[serde(rename = "ACTIVE")]
    Active,
    #[serde(rename = "DEATH_CLAIM_PAID")]
    DeathClaimPaid,
    #[serde(rename = "DEATH_CLAIM_PENDING")]
    DeathClaimPending,
    #[serde(rename = "EXPIRED")]
    Expired,
    #[serde(rename = "GRACE_PERIOD")]
    GracePeriod,
    #[serde(rename = "LAPSE_PENDING")]
    LapsePending,
    #[serde(rename = "TERMINATED")]
    Terminated,
    #[serde(rename = "WAIVER")]
    Waiver,
}

impl validator::Validate for PolicyStatus {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for PolicyStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PolicyStatus::Active => write!(f, "ACTIVE"),
            PolicyStatus::DeathClaimPaid => write!(f, "DEATH_CLAIM_PAID"),
            PolicyStatus::DeathClaimPending => write!(f, "DEATH_CLAIM_PENDING"),
            PolicyStatus::Expired => write!(f, "EXPIRED"),
            PolicyStatus::GracePeriod => write!(f, "GRACE_PERIOD"),
            PolicyStatus::LapsePending => write!(f, "LAPSE_PENDING"),
            PolicyStatus::Terminated => write!(f, "TERMINATED"),
            PolicyStatus::Waiver => write!(f, "WAIVER"),
        }
    }
}

impl std::str::FromStr for PolicyStatus {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ACTIVE" => std::result::Result::Ok(PolicyStatus::Active),
            "DEATH_CLAIM_PAID" => std::result::Result::Ok(PolicyStatus::DeathClaimPaid),
            "DEATH_CLAIM_PENDING" => std::result::Result::Ok(PolicyStatus::DeathClaimPending),
            "EXPIRED" => std::result::Result::Ok(PolicyStatus::Expired),
            "GRACE_PERIOD" => std::result::Result::Ok(PolicyStatus::GracePeriod),
            "LAPSE_PENDING" => std::result::Result::Ok(PolicyStatus::LapsePending),
            "TERMINATED" => std::result::Result::Ok(PolicyStatus::Terminated),
            "WAIVER" => std::result::Result::Ok(PolicyStatus::Waiver),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// An asset allocation with class and percentage
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Portion {
    /// The asset class for this allocation
    #[serde(rename = "assetClass")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_class: Option<models::AssetClass>,

    /// The percentage of this allocation
    #[serde(rename = "percent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<f64>,
}

impl Portion {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Portion {
        Portion {
            asset_class: None,
            percent: None,
        }
    }
}

/// Converts the Portion value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Portion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping assetClass in query parameter serialization
            self.percent
                .as_ref()
                .map(|percent| ["percent".to_string(), percent.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a Portion value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Portion {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub asset_class: Vec<models::AssetClass>,
            pub percent: Vec<f64>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Portion".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "assetClass" => intermediate_rep.asset_class.push(
                        <models::AssetClass as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "percent" => intermediate_rep.percent.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Portion".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Portion {
            asset_class: intermediate_rep.asset_class.into_iter().next(),
            percent: intermediate_rep.percent.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Portion> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Portion>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Portion>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Portion - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Portion> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Portion as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Portion - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of an investment position
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PositionType {
    #[serde(rename = "LONG")]
    Long,
    #[serde(rename = "SHORT")]
    Short,
}

impl validator::Validate for PositionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for PositionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PositionType::Long => write!(f, "LONG"),
            PositionType::Short => write!(f, "SHORT"),
        }
    }
}

impl std::str::FromStr for PositionType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "LONG" => std::result::Result::Ok(PositionType::Long),
            "SHORT" => std::result::Result::Ok(PositionType::Short),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The promotions originally defined in Ts & Cs or currently active for a promotion on a loan or line of credit account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Promotion {
    /// Defined or active Promotion Type
    #[serde(rename = "type")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<String>,

    /// Defined or active Promotion balance
    #[serde(rename = "balance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<f64>,

    /// Current annual percentage rate (APR) for defined or active Promotion
    #[serde(rename = "promotionApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promotion_apr: Option<f64>,

    /// Defined or active Promotion balance subject to Interest Rate
    #[serde(rename = "balanceSubjectToInterestRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_subject_to_interest_rate: Option<f64>,

    /// Defined or active Promotion - Days in Billing Cycle
    #[serde(rename = "daysInBillingCycle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days_in_billing_cycle: Option<i32>,

    /// Defined or active Promotion - Interest Charge
    #[serde(rename = "interestCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_charge: Option<f64>,

    /// Defined or active Promotion - Start Date
    #[serde(rename = "startDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::naive::NaiveDate>,

    /// Defined or active Promotion - End Date
    #[serde(rename = "endDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::naive::NaiveDate>,

    /// Defined or active Promotion -  Transaction Date
    #[serde(rename = "transactionDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_date: Option<chrono::naive::NaiveDate>,

    /// Defined or active Promotion - Special Terms End Date
    #[serde(rename = "specialTermsEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_terms_end_date: Option<chrono::naive::NaiveDate>,

    /// Defined or active Promotion - Balance Subject to Deferred Interest
    #[serde(rename = "balanceSubjectToDeferredInterest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_subject_to_deferred_interest: Option<f64>,

    /// Defined or active Promotion - Deferred Interest Charge
    #[serde(rename = "deferredInterestCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred_interest_charge: Option<f64>,

    /// Defined or active Promotion - Special Terms Balance
    #[serde(rename = "specialTermsBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_terms_balance: Option<f64>,
}

impl Promotion {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Promotion {
        Promotion {
            r_type: None,
            balance: None,
            promotion_apr: None,
            balance_subject_to_interest_rate: None,
            days_in_billing_cycle: None,
            interest_charge: None,
            start_date: None,
            end_date: None,
            transaction_date: None,
            special_terms_end_date: None,
            balance_subject_to_deferred_interest: None,
            deferred_interest_charge: None,
            special_terms_balance: None,
        }
    }
}

/// Converts the Promotion value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Promotion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.r_type
                .as_ref()
                .map(|r_type| ["type".to_string(), r_type.to_string()].join(",")),
            self.balance
                .as_ref()
                .map(|balance| ["balance".to_string(), balance.to_string()].join(",")),
            self.promotion_apr.as_ref().map(|promotion_apr| {
                ["promotionApr".to_string(), promotion_apr.to_string()].join(",")
            }),
            self.balance_subject_to_interest_rate.as_ref().map(
                |balance_subject_to_interest_rate| {
                    [
                        "balanceSubjectToInterestRate".to_string(),
                        balance_subject_to_interest_rate.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.days_in_billing_cycle
                .as_ref()
                .map(|days_in_billing_cycle| {
                    [
                        "daysInBillingCycle".to_string(),
                        days_in_billing_cycle.to_string(),
                    ]
                    .join(",")
                }),
            self.interest_charge.as_ref().map(|interest_charge| {
                ["interestCharge".to_string(), interest_charge.to_string()].join(",")
            }),
            // Skipping startDate in query parameter serialization

            // Skipping endDate in query parameter serialization

            // Skipping transactionDate in query parameter serialization

            // Skipping specialTermsEndDate in query parameter serialization
            self.balance_subject_to_deferred_interest.as_ref().map(
                |balance_subject_to_deferred_interest| {
                    [
                        "balanceSubjectToDeferredInterest".to_string(),
                        balance_subject_to_deferred_interest.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.deferred_interest_charge
                .as_ref()
                .map(|deferred_interest_charge| {
                    [
                        "deferredInterestCharge".to_string(),
                        deferred_interest_charge.to_string(),
                    ]
                    .join(",")
                }),
            self.special_terms_balance
                .as_ref()
                .map(|special_terms_balance| {
                    [
                        "specialTermsBalance".to_string(),
                        special_terms_balance.to_string(),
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

/// Converts Query Parameters representation (style=form, explode=false) to a Promotion value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Promotion {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub r_type: Vec<String>,
            pub balance: Vec<f64>,
            pub promotion_apr: Vec<f64>,
            pub balance_subject_to_interest_rate: Vec<f64>,
            pub days_in_billing_cycle: Vec<i32>,
            pub interest_charge: Vec<f64>,
            pub start_date: Vec<chrono::naive::NaiveDate>,
            pub end_date: Vec<chrono::naive::NaiveDate>,
            pub transaction_date: Vec<chrono::naive::NaiveDate>,
            pub special_terms_end_date: Vec<chrono::naive::NaiveDate>,
            pub balance_subject_to_deferred_interest: Vec<f64>,
            pub deferred_interest_charge: Vec<f64>,
            pub special_terms_balance: Vec<f64>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Promotion".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balance" => intermediate_rep.balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "promotionApr" => intermediate_rep.promotion_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceSubjectToInterestRate" => {
                        intermediate_rep.balance_subject_to_interest_rate.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "daysInBillingCycle" => intermediate_rep.days_in_billing_cycle.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestCharge" => intermediate_rep.interest_charge.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "startDate" => intermediate_rep.start_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "endDate" => intermediate_rep.end_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionDate" => intermediate_rep.transaction_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "specialTermsEndDate" => intermediate_rep.special_terms_end_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceSubjectToDeferredInterest" => {
                        intermediate_rep.balance_subject_to_deferred_interest.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "deferredInterestCharge" => intermediate_rep.deferred_interest_charge.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "specialTermsBalance" => intermediate_rep.special_terms_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Promotion".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Promotion {
            r_type: intermediate_rep.r_type.into_iter().next(),
            balance: intermediate_rep.balance.into_iter().next(),
            promotion_apr: intermediate_rep.promotion_apr.into_iter().next(),
            balance_subject_to_interest_rate: intermediate_rep
                .balance_subject_to_interest_rate
                .into_iter()
                .next(),
            days_in_billing_cycle: intermediate_rep.days_in_billing_cycle.into_iter().next(),
            interest_charge: intermediate_rep.interest_charge.into_iter().next(),
            start_date: intermediate_rep.start_date.into_iter().next(),
            end_date: intermediate_rep.end_date.into_iter().next(),
            transaction_date: intermediate_rep.transaction_date.into_iter().next(),
            special_terms_end_date: intermediate_rep.special_terms_end_date.into_iter().next(),
            balance_subject_to_deferred_interest: intermediate_rep
                .balance_subject_to_deferred_interest
                .into_iter()
                .next(),
            deferred_interest_charge: intermediate_rep.deferred_interest_charge.into_iter().next(),
            special_terms_balance: intermediate_rep.special_terms_balance.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Promotion> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Promotion>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Promotion>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Promotion - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Promotion> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Promotion as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Promotion - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of the reward balance. Example: a reward program awarding \"Stars\" for purchases would use the `POINTS` reward type.   * `CASHBACK`: Rewards balances enumerated using a monetary amount   * `MILES`: Rewards balances enumerated using distance   * `POINTS`: Default when a reward balance is not of type CASHBACK or MILES
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum RewardType {
    #[serde(rename = "CASHBACK")]
    Cashback,
    #[serde(rename = "MILES")]
    Miles,
    #[serde(rename = "POINTS")]
    Points,
}

impl validator::Validate for RewardType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for RewardType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            RewardType::Cashback => write!(f, "CASHBACK"),
            RewardType::Miles => write!(f, "MILES"),
            RewardType::Points => write!(f, "POINTS"),
        }
    }
}

impl std::str::FromStr for RewardType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CASHBACK" => std::result::Result::Ok(RewardType::Cashback),
            "MILES" => std::result::Result::Ok(RewardType::Miles),
            "POINTS" => std::result::Result::Ok(RewardType::Points),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The type of a payment scheduled on the account
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum ScheduledPaymentType {
    #[serde(rename = "AUTOPAY")]
    Autopay,
    #[serde(rename = "ONE_TIME")]
    OneTime,
    #[serde(rename = "REPEATING")]
    Repeating,
}

impl validator::Validate for ScheduledPaymentType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for ScheduledPaymentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            ScheduledPaymentType::Autopay => write!(f, "AUTOPAY"),
            ScheduledPaymentType::OneTime => write!(f, "ONE_TIME"),
            ScheduledPaymentType::Repeating => write!(f, "REPEATING"),
        }
    }
}

impl std::str::FromStr for ScheduledPaymentType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AUTOPAY" => std::result::Result::Ok(ScheduledPaymentType::Autopay),
            "ONE_TIME" => std::result::Result::Ok(ScheduledPaymentType::OneTime),
            "REPEATING" => std::result::Result::Ok(ScheduledPaymentType::Repeating),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The payments scheduled on the account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct ScheduledPayments {
    /// Total payment due or next payment due. Monthly payment due for loans
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,

    /// Assumed retirement date. As of date amount is payable
    #[serde(rename = "date")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<chrono::naive::NaiveDate>,

    /// Type of payment (`AUTOPAY`, `ONE_TIME`, `REPEATING`)
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::ScheduledPaymentType>,

    /// Whether payment is applied to principal or not
    #[serde(rename = "payToPrincipal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_to_principal: Option<bool>,
}

impl ScheduledPayments {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> ScheduledPayments {
        ScheduledPayments {
            amount: None,
            date: None,
            r_type: None,
            pay_to_principal: None,
        }
    }
}

/// Converts the ScheduledPayments value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for ScheduledPayments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            // Skipping date in query parameter serialization

            // Skipping type in query parameter serialization
            self.pay_to_principal.as_ref().map(|pay_to_principal| {
                ["payToPrincipal".to_string(), pay_to_principal.to_string()].join(",")
            }),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a ScheduledPayments value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for ScheduledPayments {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub amount: Vec<f64>,
            pub date: Vec<chrono::naive::NaiveDate>,
            pub r_type: Vec<models::ScheduledPaymentType>,
            pub pay_to_principal: Vec<bool>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing ScheduledPayments".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "date" => intermediate_rep.date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::ScheduledPaymentType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payToPrincipal" => intermediate_rep.pay_to_principal.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing ScheduledPayments".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(ScheduledPayments {
            amount: intermediate_rep.amount.into_iter().next(),
            date: intermediate_rep.date.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            pay_to_principal: intermediate_rep.pay_to_principal.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<ScheduledPayments> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<ScheduledPayments>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<ScheduledPayments>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for ScheduledPayments - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<ScheduledPayments> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <ScheduledPayments as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into ScheduledPayments - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// How the option is secured
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum Secured {
    #[serde(rename = "COVERED")]
    Covered,
    #[serde(rename = "NAKED")]
    Naked,
}

impl validator::Validate for Secured {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for Secured {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Secured::Covered => write!(f, "COVERED"),
            Secured::Naked => write!(f, "NAKED"),
        }
    }
}

impl std::str::FromStr for Secured {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "COVERED" => std::result::Result::Ok(Secured::Covered),
            "NAKED" => std::result::Result::Ok(Secured::Naked),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// A base Security entity which defines the type of this security
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Security {
    /// The main type of this Security
    #[serde(rename = "securityCategory")]
    #[validate(nested)]
    pub security_category: models::SecurityCategory,
}

impl Security {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(security_category: models::SecurityCategory) -> Security {
        Security { security_category }
    }
}

/// Converts the Security value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Security {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping securityCategory in query parameter serialization

        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a Security value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Security {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub security_category: Vec<models::SecurityCategory>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Security".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "securityCategory" => intermediate_rep.security_category.push(
                        <models::SecurityCategory as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Security".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Security {
            security_category: intermediate_rep
                .security_category
                .into_iter()
                .next()
                .ok_or_else(|| "securityCategory missing in Security".to_string())?,
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Security> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Security>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Security>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Security - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Security> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Security as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Security - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of security
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum SecurityCategory {
    #[serde(rename = "DEBT_SECURITY")]
    DebtSecurity,
    #[serde(rename = "MUTUAL_FUND_SECURITY")]
    MutualFundSecurity,
    #[serde(rename = "OPTION_SECURITY")]
    OptionSecurity,
    #[serde(rename = "OTHER_SECURITY")]
    OtherSecurity,
    #[serde(rename = "STOCK_SECURITY")]
    StockSecurity,
    #[serde(rename = "SWEEP_SECURITY")]
    SweepSecurity,
}

impl validator::Validate for SecurityCategory {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for SecurityCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            SecurityCategory::DebtSecurity => write!(f, "DEBT_SECURITY"),
            SecurityCategory::MutualFundSecurity => write!(f, "MUTUAL_FUND_SECURITY"),
            SecurityCategory::OptionSecurity => write!(f, "OPTION_SECURITY"),
            SecurityCategory::OtherSecurity => write!(f, "OTHER_SECURITY"),
            SecurityCategory::StockSecurity => write!(f, "STOCK_SECURITY"),
            SecurityCategory::SweepSecurity => write!(f, "SWEEP_SECURITY"),
        }
    }
}

impl std::str::FromStr for SecurityCategory {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "DEBT_SECURITY" => std::result::Result::Ok(SecurityCategory::DebtSecurity),
            "MUTUAL_FUND_SECURITY" => std::result::Result::Ok(SecurityCategory::MutualFundSecurity),
            "OPTION_SECURITY" => std::result::Result::Ok(SecurityCategory::OptionSecurity),
            "OTHER_SECURITY" => std::result::Result::Ok(SecurityCategory::OtherSecurity),
            "STOCK_SECURITY" => std::result::Result::Ok(SecurityCategory::StockSecurity),
            "SWEEP_SECURITY" => std::result::Result::Ok(SecurityCategory::SweepSecurity),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Unique identifier for a security
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct SecurityId {
    /// Security identifier
    #[serde(rename = "id")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// CINS, CMC, CME, CUSIP, ISIN, ITSA, NASDAQ, SEDOL, SICC, VALOR, WKN
    #[serde(rename = "idType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_type: Option<models::SecurityIdType>,
}

impl SecurityId {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> SecurityId {
        SecurityId {
            id: None,
            id_type: None,
        }
    }
}

/// Converts the SecurityId value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for SecurityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.id
                .as_ref()
                .map(|id| ["id".to_string(), id.to_string()].join(",")),
            // Skipping idType in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a SecurityId value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for SecurityId {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub id: Vec<String>,
            pub id_type: Vec<models::SecurityIdType>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing SecurityId".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "id" => intermediate_rep.id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "idType" => intermediate_rep.id_type.push(
                        <models::SecurityIdType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing SecurityId".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(SecurityId {
            id: intermediate_rep.id.into_iter().next(),
            id_type: intermediate_rep.id_type.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<SecurityId> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<SecurityId>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<SecurityId>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for SecurityId - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<SecurityId> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <SecurityId as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into SecurityId - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The source of the identifier for a security    | Value | Description |   |-----|-----|   | CINS | CUSIP International Numbering System) is a global securities identification numbering system that provides |   | CMC | Coin Market Cap |   | CME | Chicago Mercantile Exchange |   | CUSIP | Committee on Uniform Securities Identification Procedures |   | ISIN | International Securities Identification Number |   | ITSA | International Securities Identification Number Technical Committee |   | NASDAQ | National Association of Securities Dealers Automated Quotations |   | SEDOL | Stock Exchange Daily Official List |   | SICC | Standard Identification Code for Institutional Investment |   | VALOR | SIX Swiss Exchange |   | WKN | Wertpapierkennnummer |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum SecurityIdType {
    #[serde(rename = "CINS")]
    Cins,
    #[serde(rename = "CMC")]
    Cmc,
    #[serde(rename = "CME")]
    Cme,
    #[serde(rename = "CUSIP")]
    Cusip,
    #[serde(rename = "ISIN")]
    Isin,
    #[serde(rename = "ITSA")]
    Itsa,
    #[serde(rename = "NASDAQ")]
    Nasdaq,
    #[serde(rename = "SEDOL")]
    Sedol,
    #[serde(rename = "SICC")]
    Sicc,
    #[serde(rename = "VALOR")]
    Valor,
    #[serde(rename = "WKN")]
    Wkn,
}

impl validator::Validate for SecurityIdType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for SecurityIdType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            SecurityIdType::Cins => write!(f, "CINS"),
            SecurityIdType::Cmc => write!(f, "CMC"),
            SecurityIdType::Cme => write!(f, "CME"),
            SecurityIdType::Cusip => write!(f, "CUSIP"),
            SecurityIdType::Isin => write!(f, "ISIN"),
            SecurityIdType::Itsa => write!(f, "ITSA"),
            SecurityIdType::Nasdaq => write!(f, "NASDAQ"),
            SecurityIdType::Sedol => write!(f, "SEDOL"),
            SecurityIdType::Sicc => write!(f, "SICC"),
            SecurityIdType::Valor => write!(f, "VALOR"),
            SecurityIdType::Wkn => write!(f, "WKN"),
        }
    }
}

impl std::str::FromStr for SecurityIdType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CINS" => std::result::Result::Ok(SecurityIdType::Cins),
            "CMC" => std::result::Result::Ok(SecurityIdType::Cmc),
            "CME" => std::result::Result::Ok(SecurityIdType::Cme),
            "CUSIP" => std::result::Result::Ok(SecurityIdType::Cusip),
            "ISIN" => std::result::Result::Ok(SecurityIdType::Isin),
            "ITSA" => std::result::Result::Ok(SecurityIdType::Itsa),
            "NASDAQ" => std::result::Result::Ok(SecurityIdType::Nasdaq),
            "SEDOL" => std::result::Result::Ok(SecurityIdType::Sedol),
            "SICC" => std::result::Result::Ok(SecurityIdType::Sicc),
            "VALOR" => std::result::Result::Ok(SecurityIdType::Valor),
            "WKN" => std::result::Result::Ok(SecurityIdType::Wkn),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The type of a security    | Value | Description |   |-----|-----|   | BOND | Debt security as a loan to a government, agency or company, repaid with interest |   | DEBT | Any type of security that must be paid back in full along with interest |   | DIGITALASSET | Digital representation of an asset or right that is stored and transferred on a digital network such as the internet or a blockchain |   | MUTUALFUND | Pooled collection of assets invested in stocks, bonds, and other securities |   | OPTION | The right to buy a specific number of stock shares at a pre-set price |   | OTHER | Another type of security not listed here |   | STOCK | A share in the ownership of a company |   | SWEEP | Interest-earning account used to collect low- or non-interest-earning cash at close of day |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum SecurityType {
    #[serde(rename = "BOND")]
    Bond,
    #[serde(rename = "DEBT")]
    Debt,
    #[serde(rename = "DIGITALASSET")]
    Digitalasset,
    #[serde(rename = "MUTUALFUND")]
    Mutualfund,
    #[serde(rename = "OPTION")]
    Option,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "STOCK")]
    Stock,
    #[serde(rename = "SWEEP")]
    Sweep,
}

impl validator::Validate for SecurityType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for SecurityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            SecurityType::Bond => write!(f, "BOND"),
            SecurityType::Debt => write!(f, "DEBT"),
            SecurityType::Digitalasset => write!(f, "DIGITALASSET"),
            SecurityType::Mutualfund => write!(f, "MUTUALFUND"),
            SecurityType::Option => write!(f, "OPTION"),
            SecurityType::Other => write!(f, "OTHER"),
            SecurityType::Stock => write!(f, "STOCK"),
            SecurityType::Sweep => write!(f, "SWEEP"),
        }
    }
}

impl std::str::FromStr for SecurityType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BOND" => std::result::Result::Ok(SecurityType::Bond),
            "DEBT" => std::result::Result::Ok(SecurityType::Debt),
            "DIGITALASSET" => std::result::Result::Ok(SecurityType::Digitalasset),
            "MUTUALFUND" => std::result::Result::Ok(SecurityType::Mutualfund),
            "OPTION" => std::result::Result::Ok(SecurityType::Option),
            "OTHER" => std::result::Result::Ok(SecurityType::Other),
            "STOCK" => std::result::Result::Ok(SecurityType::Stock),
            "SWEEP" => std::result::Result::Ok(SecurityType::Sweep),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// A stock security
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct StockSecurity {
    #[serde(rename = "securityCategory")]
    pub security_category: crate::types::Object,

    /// The units in the FI's street name as a positive quantity
    #[serde(rename = "unitsStreet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units_street: Option<f64>,

    /// The units in user's name directly as a positive quantity
    #[serde(rename = "unitsUser")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units_user: Option<f64>,

    /// Selection to reinvest dividends
    #[serde(rename = "reinvestDividends")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reinvest_dividends: Option<bool>,

    /// COMMON, PREFERRED, CONVERTIBLE, OTHER
    #[serde(rename = "stockType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_type: Option<models::StockType>,

    /// The current yield
    #[serde(rename = "yield")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_yield: Option<f64>,

    /// Yield as-of date
    #[serde(rename = "yieldAsOfDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yield_as_of_date: Option<chrono::naive::NaiveDate>,
}

impl StockSecurity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(security_category: crate::types::Object) -> StockSecurity {
        StockSecurity {
            security_category,
            units_street: None,
            units_user: None,
            reinvest_dividends: None,
            stock_type: None,
            r_yield: None,
            yield_as_of_date: None,
        }
    }
}

/// Converts the StockSecurity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for StockSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping securityCategory in query parameter serialization
            self.units_street.as_ref().map(|units_street| {
                ["unitsStreet".to_string(), units_street.to_string()].join(",")
            }),
            self.units_user
                .as_ref()
                .map(|units_user| ["unitsUser".to_string(), units_user.to_string()].join(",")),
            self.reinvest_dividends.as_ref().map(|reinvest_dividends| {
                [
                    "reinvestDividends".to_string(),
                    reinvest_dividends.to_string(),
                ]
                .join(",")
            }),
            // Skipping stockType in query parameter serialization
            self.r_yield
                .as_ref()
                .map(|r_yield| ["yield".to_string(), r_yield.to_string()].join(",")),
            // Skipping yieldAsOfDate in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a StockSecurity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for StockSecurity {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub security_category: Vec<crate::types::Object>,
            pub units_street: Vec<f64>,
            pub units_user: Vec<f64>,
            pub reinvest_dividends: Vec<bool>,
            pub stock_type: Vec<models::StockType>,
            pub r_yield: Vec<f64>,
            pub yield_as_of_date: Vec<chrono::naive::NaiveDate>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing StockSecurity".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "securityCategory" => intermediate_rep.security_category.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unitsStreet" => intermediate_rep.units_street.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unitsUser" => intermediate_rep.units_user.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "reinvestDividends" => intermediate_rep.reinvest_dividends.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "stockType" => intermediate_rep.stock_type.push(
                        <models::StockType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "yield" => intermediate_rep.r_yield.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "yieldAsOfDate" => intermediate_rep.yield_as_of_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing StockSecurity".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(StockSecurity {
            security_category: intermediate_rep
                .security_category
                .into_iter()
                .next()
                .ok_or_else(|| "securityCategory missing in StockSecurity".to_string())?,
            units_street: intermediate_rep.units_street.into_iter().next(),
            units_user: intermediate_rep.units_user.into_iter().next(),
            reinvest_dividends: intermediate_rep.reinvest_dividends.into_iter().next(),
            stock_type: intermediate_rep.stock_type.into_iter().next(),
            r_yield: intermediate_rep.r_yield.into_iter().next(),
            yield_as_of_date: intermediate_rep.yield_as_of_date.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<StockSecurity> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<StockSecurity>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<StockSecurity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for StockSecurity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<StockSecurity> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <StockSecurity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into StockSecurity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The type of a stock instrument
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum StockType {
    #[serde(rename = "COMMON")]
    Common,
    #[serde(rename = "CONVERTIBLE")]
    Convertible,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "PREFERRED")]
    Preferred,
}

impl validator::Validate for StockType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for StockType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            StockType::Common => write!(f, "COMMON"),
            StockType::Convertible => write!(f, "CONVERTIBLE"),
            StockType::Other => write!(f, "OTHER"),
            StockType::Preferred => write!(f, "PREFERRED"),
        }
    }
}

impl std::str::FromStr for StockType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "COMMON" => std::result::Result::Ok(StockType::Common),
            "CONVERTIBLE" => std::result::Result::Ok(StockType::Convertible),
            "OTHER" => std::result::Result::Ok(StockType::Other),
            "PREFERRED" => std::result::Result::Ok(StockType::Preferred),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The subtype of an account
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum SubAccountType {
    #[serde(rename = "CASH")]
    Cash,
    #[serde(rename = "MARGIN")]
    Margin,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "SHORT")]
    Short,
}

impl validator::Validate for SubAccountType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for SubAccountType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            SubAccountType::Cash => write!(f, "CASH"),
            SubAccountType::Margin => write!(f, "MARGIN"),
            SubAccountType::Other => write!(f, "OTHER"),
            SubAccountType::Short => write!(f, "SHORT"),
        }
    }
}

impl std::str::FromStr for SubAccountType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CASH" => std::result::Result::Ok(SubAccountType::Cash),
            "MARGIN" => std::result::Result::Ok(SubAccountType::Margin),
            "OTHER" => std::result::Result::Ok(SubAccountType::Other),
            "SHORT" => std::result::Result::Ok(SubAccountType::Short),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Block of securities receiving the same tax treatment
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TaxLot {
    /// Lot acquired date
    #[serde(rename = "originalPurchaseDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_purchase_date: Option<chrono::naive::NaiveDate>,

    /// Lot quantity
    #[serde(rename = "quantity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,

    /// Original purchase price
    #[serde(rename = "purchasedPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchased_price: Option<f64>,

    /// Total amount of money spent acquiring this lot including any fees or commission expenses incurred
    #[serde(rename = "costBasis")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_basis: Option<f64>,

    /// Lot market value
    #[serde(rename = "currentValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_value: Option<f64>,

    /// LONG, SHORT
    #[serde(rename = "positionType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position_type: Option<models::PositionType>,
}

impl TaxLot {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TaxLot {
        TaxLot {
            original_purchase_date: None,
            quantity: None,
            purchased_price: None,
            cost_basis: None,
            current_value: None,
            position_type: None,
        }
    }
}

/// Converts the TaxLot value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TaxLot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping originalPurchaseDate in query parameter serialization
            self.quantity
                .as_ref()
                .map(|quantity| ["quantity".to_string(), quantity.to_string()].join(",")),
            self.purchased_price.as_ref().map(|purchased_price| {
                ["purchasedPrice".to_string(), purchased_price.to_string()].join(",")
            }),
            self.cost_basis
                .as_ref()
                .map(|cost_basis| ["costBasis".to_string(), cost_basis.to_string()].join(",")),
            self.current_value.as_ref().map(|current_value| {
                ["currentValue".to_string(), current_value.to_string()].join(",")
            }),
            // Skipping positionType in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a TaxLot value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TaxLot {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub original_purchase_date: Vec<chrono::naive::NaiveDate>,
            pub quantity: Vec<f64>,
            pub purchased_price: Vec<f64>,
            pub cost_basis: Vec<f64>,
            pub current_value: Vec<f64>,
            pub position_type: Vec<models::PositionType>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TaxLot".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "originalPurchaseDate" => intermediate_rep.original_purchase_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "quantity" => intermediate_rep.quantity.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "purchasedPrice" => intermediate_rep.purchased_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "costBasis" => intermediate_rep.cost_basis.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentValue" => intermediate_rep.current_value.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "positionType" => intermediate_rep.position_type.push(
                        <models::PositionType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TaxLot".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(TaxLot {
            original_purchase_date: intermediate_rep.original_purchase_date.into_iter().next(),
            quantity: intermediate_rep.quantity.into_iter().next(),
            purchased_price: intermediate_rep.purchased_price.into_iter().next(),
            cost_basis: intermediate_rep.cost_basis.into_iter().next(),
            current_value: intermediate_rep.current_value.into_iter().next(),
            position_type: intermediate_rep.position_type.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<TaxLot> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TaxLot>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<TaxLot>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TaxLot - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TaxLot> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TaxLot as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TaxLot - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Standard for international phone numbers
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TelephoneNumber {
    /// Purpose of the phone number: HOME, BUSINESS, PERSONAL, FAX, or BOTH. BOTH indicates number is used for both HOME and BUSINESS purposes. `CELL` value is deprecated in v6.3, replaced as a `network` value
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "type")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<String>,

    /// Country calling codes defined by ITU-T recommendations E.123 and E.164, such as '+1' for United States and Canada, see [List_of_country_calling_codes](https://en.wikipedia.org/wiki/List_of_country_calling_codes)
    #[serde(rename = "country")]
    #[validate(
            length(min = 1, max = 4),
            regex(path = *RE_TELEPHONENUMBER_COUNTRY),
          custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,

    /// Telephone subscriber number defined by ITU-T recommendation E.164
    #[serde(rename = "number")]
    #[validate(
            length(max = 15),
            regex(path = *RE_TELEPHONENUMBER_NUMBER),
          custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,

    /// The network technology used for this telephone. One of CELLULAR, LANDLINE, PAGER, SATELLITE, or VOIP
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "network")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,

    /// Whether this is the primary and first telephone number to call
    #[serde(rename = "primary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
}

lazy_static::lazy_static! {
    static ref RE_TELEPHONENUMBER_COUNTRY: regex::Regex = regex::Regex::new(r"^\\+?[1-9][0-9]{0,2}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_TELEPHONENUMBER_NUMBER: regex::Regex = regex::Regex::new(r"\\d+").unwrap();
}

impl TelephoneNumber {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TelephoneNumber {
        TelephoneNumber {
            r_type: None,
            country: None,
            number: None,
            network: None,
            primary: None,
        }
    }
}

/// Converts the TelephoneNumber value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TelephoneNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.r_type
                .as_ref()
                .map(|r_type| ["type".to_string(), r_type.to_string()].join(",")),
            self.country
                .as_ref()
                .map(|country| ["country".to_string(), country.to_string()].join(",")),
            self.number
                .as_ref()
                .map(|number| ["number".to_string(), number.to_string()].join(",")),
            self.network
                .as_ref()
                .map(|network| ["network".to_string(), network.to_string()].join(",")),
            self.primary
                .as_ref()
                .map(|primary| ["primary".to_string(), primary.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a TelephoneNumber value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TelephoneNumber {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub r_type: Vec<String>,
            pub country: Vec<String>,
            pub number: Vec<String>,
            pub network: Vec<String>,
            pub primary: Vec<bool>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TelephoneNumber".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "country" => intermediate_rep.country.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "number" => intermediate_rep.number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "network" => intermediate_rep.network.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "primary" => intermediate_rep.primary.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TelephoneNumber".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(TelephoneNumber {
            r_type: intermediate_rep.r_type.into_iter().next(),
            country: intermediate_rep.country.into_iter().next(),
            number: intermediate_rep.number.into_iter().next(),
            network: intermediate_rep.network.into_iter().next(),
            primary: intermediate_rep.primary.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<TelephoneNumber> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TelephoneNumber>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<TelephoneNumber>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TelephoneNumber - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TelephoneNumber> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TelephoneNumber as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TelephoneNumber - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Phone number of the payee who received the payment
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TelephoneNumber1 {
    /// Purpose of the phone number: HOME, BUSINESS, PERSONAL, FAX, or BOTH. BOTH indicates number is used for both HOME and BUSINESS purposes. `CELL` value is deprecated in v6.3, replaced as a `network` value
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "type")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<String>,

    /// Country calling codes defined by ITU-T recommendations E.123 and E.164, such as '+1' for United States and Canada, see [List_of_country_calling_codes](https://en.wikipedia.org/wiki/List_of_country_calling_codes)
    #[serde(rename = "country")]
    #[validate(
            length(min = 1, max = 4),
            regex(path = *RE_TELEPHONENUMBER1_COUNTRY),
          custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,

    /// Telephone subscriber number defined by ITU-T recommendation E.164
    #[serde(rename = "number")]
    #[validate(
            length(max = 15),
            regex(path = *RE_TELEPHONENUMBER1_NUMBER),
          custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,

    /// The network technology used for this telephone. One of CELLULAR, LANDLINE, PAGER, SATELLITE, or VOIP
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "network")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,

    /// Whether this is the primary and first telephone number to call
    #[serde(rename = "primary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
}

lazy_static::lazy_static! {
    static ref RE_TELEPHONENUMBER1_COUNTRY: regex::Regex = regex::Regex::new(r"^\\+?[1-9][0-9]{0,2}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_TELEPHONENUMBER1_NUMBER: regex::Regex = regex::Regex::new(r"\\d+").unwrap();
}

impl TelephoneNumber1 {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TelephoneNumber1 {
        TelephoneNumber1 {
            r_type: None,
            country: None,
            number: None,
            network: None,
            primary: None,
        }
    }
}

/// Converts the TelephoneNumber1 value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TelephoneNumber1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.r_type
                .as_ref()
                .map(|r_type| ["type".to_string(), r_type.to_string()].join(",")),
            self.country
                .as_ref()
                .map(|country| ["country".to_string(), country.to_string()].join(",")),
            self.number
                .as_ref()
                .map(|number| ["number".to_string(), number.to_string()].join(",")),
            self.network
                .as_ref()
                .map(|network| ["network".to_string(), network.to_string()].join(",")),
            self.primary
                .as_ref()
                .map(|primary| ["primary".to_string(), primary.to_string()].join(",")),
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a TelephoneNumber1 value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TelephoneNumber1 {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub r_type: Vec<String>,
            pub country: Vec<String>,
            pub number: Vec<String>,
            pub network: Vec<String>,
            pub primary: Vec<bool>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TelephoneNumber1".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "country" => intermediate_rep.country.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "number" => intermediate_rep.number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "network" => intermediate_rep.network.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "primary" => intermediate_rep.primary.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TelephoneNumber1".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(TelephoneNumber1 {
            r_type: intermediate_rep.r_type.into_iter().next(),
            country: intermediate_rep.country.into_iter().next(),
            number: intermediate_rep.number.into_iter().next(),
            network: intermediate_rep.network.into_iter().next(),
            primary: intermediate_rep.primary.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<TelephoneNumber1> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TelephoneNumber1>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<TelephoneNumber1>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TelephoneNumber1 - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TelephoneNumber1> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TelephoneNumber1 as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TelephoneNumber1 - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Base response entity for terms and conditions data elements shared among account types
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TermsAndConditionsCommon {
    /// Date that the document or content became effective
    #[serde(rename = "effectiveDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_date: Option<chrono::naive::NaiveDate>,

    /// A terms and conditions clause that requires the parties to resolve their disputes through an arbitration process. If `true`, the terms and conditions have an Arbitration Provision
    #[serde(rename = "arbitrationProvision")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arbitration_provision: Option<bool>,

    /// Fee for replacement of debit or credit card (Rush order?). The value is zero if not charged on this account
    #[serde(rename = "cardReplacementFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_replacement_fee: Option<f64>,

    /// Fee for paper statements. The value is zero if not charged on this account
    #[serde(rename = "paperStatementsFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper_statements_fee: Option<f64>,

    /// Fee for ATM withdrawal or advance in account-holder's own country and currency. The value is zero if not charged on this account
    #[serde(rename = "domesticAtmFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domestic_atm_fee: Option<f64>,

    /// Fee for foreign transaction ATM withdrawal or advance in foreign currency. The value is zero if not charged on this account
    #[serde(rename = "foreignAtmForeignCurrencyAdvanceFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_atm_foreign_currency_advance_fee: Option<f64>,

    /// Fee for foreign transaction ATM withdrawal or advance in US Dollars. The value is zero if not charged on this account
    #[serde(rename = "foreignAtmUsDollarAdvanceFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_atm_us_dollar_advance_fee: Option<f64>,

    /// Fee for foreign transaction purchase in foreign currency. The value is zero if not charged on this account
    #[serde(rename = "foreignPurchaseForeignCurrencyFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_purchase_foreign_currency_fee: Option<f64>,

    /// The various maximum amounts on different types of account transactions
    #[serde(rename = "transactionLimits")]
    #[validate(length(min = 1), nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_limits: Option<Vec<models::TransactionLimit>>,

    /// The promotions originally defined in Terms and Conditions or currently active on the account
    #[serde(rename = "promotions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promotions: Option<Vec<models::Promotion>>,

    /// Array of Financial institution-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,
}

impl TermsAndConditionsCommon {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TermsAndConditionsCommon {
        TermsAndConditionsCommon {
            effective_date: None,
            arbitration_provision: None,
            card_replacement_fee: Some(0.0),
            paper_statements_fee: Some(0.0),
            domestic_atm_fee: Some(0.0),
            foreign_atm_foreign_currency_advance_fee: Some(0.0),
            foreign_atm_us_dollar_advance_fee: Some(0.0),
            foreign_purchase_foreign_currency_fee: Some(0.0),
            transaction_limits: None,
            promotions: None,
            fi_attributes: None,
        }
    }
}

/// Converts the TermsAndConditionsCommon value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TermsAndConditionsCommon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping effectiveDate in query parameter serialization
            self.arbitration_provision
                .as_ref()
                .map(|arbitration_provision| {
                    [
                        "arbitrationProvision".to_string(),
                        arbitration_provision.to_string(),
                    ]
                    .join(",")
                }),
            self.card_replacement_fee
                .as_ref()
                .map(|card_replacement_fee| {
                    [
                        "cardReplacementFee".to_string(),
                        card_replacement_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.paper_statements_fee
                .as_ref()
                .map(|paper_statements_fee| {
                    [
                        "paperStatementsFee".to_string(),
                        paper_statements_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.domestic_atm_fee.as_ref().map(|domestic_atm_fee| {
                ["domesticAtmFee".to_string(), domestic_atm_fee.to_string()].join(",")
            }),
            self.foreign_atm_foreign_currency_advance_fee.as_ref().map(
                |foreign_atm_foreign_currency_advance_fee| {
                    [
                        "foreignAtmForeignCurrencyAdvanceFee".to_string(),
                        foreign_atm_foreign_currency_advance_fee.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.foreign_atm_us_dollar_advance_fee.as_ref().map(
                |foreign_atm_us_dollar_advance_fee| {
                    [
                        "foreignAtmUsDollarAdvanceFee".to_string(),
                        foreign_atm_us_dollar_advance_fee.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.foreign_purchase_foreign_currency_fee.as_ref().map(
                |foreign_purchase_foreign_currency_fee| {
                    [
                        "foreignPurchaseForeignCurrencyFee".to_string(),
                        foreign_purchase_foreign_currency_fee.to_string(),
                    ]
                    .join(",")
                },
            ),
            // Skipping transactionLimits in query parameter serialization

            // Skipping promotions in query parameter serialization

            // Skipping fiAttributes in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a TermsAndConditionsCommon value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TermsAndConditionsCommon {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub effective_date: Vec<chrono::naive::NaiveDate>,
            pub arbitration_provision: Vec<bool>,
            pub card_replacement_fee: Vec<f64>,
            pub paper_statements_fee: Vec<f64>,
            pub domestic_atm_fee: Vec<f64>,
            pub foreign_atm_foreign_currency_advance_fee: Vec<f64>,
            pub foreign_atm_us_dollar_advance_fee: Vec<f64>,
            pub foreign_purchase_foreign_currency_fee: Vec<f64>,
            pub transaction_limits: Vec<Vec<models::TransactionLimit>>,
            pub promotions: Vec<Vec<models::Promotion>>,
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TermsAndConditionsCommon".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "effectiveDate" => intermediate_rep.effective_date.push(<chrono::naive::NaiveDate as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "arbitrationProvision" => intermediate_rep.arbitration_provision.push(<bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "cardReplacementFee" => intermediate_rep.card_replacement_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "paperStatementsFee" => intermediate_rep.paper_statements_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "domesticAtmFee" => intermediate_rep.domestic_atm_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "foreignAtmForeignCurrencyAdvanceFee" => intermediate_rep.foreign_atm_foreign_currency_advance_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "foreignAtmUsDollarAdvanceFee" => intermediate_rep.foreign_atm_us_dollar_advance_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    #[allow(clippy::redundant_clone)]
                    "foreignPurchaseForeignCurrencyFee" => intermediate_rep.foreign_purchase_foreign_currency_fee.push(<f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?),
                    "transactionLimits" => return std::result::Result::Err("Parsing a container in this style is not supported in TermsAndConditionsCommon".to_string()),
                    "promotions" => return std::result::Result::Err("Parsing a container in this style is not supported in TermsAndConditionsCommon".to_string()),
                    "fiAttributes" => return std::result::Result::Err("Parsing a container in this style is not supported in TermsAndConditionsCommon".to_string()),
                    _ => return std::result::Result::Err("Unexpected key while parsing TermsAndConditionsCommon".to_string())
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(TermsAndConditionsCommon {
            effective_date: intermediate_rep.effective_date.into_iter().next(),
            arbitration_provision: intermediate_rep.arbitration_provision.into_iter().next(),
            card_replacement_fee: intermediate_rep.card_replacement_fee.into_iter().next(),
            paper_statements_fee: intermediate_rep.paper_statements_fee.into_iter().next(),
            domestic_atm_fee: intermediate_rep.domestic_atm_fee.into_iter().next(),
            foreign_atm_foreign_currency_advance_fee: intermediate_rep
                .foreign_atm_foreign_currency_advance_fee
                .into_iter()
                .next(),
            foreign_atm_us_dollar_advance_fee: intermediate_rep
                .foreign_atm_us_dollar_advance_fee
                .into_iter()
                .next(),
            foreign_purchase_foreign_currency_fee: intermediate_rep
                .foreign_purchase_foreign_currency_fee
                .into_iter()
                .next(),
            transaction_limits: intermediate_rep.transaction_limits.into_iter().next(),
            promotions: intermediate_rep.promotions.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<TermsAndConditionsCommon> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TermsAndConditionsCommon>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<TermsAndConditionsCommon>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TermsAndConditionsCommon - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TermsAndConditionsCommon> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TermsAndConditionsCommon as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TermsAndConditionsCommon - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Financial transaction details not specific to an account category
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Transaction {
    /// Corresponds to AccountId in Account
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    /// Long term persistent identity of the transaction (unique to account)
    #[serde(rename = "transactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,

    /// Date and time of current loan balance
    #[serde(rename = "postedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_timestamp: Option<chrono::DateTime<chrono::Utc>>,

    /// The date and time that the transaction was added to the server backend systems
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

    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Links (unique to this transaction) used to retrieve full transaction details or images of checks or transaction receipts
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink2>>,

    /// The entity type of the account of this Transaction
    #[serde(rename = "accountCategory")]
    #[validate(nested)]
    pub account_category: models::AccountCategory,

    /// For reverse postings, the identity of the transaction being reversed. For the correction transaction, the identity of the reversing post. For credit card posting transactions, the identity of the authorization transaction
    #[serde(rename = "referenceTransactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_transaction_id: Option<String>,

    /// The payment card number (e.g. debit, credit or digital), suitably masked, used to originate the transaction. May differ from primary account number as a secondary or employee card or a one-time use number. This is an optional field and won't be returned for certain types of transactions such as cash or check deposits
    #[serde(rename = "cardNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_number_display: Option<String>,

    /// Secondary transaction description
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
    /// Note: inline enums are not fully supported by openapi-generator
    #[serde(rename = "foreignCurrency")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_currency: Option<String>,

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
}

impl Transaction {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: models::AccountCategory) -> Transaction {
        Transaction {
            account_id: None,
            transaction_id: None,
            posted_timestamp: None,
            transaction_timestamp: None,
            description: None,
            transaction_payee: None,
            debit_credit_memo: None,
            status: None,
            amount: None,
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
        }
    }
}

/// Converts the Transaction value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Transaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            self.transaction_id.as_ref().map(|transaction_id| {
                ["transactionId".to_string(), transaction_id.to_string()].join(",")
            }),
            // Skipping postedTimestamp in query parameter serialization

            // Skipping transactionTimestamp in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            // Skipping transactionPayee in query parameter serialization

            // Skipping debitCreditMemo in query parameter serialization

            // Skipping status in query parameter serialization
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            // Skipping fiAttributes in query parameter serialization

            // Skipping links in query parameter serialization

            // Skipping accountCategory in query parameter serialization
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
            self.foreign_currency.as_ref().map(|foreign_currency| {
                ["foreignCurrency".to_string(), foreign_currency.to_string()].join(",")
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
            // Skipping lineItem in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a Transaction value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Transaction {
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
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
            pub links: Vec<Vec<models::HateoasLink2>>,
            pub account_category: Vec<models::AccountCategory>,
            pub reference_transaction_id: Vec<String>,
            pub card_number_display: Vec<String>,
            pub memo: Vec<String>,
            pub category: Vec<String>,
            pub sub_category: Vec<String>,
            pub reference: Vec<String>,
            pub foreign_amount: Vec<f64>,
            pub foreign_currency: Vec<String>,
            pub image_ids: Vec<Vec<String>>,
            pub line_item: Vec<Vec<models::LineItem>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Transaction".to_string(),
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
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Transaction"
                                .to_string(),
                        );
                    }
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Transaction"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(
                        <models::AccountCategory as std::str::FromStr>::from_str(val)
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
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "imageIds" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Transaction"
                                .to_string(),
                        );
                    }
                    "lineItem" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Transaction"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Transaction".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(Transaction {
            account_id: intermediate_rep.account_id.into_iter().next(),
            transaction_id: intermediate_rep.transaction_id.into_iter().next(),
            posted_timestamp: intermediate_rep.posted_timestamp.into_iter().next(),
            transaction_timestamp: intermediate_rep.transaction_timestamp.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            transaction_payee: intermediate_rep.transaction_payee.into_iter().next(),
            debit_credit_memo: intermediate_rep.debit_credit_memo.into_iter().next(),
            status: intermediate_rep.status.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in Transaction".to_string())?,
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
        })
    }
}

// Methods for converting between header::IntoHeaderValue<Transaction> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Transaction>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<Transaction>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Transaction - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Transaction> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Transaction as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Transaction - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The various size limits on account transaction amounts
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TransactionLimit {
    /// The maximum amount which is permitted for a single transaction of this type
    #[serde(rename = "maximumAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_amount: Option<f64>,

    /// The type of transaction restricted by this limit, such as ATMWITHDRAWAL, BILLPAYMENT, CASHIERSCHECK, PERSONTOPERSON
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::DepositTransactionType>,
}

impl TransactionLimit {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TransactionLimit {
        TransactionLimit {
            maximum_amount: None,
            r_type: None,
        }
    }
}

/// Converts the TransactionLimit value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TransactionLimit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.maximum_amount.as_ref().map(|maximum_amount| {
                ["maximumAmount".to_string(), maximum_amount.to_string()].join(",")
            }),
            // Skipping type in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a TransactionLimit value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TransactionLimit {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub maximum_amount: Vec<f64>,
            pub r_type: Vec<models::DepositTransactionType>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TransactionLimit".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "maximumAmount" => intermediate_rep.maximum_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::DepositTransactionType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TransactionLimit".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(TransactionLimit {
            maximum_amount: intermediate_rep.maximum_amount.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<TransactionLimit> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TransactionLimit>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<TransactionLimit>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TransactionLimit - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TransactionLimit> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TransactionLimit as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TransactionLimit - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Primary demographic information for payee on a transaction; name, location, contact phone
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TransactionPayee {
    #[serde(rename = "merchantName")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_name: Option<models::BusinessName>,

    /// Merchant identifier (MID) for card processing
    #[serde(rename = "merchantId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_id: Option<String>,

    #[serde(rename = "individualName")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub individual_name: Option<models::IndividualName>,

    #[serde(rename = "address")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<models::DeliveryAddress1>,

    #[serde(rename = "phone")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<models::TelephoneNumber1>,
}

impl TransactionPayee {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TransactionPayee {
        TransactionPayee {
            merchant_name: None,
            merchant_id: None,
            individual_name: None,
            address: None,
            phone: None,
        }
    }
}

/// Converts the TransactionPayee value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TransactionPayee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            // Skipping merchantName in query parameter serialization
            self.merchant_id
                .as_ref()
                .map(|merchant_id| ["merchantId".to_string(), merchant_id.to_string()].join(",")),
            // Skipping individualName in query parameter serialization

            // Skipping address in query parameter serialization

            // Skipping phone in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a TransactionPayee value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TransactionPayee {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub merchant_name: Vec<models::BusinessName>,
            pub merchant_id: Vec<String>,
            pub individual_name: Vec<models::IndividualName>,
            pub address: Vec<models::DeliveryAddress1>,
            pub phone: Vec<models::TelephoneNumber1>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TransactionPayee".to_string(),
                    );
                }
            };

            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "merchantName" => intermediate_rep.merchant_name.push(
                        <models::BusinessName as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "merchantId" => intermediate_rep.merchant_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "individualName" => intermediate_rep.individual_name.push(
                        <models::IndividualName as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "address" => intermediate_rep.address.push(
                        <models::DeliveryAddress1 as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "phone" => intermediate_rep.phone.push(
                        <models::TelephoneNumber1 as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TransactionPayee".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(TransactionPayee {
            merchant_name: intermediate_rep.merchant_name.into_iter().next(),
            merchant_id: intermediate_rep.merchant_id.into_iter().next(),
            individual_name: intermediate_rep.individual_name.into_iter().next(),
            address: intermediate_rep.address.into_iter().next(),
            phone: intermediate_rep.phone.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<TransactionPayee> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TransactionPayee>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<TransactionPayee>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TransactionPayee - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TransactionPayee> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TransactionPayee as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TransactionPayee - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// The reason for an investment transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum TransactionReason {
    #[serde(rename = "CALL")]
    Call,
    #[serde(rename = "MATURITY")]
    Maturity,
    #[serde(rename = "SELL")]
    Sell,
}

impl validator::Validate for TransactionReason {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for TransactionReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            TransactionReason::Call => write!(f, "CALL"),
            TransactionReason::Maturity => write!(f, "MATURITY"),
            TransactionReason::Sell => write!(f, "SELL"),
        }
    }
}

impl std::str::FromStr for TransactionReason {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CALL" => std::result::Result::Ok(TransactionReason::Call),
            "MATURITY" => std::result::Result::Ok(TransactionReason::Maturity),
            "SELL" => std::result::Result::Ok(TransactionReason::Sell),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The status of a transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum TransactionStatus {
    #[serde(rename = "AUTHORIZATION")]
    Authorization,
    #[serde(rename = "MEMO")]
    Memo,
    #[serde(rename = "PENDING")]
    Pending,
    #[serde(rename = "POSTED")]
    Posted,
}

impl validator::Validate for TransactionStatus {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for TransactionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            TransactionStatus::Authorization => write!(f, "AUTHORIZATION"),
            TransactionStatus::Memo => write!(f, "MEMO"),
            TransactionStatus::Pending => write!(f, "PENDING"),
            TransactionStatus::Posted => write!(f, "POSTED"),
        }
    }
}

impl std::str::FromStr for TransactionStatus {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AUTHORIZATION" => std::result::Result::Ok(TransactionStatus::Authorization),
            "MEMO" => std::result::Result::Ok(TransactionStatus::Memo),
            "PENDING" => std::result::Result::Ok(TransactionStatus::Pending),
            "POSTED" => std::result::Result::Ok(TransactionStatus::Posted),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// Summary data elements for a financial transaction
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TransactionSummary {
    /// Corresponds to AccountId in Account
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    /// Long term persistent identity of the transaction (unique to account)
    #[serde(rename = "transactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,

    /// Date and time of current loan balance
    #[serde(rename = "postedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_timestamp: Option<chrono::DateTime<chrono::Utc>>,

    /// The date and time that the transaction was added to the server backend systems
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

    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttributeEntity>>,

    /// Links (unique to this transaction) used to retrieve full transaction details or images of checks or transaction receipts
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink2>>,
}

impl TransactionSummary {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TransactionSummary {
        TransactionSummary {
            account_id: None,
            transaction_id: None,
            posted_timestamp: None,
            transaction_timestamp: None,
            description: None,
            transaction_payee: None,
            debit_credit_memo: None,
            status: None,
            amount: None,
            fi_attributes: None,
            links: None,
        }
    }
}

/// Converts the TransactionSummary value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TransactionSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            self.transaction_id.as_ref().map(|transaction_id| {
                ["transactionId".to_string(), transaction_id.to_string()].join(",")
            }),
            // Skipping postedTimestamp in query parameter serialization

            // Skipping transactionTimestamp in query parameter serialization
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            // Skipping transactionPayee in query parameter serialization

            // Skipping debitCreditMemo in query parameter serialization

            // Skipping status in query parameter serialization
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            // Skipping fiAttributes in query parameter serialization

            // Skipping links in query parameter serialization
        ];

        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}

/// Converts Query Parameters representation (style=form, explode=false) to a TransactionSummary value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TransactionSummary {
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
            pub fi_attributes: Vec<Vec<models::FiAttributeEntity>>,
            pub links: Vec<Vec<models::HateoasLink2>>,
        }

        let mut intermediate_rep = IntermediateRep::default();

        // Parse into intermediate representation
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();

        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TransactionSummary".to_string(),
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
                    "fiAttributes" => return std::result::Result::Err(
                        "Parsing a container in this style is not supported in TransactionSummary"
                            .to_string(),
                    ),
                    "links" => return std::result::Result::Err(
                        "Parsing a container in this style is not supported in TransactionSummary"
                            .to_string(),
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TransactionSummary".to_string(),
                        );
                    }
                }
            }

            // Get the next key
            key_result = string_iter.next();
        }

        // Use the intermediate representation to return the struct
        std::result::Result::Ok(TransactionSummary {
            account_id: intermediate_rep.account_id.into_iter().next(),
            transaction_id: intermediate_rep.transaction_id.into_iter().next(),
            posted_timestamp: intermediate_rep.posted_timestamp.into_iter().next(),
            transaction_timestamp: intermediate_rep.transaction_timestamp.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            transaction_payee: intermediate_rep.transaction_payee.into_iter().next(),
            debit_credit_memo: intermediate_rep.debit_credit_memo.into_iter().next(),
            status: intermediate_rep.status.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
        })
    }
}

// Methods for converting between header::IntoHeaderValue<TransactionSummary> and HeaderValue

#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TransactionSummary>> for HeaderValue {
    type Error = String;

    fn try_from(
        hdr_value: header::IntoHeaderValue<TransactionSummary>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TransactionSummary - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TransactionSummary> {
    type Error = String;

    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TransactionSummary as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TransactionSummary - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}

/// Transaction transfer direction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum TransferDirection {
    #[serde(rename = "IN")]
    In,
    #[serde(rename = "OUT")]
    Out,
}

impl validator::Validate for TransferDirection {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for TransferDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            TransferDirection::In => write!(f, "IN"),
            TransferDirection::Out => write!(f, "OUT"),
        }
    }
}

impl std::str::FromStr for TransferDirection {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "IN" => std::result::Result::Ok(TransferDirection::In),
            "OUT" => std::result::Result::Ok(TransferDirection::Out),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The source of Treasury Management account definition; one of BAI, BTRS, ISO, SWIFT
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum TreasuryManagementType {
    #[serde(rename = "BAI")]
    Bai,
    #[serde(rename = "BTRS")]
    Btrs,
    #[serde(rename = "ISO")]
    Iso,
    #[serde(rename = "SWIFT")]
    Swift,
}

impl validator::Validate for TreasuryManagementType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for TreasuryManagementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            TreasuryManagementType::Bai => write!(f, "BAI"),
            TreasuryManagementType::Btrs => write!(f, "BTRS"),
            TreasuryManagementType::Iso => write!(f, "ISO"),
            TreasuryManagementType::Swift => write!(f, "SWIFT"),
        }
    }
}

impl std::str::FromStr for TreasuryManagementType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BAI" => std::result::Result::Ok(TreasuryManagementType::Bai),
            "BTRS" => std::result::Result::Ok(TreasuryManagementType::Btrs),
            "ISO" => std::result::Result::Ok(TreasuryManagementType::Iso),
            "SWIFT" => std::result::Result::Ok(TreasuryManagementType::Swift),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The units of an investment transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum UnitType {
    #[serde(rename = "CURRENCY")]
    Currency,
    #[serde(rename = "SHARES")]
    Shares,
}

impl validator::Validate for UnitType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for UnitType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            UnitType::Currency => write!(f, "CURRENCY"),
            UnitType::Shares => write!(f, "SHARES"),
        }
    }
}

impl std::str::FromStr for UnitType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CURRENCY" => std::result::Result::Ok(UnitType::Currency),
            "SHARES" => std::result::Result::Ok(UnitType::Shares),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

/// The type of content at a given URI.   * `HTML`: The document is an HTML page which may be fetched with `Accept: text/html`   * `PDF`:  A document in [Portable Document Format](https://datatracker.ietf.org/doc/html/rfc8118) which may be fetched with `Accept: application/pdf`
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum UriContentType {
    #[serde(rename = "HTML")]
    Html,
    #[serde(rename = "PDF")]
    Pdf,
}

impl validator::Validate for UriContentType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}

impl std::fmt::Display for UriContentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            UriContentType::Html => write!(f, "HTML"),
            UriContentType::Pdf => write!(f, "PDF"),
        }
    }
}

impl std::str::FromStr for UriContentType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "HTML" => std::result::Result::Ok(UriContentType::Html),
            "PDF" => std::result::Result::Ok(UriContentType::Pdf),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
