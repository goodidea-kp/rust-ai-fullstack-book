use super::*;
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
/// A transaction on a commercial account type
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct CommercialTransaction {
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
    /// Memo field for the commercial transaction
    #[serde(rename = "memo")]
    #[validate(custom(function = "check_xss_string"))]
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
    /// Immediate available balance
    #[serde(rename = "immediateAvailableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub immediate_available_balance: Option<f64>,
    /// Next day available balance
    #[serde(rename = "nextDayAvailableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_day_available_balance: Option<f64>,
    /// Two days plus available balance
    #[serde(rename = "twoDaysPlusAvailableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_days_plus_available_balance: Option<f64>,
    /// Reference bank id
    #[serde(rename = "referenceBankId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_bank_id: Option<String>,
    /// Reference branch id
    #[serde(rename = "referenceBranchId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_branch_id: Option<String>,
    /// Reference customer id
    #[serde(rename = "referenceCustomerId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_customer_id: Option<String>,
    /// The code for a specific treasury management defined field
    #[serde(rename = "commercialCode")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commercial_code: Option<models::CommercialCode>,
}
impl CommercialTransaction {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> CommercialTransaction {
        CommercialTransaction {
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
            immediate_available_balance: None,
            next_day_available_balance: None,
            two_days_plus_available_balance: None,
            reference_bank_id: None,
            reference_branch_id: None,
            reference_customer_id: None,
            commercial_code: None,
        }
    }
}
/// Converts the CommercialTransaction value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for CommercialTransaction {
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
            self.immediate_available_balance
                .as_ref()
                .map(|immediate_available_balance| {
                    [
                        "immediateAvailableBalance".to_string(),
                        immediate_available_balance.to_string(),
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
            self.reference_bank_id.as_ref().map(|reference_bank_id| {
                ["referenceBankId".to_string(), reference_bank_id.to_string()].join(",")
            }),
            self.reference_branch_id
                .as_ref()
                .map(|reference_branch_id| {
                    [
                        "referenceBranchId".to_string(),
                        reference_branch_id.to_string(),
                    ]
                    .join(",")
                }),
            self.reference_customer_id
                .as_ref()
                .map(|reference_customer_id| {
                    [
                        "referenceCustomerId".to_string(),
                        reference_customer_id.to_string(),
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
/// Converts Query Parameters representation (style=form, explode=false) to a CommercialTransaction value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for CommercialTransaction {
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
            pub immediate_available_balance: Vec<f64>,
            pub next_day_available_balance: Vec<f64>,
            pub two_days_plus_available_balance: Vec<f64>,
            pub reference_bank_id: Vec<String>,
            pub reference_branch_id: Vec<String>,
            pub reference_customer_id: Vec<String>,
            pub commercial_code: Vec<models::CommercialCode>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing CommercialTransaction".to_string(),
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
                            "Parsing a container in this style is not supported in CommercialTransaction"
                                .to_string(),
                        );
                    }
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in CommercialTransaction"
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
                            "Parsing a container in this style is not supported in CommercialTransaction"
                                .to_string(),
                        );
                    }
                    "lineItem" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in CommercialTransaction"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "immediateAvailableBalance" => {
                        intermediate_rep.immediate_available_balance.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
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
                    "referenceBankId" => intermediate_rep.reference_bank_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "referenceBranchId" => intermediate_rep.reference_branch_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "referenceCustomerId" => intermediate_rep.reference_customer_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "commercialCode" => intermediate_rep.commercial_code.push(
                        <models::CommercialCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing CommercialTransaction".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(CommercialTransaction {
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
                .ok_or_else(|| "accountCategory missing in CommercialTransaction".to_string())?,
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
            immediate_available_balance: intermediate_rep
                .immediate_available_balance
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
            reference_bank_id: intermediate_rep.reference_bank_id.into_iter().next(),
            reference_branch_id: intermediate_rep.reference_branch_id.into_iter().next(),
            reference_customer_id: intermediate_rep.reference_customer_id.into_iter().next(),
            commercial_code: intermediate_rep.commercial_code.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<CommercialTransaction>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<CommercialTransaction>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for CommercialTransaction - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<CommercialTransaction> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <CommercialTransaction as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into CommercialTransaction - {err}"#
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
/// Contains all contact details for individual or business
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Contacts {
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
}
impl Contacts {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Contacts {
        Contacts {
            emails: None,
            addresses: None,
            telephones: None,
        }
    }
}
/// Converts the Contacts value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Contacts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![self.emails.as_ref().map(|emails| {
            [
                "emails".to_string(),
                emails
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            ]
            .join(",")
        })];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Contacts value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Contacts {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub emails: Vec<Vec<String>>,
            pub addresses: Vec<Vec<models::DeliveryAddress>>,
            pub telephones: Vec<Vec<models::TelephoneNumber>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Contacts".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    "emails" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Contacts"
                                .to_string(),
                        );
                    }
                    "addresses" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Contacts"
                                .to_string(),
                        );
                    }
                    "telephones" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Contacts"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Contacts".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Contacts {
            emails: intermediate_rep.emails.into_iter().next(),
            addresses: intermediate_rep.addresses.into_iter().next(),
            telephones: intermediate_rep.telephones.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Contacts>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Contacts>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Contacts - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Contacts> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Contacts as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Contacts - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Types of document formats. (Suggested values)
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum ContentTypes {
    #[serde(rename = "application/json")]
    ApplicationSlashJson,
    #[serde(rename = "application/pdf")]
    ApplicationSlashPdf,
    #[serde(rename = "application/zip")]
    ApplicationSlashZip,
    #[serde(rename = "image/gif")]
    ImageSlashGif,
    #[serde(rename = "image/jpeg")]
    ImageSlashJpeg,
    #[serde(rename = "image/png")]
    ImageSlashPng,
    #[serde(rename = "image/tiff")]
    ImageSlashTiff,
}
impl validator::Validate for ContentTypes {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for ContentTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            ContentTypes::ApplicationSlashJson => write!(f, "application/json"),
            ContentTypes::ApplicationSlashPdf => write!(f, "application/pdf"),
            ContentTypes::ApplicationSlashZip => write!(f, "application/zip"),
            ContentTypes::ImageSlashGif => write!(f, "image/gif"),
            ContentTypes::ImageSlashJpeg => write!(f, "image/jpeg"),
            ContentTypes::ImageSlashPng => write!(f, "image/png"),
            ContentTypes::ImageSlashTiff => write!(f, "image/tiff"),
        }
    }
}
impl std::str::FromStr for ContentTypes {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "application/json" => std::result::Result::Ok(ContentTypes::ApplicationSlashJson),
            "application/pdf" => std::result::Result::Ok(ContentTypes::ApplicationSlashPdf),
            "application/zip" => std::result::Result::Ok(ContentTypes::ApplicationSlashZip),
            "image/gif" => std::result::Result::Ok(ContentTypes::ImageSlashGif),
            "image/jpeg" => std::result::Result::Ok(ContentTypes::ImageSlashJpeg),
            "image/png" => std::result::Result::Ok(ContentTypes::ImageSlashPng),
            "image/tiff" => std::result::Result::Ok(ContentTypes::ImageSlashTiff),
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
            key_result = string_iter.next();
        }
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
