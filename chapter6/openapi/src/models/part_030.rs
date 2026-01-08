use super::*;
/// Purpose of the telephone number, one of HOME, BUSINESS, PERSONAL, FAX, or BOTH. BOTH indicates number is used for both HOME and BUSINESS purposes. `CELL` value is deprecated in v6.3, replaced by TelephoneNetwork
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum TelephoneNumberPurpose {
    #[serde(rename = "BOTH")]
    Both,
    #[serde(rename = "BUSINESS")]
    Business,
    #[serde(rename = "CELL")]
    Cell,
    #[serde(rename = "FAX")]
    Fax,
    #[serde(rename = "HOME")]
    Home,
    #[serde(rename = "PERSONAL")]
    Personal,
}
impl validator::Validate for TelephoneNumberPurpose {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for TelephoneNumberPurpose {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            TelephoneNumberPurpose::Both => write!(f, "BOTH"),
            TelephoneNumberPurpose::Business => write!(f, "BUSINESS"),
            TelephoneNumberPurpose::Cell => write!(f, "CELL"),
            TelephoneNumberPurpose::Fax => write!(f, "FAX"),
            TelephoneNumberPurpose::Home => write!(f, "HOME"),
            TelephoneNumberPurpose::Personal => write!(f, "PERSONAL"),
        }
    }
}
impl std::str::FromStr for TelephoneNumberPurpose {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BOTH" => std::result::Result::Ok(TelephoneNumberPurpose::Both),
            "BUSINESS" => std::result::Result::Ok(TelephoneNumberPurpose::Business),
            "CELL" => std::result::Result::Ok(TelephoneNumberPurpose::Cell),
            "FAX" => std::result::Result::Ok(TelephoneNumberPurpose::Fax),
            "HOME" => std::result::Result::Ok(TelephoneNumberPurpose::Home),
            "PERSONAL" => std::result::Result::Ok(TelephoneNumberPurpose::Personal),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Base response entity for terms and conditions data elements shared among account types
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TermsAndConditionsCommon {
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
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
            pub fi_attributes: Vec<Vec<models::FiAttribute>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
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
                    "effectiveDate" => intermediate_rep.effective_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "arbitrationProvision" => intermediate_rep.arbitration_provision.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cardReplacementFee" => intermediate_rep.card_replacement_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "paperStatementsFee" => intermediate_rep.paper_statements_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "domesticAtmFee" => intermediate_rep.domestic_atm_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "foreignAtmForeignCurrencyAdvanceFee" => intermediate_rep
                        .foreign_atm_foreign_currency_advance_fee
                        .push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        ),
                    #[allow(clippy::redundant_clone)]
                    "foreignAtmUsDollarAdvanceFee" => {
                        intermediate_rep.foreign_atm_us_dollar_advance_fee.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "foreignPurchaseForeignCurrencyFee" => {
                        intermediate_rep.foreign_purchase_foreign_currency_fee.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    "transactionLimits" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in TermsAndConditionsCommon"
                                .to_string(),
                        );
                    }
                    "promotions" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in TermsAndConditionsCommon"
                                .to_string(),
                        );
                    }
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in TermsAndConditionsCommon"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TermsAndConditionsCommon".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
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
/// A static public-facing URI which returns account terms and conditions via PDF files or web content rather than the JSON data elements defined in parallel
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TermsAndConditionsUri {
    /// Static public-facing URI which can return terms and conditions PDF files or HTML content
    #[serde(rename = "uri")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    /// Name or description of the content that will be returned from the uri
    #[serde(rename = "title")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What type of document or content lives at the uri, one of PDF or HTML
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::UriContentType>,
    /// The ISO 639-1 two-character language code of the content if it is not in English, as listed at [ISO 639.2](https://www.loc.gov/standards/iso639-2/php/code_list.php). Requestor indicates desired non-English language(s) in Accept-Language request header
    #[serde(rename = "lang")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "effectiveDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "expireDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_date: Option<chrono::naive::NaiveDate>,
}
impl TermsAndConditionsUri {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TermsAndConditionsUri {
        TermsAndConditionsUri {
            uri: None,
            title: None,
            r_type: None,
            lang: Some(r#"en"#.to_string()),
            effective_date: None,
            expire_date: None,
        }
    }
}
/// Converts the TermsAndConditionsUri value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TermsAndConditionsUri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.uri
                .as_ref()
                .map(|uri| ["uri".to_string(), uri.to_string()].join(",")),
            self.title
                .as_ref()
                .map(|title| ["title".to_string(), title.to_string()].join(",")),
            self.lang
                .as_ref()
                .map(|lang| ["lang".to_string(), lang.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a TermsAndConditionsUri value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TermsAndConditionsUri {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub uri: Vec<String>,
            pub title: Vec<String>,
            pub r_type: Vec<models::UriContentType>,
            pub lang: Vec<String>,
            pub effective_date: Vec<chrono::naive::NaiveDate>,
            pub expire_date: Vec<chrono::naive::NaiveDate>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TermsAndConditionsUri".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "uri" => intermediate_rep.uri.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "title" => intermediate_rep.title.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::UriContentType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lang" => intermediate_rep.lang.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "effectiveDate" => intermediate_rep.effective_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "expireDate" => intermediate_rep.expire_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TermsAndConditionsUri".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(TermsAndConditionsUri {
            uri: intermediate_rep.uri.into_iter().next(),
            title: intermediate_rep.title.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            lang: intermediate_rep.lang.into_iter().next(),
            effective_date: intermediate_rep.effective_date.into_iter().next(),
            expire_date: intermediate_rep.expire_date.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TermsAndConditionsUri>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<TermsAndConditionsUri>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TermsAndConditionsUri - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TermsAndConditionsUri> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TermsAndConditionsUri as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TermsAndConditionsUri - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
#[derive(Debug, Clone, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Timestamp(chrono::DateTime<chrono::Utc>);
impl validator::Validate for Timestamp {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::convert::From<chrono::DateTime<chrono::Utc>> for Timestamp {
    fn from(x: chrono::DateTime<chrono::Utc>) -> Self {
        Timestamp(x)
    }
}
impl std::convert::From<Timestamp> for chrono::DateTime<chrono::Utc> {
    fn from(x: Timestamp) -> Self {
        x.0
    }
}
/// Financial transaction details not specific to an account category
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Transaction {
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
    /// The entity type of the account of this Transaction
    #[serde(rename = "accountCategory")]
    #[validate(nested)]
    pub account_category: models::AccountCategory,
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
            pub reward: Vec<models::TransactionReward>,
            pub fi_attributes: Vec<Vec<models::FiAttribute>>,
            pub links: Vec<Vec<models::HateoasLink>>,
            pub account_category: Vec<models::AccountCategory>,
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
        }
        let mut intermediate_rep = IntermediateRep::default();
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
                    #[allow(clippy::redundant_clone)]
                    "reward" => intermediate_rep.reward.push(
                        <models::TransactionReward as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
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
                        <models::Iso4217CurrencyCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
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
            key_result = string_iter.next();
        }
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
            reward: intermediate_rep.reward.into_iter().next(),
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
        let params: Vec<Option<String>> =
            vec![self.maximum_amount.as_ref().map(|maximum_amount| {
                ["maximumAmount".to_string(), maximum_amount.to_string()].join(",")
            })];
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
            key_result = string_iter.next();
        }
        std::result::Result::Ok(TransactionLimit {
            maximum_amount: intermediate_rep.maximum_amount.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
        })
    }
}

mod deref_impls {
    use super::*;
    impl std::ops::Deref for Timestamp {
        type Target = chrono::DateTime<chrono::Utc>;
        fn deref(&self) -> &chrono::DateTime<chrono::Utc> {
            &self.0
        }
    }
    impl std::ops::DerefMut for Timestamp {
        fn deref_mut(&mut self) -> &mut chrono::DateTime<chrono::Utc> {
            &mut self.0
        }
    }
}
