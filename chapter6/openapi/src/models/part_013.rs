use super::*;
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<FiAttribute> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <FiAttribute as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into FiAttribute - {err}"#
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
            key_result = string_iter.next();
        }
        std::result::Result::Ok(FiPortion {
            asset_class: intermediate_rep.asset_class.into_iter().next(),
            percent: intermediate_rep.percent.into_iter().next(),
        })
    }
}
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
    /// Value for a unique identifier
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
    #[serde(rename = "accountType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<models::AccountType>,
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
            pub account_type: Vec<models::AccountType>,
            pub institution_name: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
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
                        <models::AccountType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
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
            key_result = string_iter.next();
        }
        std::result::Result::Ok(FundingSource {
            account_id: intermediate_rep.account_id.into_iter().next(),
            account_number_display: intermediate_rep.account_number_display.into_iter().next(),
            account_type: intermediate_rep.account_type.into_iter().next(),
            institution_name: intermediate_rep.institution_name.into_iter().next(),
        })
    }
}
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
/// REST application constraint (Hypermedia As The Engine Of Application State)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct HateoasLink {
    /// URL to invoke the action on the resource
    #[serde(rename = "href")]
    #[validate(custom(function = "check_xss_string"))]
    pub href: String,
    /// HTTP Method to use for the request
    #[serde(rename = "action")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<models::HttpAction>,
    /// Relation of this link to its containing entity, as defined by and with many example relation values at [IETF RFC5988](https://datatracker.ietf.org/doc/html/rfc5988)
    #[serde(rename = "rel")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,
    /// Content-types that can be used in the Accept header
    #[serde(rename = "types")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<models::ContentTypes>>,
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
            self.rel
                .as_ref()
                .map(|rel| ["rel".to_string(), rel.to_string()].join(",")),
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
            pub action: Vec<models::HttpAction>,
            pub rel: Vec<String>,
            pub types: Vec<Vec<models::ContentTypes>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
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
                        <models::HttpAction as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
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
            key_result = string_iter.next();
        }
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
    /// Value for a unique identifier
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "originalPurchaseDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_purchase_date: Option<chrono::naive::NaiveDate>,
    /// Price of holding at the time of purchase
    #[serde(rename = "purchasedPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchased_price: Option<f64>,
    /// Ranges from 0.0 - 1.0 indicates the adjustment to the calculation of the market value. 'currentUnitPrice * quantity * currentAmortizationFactor =  marketValue'
    #[serde(rename = "currentAmortizationFactor")]
    #[validate(range(min = 0f64, max = 1f64))]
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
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
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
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
            self.holding_name.as_ref().map(|holding_name| {
                ["holdingName".to_string(), holding_name.to_string()].join(",")
            }),
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.symbol
                .as_ref()
                .map(|symbol| ["symbol".to_string(), symbol.to_string()].join(",")),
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
            self.digital_units.as_ref().map(|digital_units| {
                ["digitalUnits".to_string(), digital_units.to_string()].join(",")
            }),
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
            pub fi_attributes: Vec<Vec<models::FiAttribute>>,
            pub tax_lots: Vec<Vec<models::TaxLot>>,
            pub digital_units: Vec<String>,
            pub security: Vec<models::HoldingSecurity>,
        }
        let mut intermediate_rep = IntermediateRep::default();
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
            key_result = string_iter.next();
        }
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
    SweepSecurity(models::SweepSecurity),
}
