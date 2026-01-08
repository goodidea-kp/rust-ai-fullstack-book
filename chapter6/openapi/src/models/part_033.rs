use super::*;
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
/// Represents the vesting of ownership of an investment account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Vesting {
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "vestingDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vesting_date: Option<chrono::naive::NaiveDate>,
    /// Security symbol
    #[serde(rename = "symbol")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Strike price
    #[serde(rename = "strikePrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike_price: Option<f64>,
    /// Vesting percentage
    #[serde(rename = "vestingPercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vesting_percentage: Option<f64>,
    /// Other vested amount
    #[serde(rename = "otherVestAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_vest_amount: Option<f64>,
    /// Other vested percentage
    #[serde(rename = "otherVestPercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_vest_percentage: Option<f64>,
    /// Vested balance
    #[serde(rename = "vestedBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vested_balance: Option<f64>,
    /// Unvested balance
    #[serde(rename = "unVestedBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub un_vested_balance: Option<f64>,
    /// Vested quantity
    #[serde(rename = "vestedQuantity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vested_quantity: Option<f64>,
    /// Unvested quantity
    #[serde(rename = "unVestedQuantity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub un_vested_quantity: Option<f64>,
}
impl Vesting {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Vesting {
        Vesting {
            vesting_date: None,
            symbol: None,
            strike_price: None,
            vesting_percentage: None,
            other_vest_amount: None,
            other_vest_percentage: None,
            vested_balance: None,
            un_vested_balance: None,
            vested_quantity: None,
            un_vested_quantity: None,
        }
    }
}
/// Converts the Vesting value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Vesting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.symbol
                .as_ref()
                .map(|symbol| ["symbol".to_string(), symbol.to_string()].join(",")),
            self.strike_price.as_ref().map(|strike_price| {
                ["strikePrice".to_string(), strike_price.to_string()].join(",")
            }),
            self.vesting_percentage.as_ref().map(|vesting_percentage| {
                [
                    "vestingPercentage".to_string(),
                    vesting_percentage.to_string(),
                ]
                .join(",")
            }),
            self.other_vest_amount.as_ref().map(|other_vest_amount| {
                ["otherVestAmount".to_string(), other_vest_amount.to_string()].join(",")
            }),
            self.other_vest_percentage
                .as_ref()
                .map(|other_vest_percentage| {
                    [
                        "otherVestPercentage".to_string(),
                        other_vest_percentage.to_string(),
                    ]
                    .join(",")
                }),
            self.vested_balance.as_ref().map(|vested_balance| {
                ["vestedBalance".to_string(), vested_balance.to_string()].join(",")
            }),
            self.un_vested_balance.as_ref().map(|un_vested_balance| {
                ["unVestedBalance".to_string(), un_vested_balance.to_string()].join(",")
            }),
            self.vested_quantity.as_ref().map(|vested_quantity| {
                ["vestedQuantity".to_string(), vested_quantity.to_string()].join(",")
            }),
            self.un_vested_quantity.as_ref().map(|un_vested_quantity| {
                [
                    "unVestedQuantity".to_string(),
                    un_vested_quantity.to_string(),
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
/// Converts Query Parameters representation (style=form, explode=false) to a Vesting value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Vesting {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub vesting_date: Vec<chrono::naive::NaiveDate>,
            pub symbol: Vec<String>,
            pub strike_price: Vec<f64>,
            pub vesting_percentage: Vec<f64>,
            pub other_vest_amount: Vec<f64>,
            pub other_vest_percentage: Vec<f64>,
            pub vested_balance: Vec<f64>,
            pub un_vested_balance: Vec<f64>,
            pub vested_quantity: Vec<f64>,
            pub un_vested_quantity: Vec<f64>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Vesting".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "vestingDate" => intermediate_rep.vesting_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "symbol" => intermediate_rep.symbol.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "strikePrice" => intermediate_rep.strike_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "vestingPercentage" => intermediate_rep.vesting_percentage.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "otherVestAmount" => intermediate_rep.other_vest_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "otherVestPercentage" => intermediate_rep.other_vest_percentage.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "vestedBalance" => intermediate_rep.vested_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unVestedBalance" => intermediate_rep.un_vested_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "vestedQuantity" => intermediate_rep.vested_quantity.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unVestedQuantity" => intermediate_rep.un_vested_quantity.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Vesting".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Vesting {
            vesting_date: intermediate_rep.vesting_date.into_iter().next(),
            symbol: intermediate_rep.symbol.into_iter().next(),
            strike_price: intermediate_rep.strike_price.into_iter().next(),
            vesting_percentage: intermediate_rep.vesting_percentage.into_iter().next(),
            other_vest_amount: intermediate_rep.other_vest_amount.into_iter().next(),
            other_vest_percentage: intermediate_rep.other_vest_percentage.into_iter().next(),
            vested_balance: intermediate_rep.vested_balance.into_iter().next(),
            un_vested_balance: intermediate_rep.un_vested_balance.into_iter().next(),
            vested_quantity: intermediate_rep.vested_quantity.into_iter().next(),
            un_vested_quantity: intermediate_rep.un_vested_quantity.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Vesting>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Vesting>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Vesting - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Vesting> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Vesting as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Vesting - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
