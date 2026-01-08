use super::*;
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
/// A sweep security
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct SweepSecurity {
    #[serde(rename = "securityCategory")]
    pub security_category: crate::types::Object,
    /// Balance of funds in account
    #[serde(rename = "currentBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<f64>,
    /// Balance of funds available for use
    #[serde(rename = "availableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_balance: Option<f64>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "balanceAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_as_of: Option<chrono::DateTime<chrono::Utc>>,
    /// Whether or not checks can be written on the account
    #[serde(rename = "checks")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checks: Option<bool>,
}
impl SweepSecurity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(security_category: crate::types::Object) -> SweepSecurity {
        SweepSecurity {
            security_category,
            current_balance: None,
            available_balance: None,
            balance_as_of: None,
            checks: None,
        }
    }
}
/// Converts the SweepSecurity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for SweepSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.current_balance.as_ref().map(|current_balance| {
                ["currentBalance".to_string(), current_balance.to_string()].join(",")
            }),
            self.available_balance.as_ref().map(|available_balance| {
                [
                    "availableBalance".to_string(),
                    available_balance.to_string(),
                ]
                .join(",")
            }),
            self.checks
                .as_ref()
                .map(|checks| ["checks".to_string(), checks.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a SweepSecurity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for SweepSecurity {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub security_category: Vec<crate::types::Object>,
            pub current_balance: Vec<f64>,
            pub available_balance: Vec<f64>,
            pub balance_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub checks: Vec<bool>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing SweepSecurity".to_string(),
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
                    "currentBalance" => intermediate_rep.current_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "availableBalance" => intermediate_rep.available_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceAsOf" => intermediate_rep.balance_as_of.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "checks" => intermediate_rep.checks.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing SweepSecurity".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(SweepSecurity {
            security_category: intermediate_rep
                .security_category
                .into_iter()
                .next()
                .ok_or_else(|| "securityCategory missing in SweepSecurity".to_string())?,
            current_balance: intermediate_rep.current_balance.into_iter().next(),
            available_balance: intermediate_rep.available_balance.into_iter().next(),
            balance_as_of: intermediate_rep.balance_as_of.into_iter().next(),
            checks: intermediate_rep.checks.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<SweepSecurity>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<SweepSecurity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for SweepSecurity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<SweepSecurity> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <SweepSecurity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into SweepSecurity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Block of securities receiving the same tax treatment
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TaxLot {
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
            key_result = string_iter.next();
        }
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
/// The network technology used for this telephone. One of CELLULAR, LANDLINE, PAGER, SATELLITE, or VOIP
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum TelephoneNetwork {
    #[serde(rename = "CELLULAR")]
    Cellular,
    #[serde(rename = "LANDLINE")]
    Landline,
    #[serde(rename = "PAGER")]
    Pager,
    #[serde(rename = "SATELLITE")]
    Satellite,
    #[serde(rename = "VOIP")]
    Voip,
}
impl validator::Validate for TelephoneNetwork {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for TelephoneNetwork {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            TelephoneNetwork::Cellular => write!(f, "CELLULAR"),
            TelephoneNetwork::Landline => write!(f, "LANDLINE"),
            TelephoneNetwork::Pager => write!(f, "PAGER"),
            TelephoneNetwork::Satellite => write!(f, "SATELLITE"),
            TelephoneNetwork::Voip => write!(f, "VOIP"),
        }
    }
}
impl std::str::FromStr for TelephoneNetwork {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CELLULAR" => std::result::Result::Ok(TelephoneNetwork::Cellular),
            "LANDLINE" => std::result::Result::Ok(TelephoneNetwork::Landline),
            "PAGER" => std::result::Result::Ok(TelephoneNetwork::Pager),
            "SATELLITE" => std::result::Result::Ok(TelephoneNetwork::Satellite),
            "VOIP" => std::result::Result::Ok(TelephoneNetwork::Voip),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Standard for international phone numbers
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TelephoneNumber {
    /// Purpose of the phone number: HOME, BUSINESS, PERSONAL, FAX, or BOTH. BOTH indicates number is used for both HOME and BUSINESS purposes. `CELL` value is deprecated in v6.3, replaced as a `network` value
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::TelephoneNumberPurpose>,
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
    #[serde(rename = "network")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<models::TelephoneNetwork>,
    /// Whether this is the primary and first telephone number to call
    #[serde(rename = "primary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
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
            self.country
                .as_ref()
                .map(|country| ["country".to_string(), country.to_string()].join(",")),
            self.number
                .as_ref()
                .map(|number| ["number".to_string(), number.to_string()].join(",")),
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
            pub r_type: Vec<models::TelephoneNumberPurpose>,
            pub country: Vec<String>,
            pub number: Vec<String>,
            pub network: Vec<models::TelephoneNetwork>,
            pub primary: Vec<bool>,
        }
        let mut intermediate_rep = IntermediateRep::default();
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
                        <models::TelephoneNumberPurpose as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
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
                        <models::TelephoneNetwork as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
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
            key_result = string_iter.next();
        }
        std::result::Result::Ok(TelephoneNumber {
            r_type: intermediate_rep.r_type.into_iter().next(),
            country: intermediate_rep.country.into_iter().next(),
            number: intermediate_rep.number.into_iter().next(),
            network: intermediate_rep.network.into_iter().next(),
            primary: intermediate_rep.primary.into_iter().next(),
        })
    }
}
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
/// A telephone number that can contain optional text for an arbitrary length telephone extension number
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TelephoneNumberPlusExtension {
    /// Purpose of the phone number: HOME, BUSINESS, PERSONAL, FAX, or BOTH. BOTH indicates number is used for both HOME and BUSINESS purposes. `CELL` value is deprecated in v6.3, replaced as a `network` value
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::TelephoneNumberPurpose>,
    /// Country calling codes defined by ITU-T recommendations E.123 and E.164, such as '+1' for United States and Canada, see [List_of_country_calling_codes](https://en.wikipedia.org/wiki/List_of_country_calling_codes)
    #[serde(rename = "country")]
    #[validate(
        length(min = 1, max = 4),
        regex(path = *RE_TELEPHONENUMBERPLUSEXTENSION_COUNTRY),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Telephone subscriber number defined by ITU-T recommendation E.164
    #[serde(rename = "number")]
    #[validate(
        length(max = 15),
        regex(path = *RE_TELEPHONENUMBERPLUSEXTENSION_NUMBER),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// The network technology used for this telephone. One of CELLULAR, LANDLINE, PAGER, SATELLITE, or VOIP
    #[serde(rename = "network")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<models::TelephoneNetwork>,
    /// Whether this is the primary and first telephone number to call
    #[serde(rename = "primary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
    /// An arbitrary length telephone number extension
    #[serde(rename = "extension")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
}
impl TelephoneNumberPlusExtension {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TelephoneNumberPlusExtension {
        TelephoneNumberPlusExtension {
            r_type: None,
            country: None,
            number: None,
            network: None,
            primary: None,
            extension: None,
        }
    }
}
/// Converts the TelephoneNumberPlusExtension value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TelephoneNumberPlusExtension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.country
                .as_ref()
                .map(|country| ["country".to_string(), country.to_string()].join(",")),
            self.number
                .as_ref()
                .map(|number| ["number".to_string(), number.to_string()].join(",")),
            self.primary
                .as_ref()
                .map(|primary| ["primary".to_string(), primary.to_string()].join(",")),
            self.extension
                .as_ref()
                .map(|extension| ["extension".to_string(), extension.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a TelephoneNumberPlusExtension value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TelephoneNumberPlusExtension {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub r_type: Vec<models::TelephoneNumberPurpose>,
            pub country: Vec<String>,
            pub number: Vec<String>,
            pub network: Vec<models::TelephoneNetwork>,
            pub primary: Vec<bool>,
            pub extension: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TelephoneNumberPlusExtension".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::TelephoneNumberPurpose as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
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
                        <models::TelephoneNetwork as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "primary" => intermediate_rep.primary.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "extension" => intermediate_rep.extension.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TelephoneNumberPlusExtension".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(TelephoneNumberPlusExtension {
            r_type: intermediate_rep.r_type.into_iter().next(),
            country: intermediate_rep.country.into_iter().next(),
            number: intermediate_rep.number.into_iter().next(),
            network: intermediate_rep.network.into_iter().next(),
            primary: intermediate_rep.primary.into_iter().next(),
            extension: intermediate_rep.extension.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TelephoneNumberPlusExtension>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<TelephoneNumberPlusExtension>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TelephoneNumberPlusExtension - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TelephoneNumberPlusExtension> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TelephoneNumberPlusExtension as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TelephoneNumberPlusExtension - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
