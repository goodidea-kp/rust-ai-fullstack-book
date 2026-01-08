use super::*;
/// A paginated array of account statements
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Statements {
    /// Offset IDs for navigating result sets
    #[serde(rename = "page")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<models::PageMetadata>,
    /// Resource URLs for navigating result sets
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<models::PageMetadataLinks>,
    /// An array of Statement, each with its HATEOAS link to retrieve the account statement
    #[serde(rename = "statements")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statements: Option<Vec<models::Statement>>,
}
impl Statements {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Statements {
        Statements {
            page: None,
            links: None,
            statements: None,
        }
    }
}
/// Converts the Statements value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Statements {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Statements value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Statements {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub page: Vec<models::PageMetadata>,
            pub links: Vec<models::PageMetadataLinks>,
            pub statements: Vec<Vec<models::Statement>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Statements".to_string(),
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
                    "statements" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Statements"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Statements".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Statements {
            page: intermediate_rep.page.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            statements: intermediate_rep.statements.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Statements>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Statements>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Statements - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Statements> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Statements as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Statements - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
            key_result = string_iter.next();
        }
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
/// String of maximum length 255
#[derive(Debug, Clone, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct String255(String);
impl validator::Validate for String255 {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::convert::From<String> for String255 {
    fn from(x: String) -> Self {
        String255(x)
    }
}
impl std::fmt::Display for String255 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
impl std::str::FromStr for String255 {
    type Err = std::string::ParseError;
    fn from_str(x: &str) -> std::result::Result<Self, Self::Err> {
        std::result::Result::Ok(String255(x.to_string()))
    }
}
impl std::convert::From<String255> for String {
    fn from(x: String255) -> Self {
        x.0
    }
}
/// String of maximum length 64
#[derive(Debug, Clone, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct String64(String);
impl validator::Validate for String64 {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::convert::From<String> for String64 {
    fn from(x: String) -> Self {
        String64(x)
    }
}
impl std::fmt::Display for String64 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
impl std::str::FromStr for String64 {
    type Err = std::string::ParseError;
    fn from_str(x: &str) -> std::result::Result<Self, Self::Err> {
        std::result::Result::Ok(String64(x.to_string()))
    }
}
impl std::convert::From<String64> for String {
    fn from(x: String64) -> Self {
        x.0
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

mod deref_impls {
    use super::*;
    impl std::ops::Deref for String255 {
        type Target = String;
        fn deref(&self) -> &String {
            &self.0
        }
    }
    impl std::ops::DerefMut for String255 {
        fn deref_mut(&mut self) -> &mut String {
            &mut self.0
        }
    }
    impl std::ops::Deref for String64 {
        type Target = String;
        fn deref(&self) -> &String {
            &self.0
        }
    }
    impl std::ops::DerefMut for String64 {
        fn deref_mut(&mut self) -> &mut String {
            &mut self.0
        }
    }
}
