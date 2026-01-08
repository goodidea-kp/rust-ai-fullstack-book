use super::*;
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
            self.par_value
                .as_ref()
                .map(|par_value| ["parValue".to_string(), par_value.to_string()].join(",")),
            self.coupon_rate
                .as_ref()
                .map(|coupon_rate| ["couponRate".to_string(), coupon_rate.to_string()].join(",")),
            self.call_price
                .as_ref()
                .map(|call_price| ["callPrice".to_string(), call_price.to_string()].join(",")),
            self.yield_to_call.as_ref().map(|yield_to_call| {
                ["yieldToCall".to_string(), yield_to_call.to_string()].join(",")
            }),
            self.yield_to_maturity.as_ref().map(|yield_to_maturity| {
                ["yieldToMaturity".to_string(), yield_to_maturity.to_string()].join(",")
            }),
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
            key_result = string_iter.next();
        }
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
    /// String of maximum length 64
    #[serde(rename = "line1")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line1: Option<String>,
    /// String of maximum length 64
    #[serde(rename = "line2")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,
    /// String of maximum length 64
    #[serde(rename = "line3")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line3: Option<String>,
    /// String of maximum length 64
    #[serde(rename = "city")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// String of maximum length 64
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
    #[serde(rename = "country")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<models::Iso3166CountryCode>,
    /// Type of address location. One of BUSINESS, DELIVERY, HOME, MAILING
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::DeliveryAddressType>,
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
            pub country: Vec<models::Iso3166CountryCode>,
            pub r_type: Vec<models::DeliveryAddressType>,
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
                        <models::Iso3166CountryCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::DeliveryAddressType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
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
            key_result = string_iter.next();
        }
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
/// The location type of an address
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DeliveryAddressType {
    #[serde(rename = "BUSINESS")]
    Business,
    #[serde(rename = "DELIVERY")]
    Delivery,
    #[serde(rename = "HOME")]
    Home,
    #[serde(rename = "MAILING")]
    Mailing,
}
impl validator::Validate for DeliveryAddressType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for DeliveryAddressType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DeliveryAddressType::Business => write!(f, "BUSINESS"),
            DeliveryAddressType::Delivery => write!(f, "DELIVERY"),
            DeliveryAddressType::Home => write!(f, "HOME"),
            DeliveryAddressType::Mailing => write!(f, "MAILING"),
        }
    }
}
impl std::str::FromStr for DeliveryAddressType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BUSINESS" => std::result::Result::Ok(DeliveryAddressType::Business),
            "DELIVERY" => std::result::Result::Ok(DeliveryAddressType::Delivery),
            "HOME" => std::result::Result::Ok(DeliveryAddressType::Home),
            "MAILING" => std::result::Result::Ok(DeliveryAddressType::Mailing),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Information for a deposit account type
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct DepositAccount {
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
        regex(path = *RE_DEPOSITACCOUNT_BANK_INSTITUTION_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_institution_id: Option<String>,
    /// The Canadian 5-digit Transit number associated with the account number, including leading zeros
    #[serde(rename = "bankTransitId")]
    #[validate(
        regex(path = *RE_DEPOSITACCOUNT_BANK_TRANSIT_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_transit_id: Option<String>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "balanceAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_as_of: Option<chrono::DateTime<chrono::Utc>>,
    /// The periodic (usually monthly) interest rate earned on account balances
    #[serde(rename = "earnedInterest")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earned_interest: Option<models::InterestRate>,
    /// Balance of funds in account
    #[serde(rename = "currentBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<f64>,
    /// Day's opening fund balance
    #[serde(rename = "openingDayBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_day_balance: Option<f64>,
    /// Balance of funds available for use
    #[serde(rename = "availableBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_balance: Option<f64>,
    /// Annual Percentage Yield
    #[serde(rename = "annualPercentageYield")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annual_percentage_yield: Option<f64>,
    /// YTD Interest
    #[serde(rename = "interestYtd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_ytd: Option<f64>,
    /// Term of CD in months
    #[serde(rename = "term")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<i32>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "maturityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maturity_date: Option<chrono::naive::NaiveDate>,
    /// If `true`, the account is currently under arbitration
    #[serde(rename = "underArbitration")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub under_arbitration: Option<bool>,
    /// Whether customer has opted-in to coverage for FI to allow transactions which overdraw their account balance due to a debit card payment or ATM withdrawal
    #[serde(rename = "overdraftOptIn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdraft_opt_in: Option<bool>,
    /// Whether account currently has a negative or overdrafted account balance
    #[serde(rename = "overdrafted")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdrafted: Option<bool>,
    /// Whether customer has arranged alternate funding source(s) for FI to authorize and pay transactions on their account which might otherwise be declined or cause an overdraft on the account
    #[serde(rename = "overdraftProtectionFunded")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdraft_protection_funded: Option<bool>,
    /// List of the customer's alternate funding sources from which FI can transfer funds to cover transactions if customer has overdraft protection from a consented account. In the order of which accounts will be attempted to transfer the coverage amount needed. Contains masked or truncated account number or nickname, account type and/or institution name for full clarity on an internal or external funding source
    #[serde(rename = "overdraftFundingSources")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdraft_funding_sources: Option<Vec<models::FundingSource>>,
    /// Transactions on the deposit account. Deprecated in release V6.3.1 and will be removed in next major release. Transactions are returned in the `searchForAccountTransactions` operation response.
    #[serde(rename = "transactions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<Vec<models::DepositTransaction>>,
}
impl DepositAccount {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> DepositAccount {
        DepositAccount {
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
            earned_interest: None,
            current_balance: None,
            opening_day_balance: None,
            available_balance: None,
            annual_percentage_yield: None,
            interest_ytd: None,
            term: None,
            maturity_date: None,
            under_arbitration: None,
            overdraft_opt_in: None,
            overdrafted: None,
            overdraft_protection_funded: None,
            overdraft_funding_sources: None,
            transactions: None,
        }
    }
}
/// Converts the DepositAccount value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for DepositAccount {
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
            self.current_balance.as_ref().map(|current_balance| {
                ["currentBalance".to_string(), current_balance.to_string()].join(",")
            }),
            self.opening_day_balance
                .as_ref()
                .map(|opening_day_balance| {
                    [
                        "openingDayBalance".to_string(),
                        opening_day_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.available_balance.as_ref().map(|available_balance| {
                [
                    "availableBalance".to_string(),
                    available_balance.to_string(),
                ]
                .join(",")
            }),
            self.annual_percentage_yield
                .as_ref()
                .map(|annual_percentage_yield| {
                    [
                        "annualPercentageYield".to_string(),
                        annual_percentage_yield.to_string(),
                    ]
                    .join(",")
                }),
            self.interest_ytd.as_ref().map(|interest_ytd| {
                ["interestYtd".to_string(), interest_ytd.to_string()].join(",")
            }),
            self.term
                .as_ref()
                .map(|term| ["term".to_string(), term.to_string()].join(",")),
            self.under_arbitration.as_ref().map(|under_arbitration| {
                [
                    "underArbitration".to_string(),
                    under_arbitration.to_string(),
                ]
                .join(",")
            }),
            self.overdraft_opt_in.as_ref().map(|overdraft_opt_in| {
                ["overdraftOptIn".to_string(), overdraft_opt_in.to_string()].join(",")
            }),
            self.overdrafted
                .as_ref()
                .map(|overdrafted| ["overdrafted".to_string(), overdrafted.to_string()].join(",")),
            self.overdraft_protection_funded
                .as_ref()
                .map(|overdraft_protection_funded| {
                    [
                        "overdraftProtectionFunded".to_string(),
                        overdraft_protection_funded.to_string(),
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
