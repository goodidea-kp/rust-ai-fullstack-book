use super::*;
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
        let params: Vec<Option<String>> = vec![];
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
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Security {
            security_category: intermediate_rep
                .security_category
                .into_iter()
                .next()
                .ok_or_else(|| "securityCategory missing in Security".to_string())?,
        })
    }
}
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
    /// Value for a unique identifier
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
            key_result = string_iter.next();
        }
        std::result::Result::Ok(SecurityId {
            id: intermediate_rep.id.into_iter().next(),
            id_type: intermediate_rep.id_type.into_iter().next(),
        })
    }
}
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
/// An account statement
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Statement {
    /// Value for a unique identifier
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Value for a unique identifier
    #[serde(rename = "statementId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_id: Option<String>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "statementDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_date: Option<chrono::naive::NaiveDate>,
    /// Description of statement
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Links relative to this containing entity
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink>>,
    /// Availability status of statement
    #[serde(rename = "status")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<models::DocumentStatus>,
}
impl Statement {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Statement {
        Statement {
            account_id: None,
            statement_id: None,
            statement_date: None,
            description: None,
            links: None,
            status: None,
        }
    }
}
/// Converts the Statement value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Statement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            self.statement_id.as_ref().map(|statement_id| {
                ["statementId".to_string(), statement_id.to_string()].join(",")
            }),
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Statement value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Statement {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_id: Vec<String>,
            pub statement_id: Vec<String>,
            pub statement_date: Vec<chrono::naive::NaiveDate>,
            pub description: Vec<String>,
            pub links: Vec<Vec<models::HateoasLink>>,
            pub status: Vec<models::DocumentStatus>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Statement".to_string(),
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
                    "statementId" => intermediate_rep.statement_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "statementDate" => intermediate_rep.statement_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Statement"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "status" => intermediate_rep.status.push(
                        <models::DocumentStatus as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Statement".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Statement {
            account_id: intermediate_rep.account_id.into_iter().next(),
            statement_id: intermediate_rep.statement_id.into_iter().next(),
            statement_date: intermediate_rep.statement_date.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            status: intermediate_rep.status.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Statement>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Statement>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Statement - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Statement> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Statement as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Statement - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
