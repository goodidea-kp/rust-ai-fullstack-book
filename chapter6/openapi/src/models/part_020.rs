use super::*;
/// Converts the MutualFundSecurity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for MutualFundSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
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
            key_result = string_iter.next();
        }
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
    /// Value for a unique identifier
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
            self.symbol
                .as_ref()
                .map(|symbol| ["symbol".to_string(), symbol.to_string()].join(",")),
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.units
                .as_ref()
                .map(|units| ["units".to_string(), units.to_string()].join(",")),
            self.unit_price
                .as_ref()
                .map(|unit_price| ["unitPrice".to_string(), unit_price.to_string()].join(",")),
            self.limit_price
                .as_ref()
                .map(|limit_price| ["limitPrice".to_string(), limit_price.to_string()].join(",")),
            self.stop_price
                .as_ref()
                .map(|stop_price| ["stopPrice".to_string(), stop_price.to_string()].join(",")),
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
            key_result = string_iter.next();
        }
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
            self.strike_price.as_ref().map(|strike_price| {
                ["strikePrice".to_string(), strike_price.to_string()].join(",")
            }),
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
            key_result = string_iter.next();
        }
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
