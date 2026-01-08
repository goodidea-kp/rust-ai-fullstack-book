use super::*;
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
/// Base type for initial and current terms and conditions for deposit accounts
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct BaseDepositAccountTermsAndConditions {
    /// Value for a unique identifier
    #[serde(rename = "productId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Static public-facing URIs which return initial or latest account terms and conditions as PDF files or web content
    #[serde(rename = "uris")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uris: Option<Vec<models::TermsAndConditionsUri>>,
    /// The PDFs or JSON data elements for the terms and conditions for the account's reward program (and reward categories, if any)
    #[serde(rename = "rewardsTermsAndConditions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rewards_terms_and_conditions: Option<models::RewardsTermsAndConditions>,
    /// The specific Account types which have Deposit Terms and Conditions
    #[serde(rename = "accountCategory")]
    #[validate(nested)]
    pub account_category: models::AccountCategoryDeposit,
    /// The initial Terms and Conditions for this deposit account
    #[serde(rename = "initial")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial: Option<models::DepositAccountTermsAndConditions>,
    /// Any data elements which have been updated since original Terms and Conditions
    #[serde(rename = "current")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<models::DepositAccountTermsAndConditions>,
}
impl BaseDepositAccountTermsAndConditions {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(
        account_category: models::AccountCategoryDeposit,
    ) -> BaseDepositAccountTermsAndConditions {
        BaseDepositAccountTermsAndConditions {
            product_id: None,
            uris: None,
            rewards_terms_and_conditions: None,
            account_category,
            initial: None,
            current: None,
        }
    }
}
/// Converts the BaseDepositAccountTermsAndConditions value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for BaseDepositAccountTermsAndConditions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.product_id
                .as_ref()
                .map(|product_id| ["productId".to_string(), product_id.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a BaseDepositAccountTermsAndConditions value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for BaseDepositAccountTermsAndConditions {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub product_id: Vec<String>,
            pub uris: Vec<Vec<models::TermsAndConditionsUri>>,
            pub rewards_terms_and_conditions: Vec<models::RewardsTermsAndConditions>,
            pub account_category: Vec<models::AccountCategoryDeposit>,
            pub initial: Vec<models::DepositAccountTermsAndConditions>,
            pub current: Vec<models::DepositAccountTermsAndConditions>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing BaseDepositAccountTermsAndConditions"
                            .to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "productId" => intermediate_rep.product_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "uris" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in BaseDepositAccountTermsAndConditions"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "rewardsTermsAndConditions" => {
                        intermediate_rep.rewards_terms_and_conditions.push(
                            <models::RewardsTermsAndConditions as std::str::FromStr>::from_str(val)
                                .map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(
                        <models::AccountCategoryDeposit as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "initial" => intermediate_rep.initial.push(
                        <models::DepositAccountTermsAndConditions as std::str::FromStr>::from_str(
                            val,
                        )
                        .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "current" => intermediate_rep.current.push(
                        <models::DepositAccountTermsAndConditions as std::str::FromStr>::from_str(
                            val,
                        )
                        .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing BaseDepositAccountTermsAndConditions"
                                .to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(BaseDepositAccountTermsAndConditions {
            product_id: intermediate_rep.product_id.into_iter().next(),
            uris: intermediate_rep.uris.into_iter().next(),
            rewards_terms_and_conditions: intermediate_rep
                .rewards_terms_and_conditions
                .into_iter()
                .next(),
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| {
                    "accountCategory missing in BaseDepositAccountTermsAndConditions".to_string()
                })?,
            initial: intermediate_rep.initial.into_iter().next(),
            current: intermediate_rep.current.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<BaseDepositAccountTermsAndConditions>>
    for HeaderValue
{
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<BaseDepositAccountTermsAndConditions>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for BaseDepositAccountTermsAndConditions - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue>
    for header::IntoHeaderValue<BaseDepositAccountTermsAndConditions>
{
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <BaseDepositAccountTermsAndConditions as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into BaseDepositAccountTermsAndConditions - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Base type for initial and current terms and conditions for line of credit account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct BaseLineOfCreditAccountTermsAndConditions {
    /// Value for a unique identifier
    #[serde(rename = "productId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Static public-facing URIs which return initial or latest account terms and conditions as PDF files or web content
    #[serde(rename = "uris")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uris: Option<Vec<models::TermsAndConditionsUri>>,
    /// The PDFs or JSON data elements for the terms and conditions for the account's reward program (and reward categories, if any)
    #[serde(rename = "rewardsTermsAndConditions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rewards_terms_and_conditions: Option<models::RewardsTermsAndConditions>,
    /// The specific Account types which have Loan or LOC Terms and Conditions
    #[serde(rename = "accountCategory")]
    #[validate(nested)]
    pub account_category: models::AccountCategoryLineOfCredit,
    /// The initial Terms and Conditions for this loan or LOC account
    #[serde(rename = "initial")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial: Option<models::LineOfCreditAccountTermsAndConditions>,
    /// Any data elements which have been updated since original Terms and Conditions
    #[serde(rename = "current")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<models::LineOfCreditAccountTermsAndConditions>,
}
impl BaseLineOfCreditAccountTermsAndConditions {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(
        account_category: models::AccountCategoryLineOfCredit,
    ) -> BaseLineOfCreditAccountTermsAndConditions {
        BaseLineOfCreditAccountTermsAndConditions {
            product_id: None,
            uris: None,
            rewards_terms_and_conditions: None,
            account_category,
            initial: None,
            current: None,
        }
    }
}
/// Converts the BaseLineOfCreditAccountTermsAndConditions value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for BaseLineOfCreditAccountTermsAndConditions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.product_id
                .as_ref()
                .map(|product_id| ["productId".to_string(), product_id.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a BaseLineOfCreditAccountTermsAndConditions value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for BaseLineOfCreditAccountTermsAndConditions {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub product_id: Vec<String>,
            pub uris: Vec<Vec<models::TermsAndConditionsUri>>,
            pub rewards_terms_and_conditions: Vec<models::RewardsTermsAndConditions>,
            pub account_category: Vec<models::AccountCategoryLineOfCredit>,
            pub initial: Vec<models::LineOfCreditAccountTermsAndConditions>,
            pub current: Vec<models::LineOfCreditAccountTermsAndConditions>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing BaseLineOfCreditAccountTermsAndConditions"
                            .to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "productId" => {
                        intermediate_rep
                            .product_id
                            .push(
                                <String as std::str::FromStr>::from_str(val)
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    "uris" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in BaseLineOfCreditAccountTermsAndConditions"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "rewardsTermsAndConditions" => {
                        intermediate_rep
                            .rewards_terms_and_conditions
                            .push(
                                <models::RewardsTermsAndConditions as std::str::FromStr>::from_str(
                                        val,
                                    )
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => {
                        intermediate_rep
                            .account_category
                            .push(
                                <models::AccountCategoryLineOfCredit as std::str::FromStr>::from_str(
                                        val,
                                    )
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    #[allow(clippy::redundant_clone)]
                    "initial" => {
                        intermediate_rep
                            .initial
                            .push(
                                <models::LineOfCreditAccountTermsAndConditions as std::str::FromStr>::from_str(
                                        val,
                                    )
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    #[allow(clippy::redundant_clone)]
                    "current" => {
                        intermediate_rep
                            .current
                            .push(
                                <models::LineOfCreditAccountTermsAndConditions as std::str::FromStr>::from_str(
                                        val,
                                    )
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing BaseLineOfCreditAccountTermsAndConditions"
                                .to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(BaseLineOfCreditAccountTermsAndConditions {
            product_id: intermediate_rep.product_id.into_iter().next(),
            uris: intermediate_rep.uris.into_iter().next(),
            rewards_terms_and_conditions: intermediate_rep
                .rewards_terms_and_conditions
                .into_iter()
                .next(),
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| {
                    "accountCategory missing in BaseLineOfCreditAccountTermsAndConditions"
                        .to_string()
                })?,
            initial: intermediate_rep.initial.into_iter().next(),
            current: intermediate_rep.current.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<BaseLineOfCreditAccountTermsAndConditions>>
    for HeaderValue
{
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<BaseLineOfCreditAccountTermsAndConditions>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for BaseLineOfCreditAccountTermsAndConditions - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue>
    for header::IntoHeaderValue<BaseLineOfCreditAccountTermsAndConditions>
{
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <BaseLineOfCreditAccountTermsAndConditions as std::str::FromStr>::from_str(
                    value,
                ) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into BaseLineOfCreditAccountTermsAndConditions - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Base type for initial and current terms and conditions for deposit and line of credit accounts
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct BaseTermsAndConditions {
    /// Value for a unique identifier
    #[serde(rename = "productId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Static public-facing URIs which return initial or latest account terms and conditions as PDF files or web content
    #[serde(rename = "uris")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uris: Option<Vec<models::TermsAndConditionsUri>>,
    /// The PDFs or JSON data elements for the terms and conditions for the account's reward program (and reward categories, if any)
    #[serde(rename = "rewardsTermsAndConditions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rewards_terms_and_conditions: Option<models::RewardsTermsAndConditions>,
}
impl BaseTermsAndConditions {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> BaseTermsAndConditions {
        BaseTermsAndConditions {
            product_id: None,
            uris: None,
            rewards_terms_and_conditions: None,
        }
    }
}
/// Converts the BaseTermsAndConditions value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for BaseTermsAndConditions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.product_id
                .as_ref()
                .map(|product_id| ["productId".to_string(), product_id.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a BaseTermsAndConditions value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for BaseTermsAndConditions {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub product_id: Vec<String>,
            pub uris: Vec<Vec<models::TermsAndConditionsUri>>,
            pub rewards_terms_and_conditions: Vec<models::RewardsTermsAndConditions>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing BaseTermsAndConditions".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "productId" => intermediate_rep.product_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "uris" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in BaseTermsAndConditions"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "rewardsTermsAndConditions" => {
                        intermediate_rep.rewards_terms_and_conditions.push(
                            <models::RewardsTermsAndConditions as std::str::FromStr>::from_str(val)
                                .map_err(|x| x.to_string())?,
                        )
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing BaseTermsAndConditions".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(BaseTermsAndConditions {
            product_id: intermediate_rep.product_id.into_iter().next(),
            uris: intermediate_rep.uris.into_iter().next(),
            rewards_terms_and_conditions: intermediate_rep
                .rewards_terms_and_conditions
                .into_iter()
                .next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<BaseTermsAndConditions>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<BaseTermsAndConditions>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for BaseTermsAndConditions - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<BaseTermsAndConditions> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <BaseTermsAndConditions as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into BaseTermsAndConditions - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "lastPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::naive::NaiveDate>,
    /// The amount of the last statement. The value is negative if the user owes money
    #[serde(rename = "statementBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_balance: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
            self.auto_pay_enabled.as_ref().map(|auto_pay_enabled| {
                ["autoPayEnabled".to_string(), auto_pay_enabled.to_string()].join(",")
            }),
            self.auto_pay_amount.as_ref().map(|auto_pay_amount| {
                ["autoPayAmount".to_string(), auto_pay_amount.to_string()].join(",")
            }),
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
            self.statement_balance.as_ref().map(|statement_balance| {
                [
                    "statementBalance".to_string(),
                    statement_balance.to_string(),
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
            key_result = string_iter.next();
        }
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
/// Customers that are commercial in nature are affiliated with a business entity. Japanese participants should send 'Kana' values in name fields using the character set defined by Zengin (Japanese Banks' Payment Clearing Network)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct BusinessCustomer {
    /// Name of business customer
    #[serde(rename = "name")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A list of registered agents who act on behalf of the business customer
    #[serde(rename = "registeredAgents")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_agents: Option<Vec<models::CustomerName>>,
    /// The registered tax identification number (TIN) or other identifier of business customer
    #[serde(rename = "registeredId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_id: Option<String>,
    /// Industry code and type
    #[serde(rename = "industryCode")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_code: Option<models::IndustryCode>,
    /// The country and region of the business customer's location
    #[serde(rename = "domicile")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domicile: Option<models::Domicile>,
}
impl BusinessCustomer {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> BusinessCustomer {
        BusinessCustomer {
            name: None,
            registered_agents: None,
            registered_id: None,
            industry_code: None,
            domicile: None,
        }
    }
}
/// Converts the BusinessCustomer value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for BusinessCustomer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.name
                .as_ref()
                .map(|name| ["name".to_string(), name.to_string()].join(",")),
            self.registered_id.as_ref().map(|registered_id| {
                ["registeredId".to_string(), registered_id.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a BusinessCustomer value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for BusinessCustomer {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub name: Vec<String>,
            pub registered_agents: Vec<Vec<models::CustomerName>>,
            pub registered_id: Vec<String>,
            pub industry_code: Vec<models::IndustryCode>,
            pub domicile: Vec<models::Domicile>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing BusinessCustomer".to_string(),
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
                    "registeredAgents" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in BusinessCustomer"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "registeredId" => intermediate_rep.registered_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "industryCode" => intermediate_rep.industry_code.push(
                        <models::IndustryCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "domicile" => intermediate_rep.domicile.push(
                        <models::Domicile as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing BusinessCustomer".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(BusinessCustomer {
            name: intermediate_rep.name.into_iter().next(),
            registered_agents: intermediate_rep.registered_agents.into_iter().next(),
            registered_id: intermediate_rep.registered_id.into_iter().next(),
            industry_code: intermediate_rep.industry_code.into_iter().next(),
            domicile: intermediate_rep.domicile.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<BusinessCustomer>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<BusinessCustomer>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for BusinessCustomer - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
