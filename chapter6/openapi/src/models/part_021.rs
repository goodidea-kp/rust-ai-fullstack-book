use super::*;
impl std::fmt::Display for OrderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            OrderType::Buy => write!(f, "BUY"),
            OrderType::Buytocover => write!(f, "BUYTOCOVER"),
            OrderType::Buytoopen => write!(f, "BUYTOOPEN"),
            OrderType::Sell => write!(f, "SELL"),
            OrderType::Sellclose => write!(f, "SELLCLOSE"),
            OrderType::Sellshort => write!(f, "SELLSHORT"),
            OrderType::Selltocover => write!(f, "SELLTOCOVER"),
            OrderType::Selltoopen => write!(f, "SELLTOOPEN"),
        }
    }
}
impl std::str::FromStr for OrderType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BUY" => std::result::Result::Ok(OrderType::Buy),
            "BUYTOCOVER" => std::result::Result::Ok(OrderType::Buytocover),
            "BUYTOOPEN" => std::result::Result::Ok(OrderType::Buytoopen),
            "SELL" => std::result::Result::Ok(OrderType::Sell),
            "SELLCLOSE" => std::result::Result::Ok(OrderType::Sellclose),
            "SELLSHORT" => std::result::Result::Ok(OrderType::Sellshort),
            "SELLTOCOVER" => std::result::Result::Ok(OrderType::Selltocover),
            "SELLTOOPEN" => std::result::Result::Ok(OrderType::Selltoopen),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Any other kind of security
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct OtherSecurity {
    #[serde(rename = "securityCategory")]
    pub security_category: crate::types::Object,
    /// Description of other security
    #[serde(rename = "typeDescription")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_description: Option<String>,
}
impl OtherSecurity {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(security_category: crate::types::Object) -> OtherSecurity {
        OtherSecurity {
            security_category,
            type_description: None,
        }
    }
}
/// Converts the OtherSecurity value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for OtherSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> =
            vec![self.type_description.as_ref().map(|type_description| {
                ["typeDescription".to_string(), type_description.to_string()].join(",")
            })];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a OtherSecurity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for OtherSecurity {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub security_category: Vec<crate::types::Object>,
            pub type_description: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing OtherSecurity".to_string(),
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
                    "typeDescription" => intermediate_rep.type_description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing OtherSecurity".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(OtherSecurity {
            security_category: intermediate_rep
                .security_category
                .into_iter()
                .next()
                .ok_or_else(|| "securityCategory missing in OtherSecurity".to_string())?,
            type_description: intermediate_rep.type_description.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<OtherSecurity>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<OtherSecurity>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for OtherSecurity - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<OtherSecurity> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <OtherSecurity as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into OtherSecurity - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Offset IDs for paginated result sets
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PageMetadata {
    /// Opaque identifier. Does not need to be numeric or have any specific pattern. Deprecated in favor of nextPageKey, will be removed with a future major release
    #[serde(rename = "nextOffset")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<String>,
    /// Opaque identifier. Does not need to be numeric or have any specific pattern. Implementation specific
    #[serde(rename = "nextPageKey")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_key: Option<String>,
    /// Opaque identifier. Does not need to be numeric or have any specific pattern. Deprecated in favor of previousPageKey, will be removed with a future major release
    #[serde(rename = "prevOffset")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_offset: Option<String>,
    /// Opaque identifier. Does not need to be numeric or have any specific pattern. Implementation specific
    #[serde(rename = "previousPageKey")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_page_key: Option<String>,
    /// Total number of elements
    #[serde(rename = "totalElements")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_elements: Option<i32>,
}
impl PageMetadata {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PageMetadata {
        PageMetadata {
            next_offset: None,
            next_page_key: None,
            prev_offset: None,
            previous_page_key: None,
            total_elements: None,
        }
    }
}
/// Converts the PageMetadata value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PageMetadata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.next_offset
                .as_ref()
                .map(|next_offset| ["nextOffset".to_string(), next_offset.to_string()].join(",")),
            self.next_page_key.as_ref().map(|next_page_key| {
                ["nextPageKey".to_string(), next_page_key.to_string()].join(",")
            }),
            self.prev_offset
                .as_ref()
                .map(|prev_offset| ["prevOffset".to_string(), prev_offset.to_string()].join(",")),
            self.previous_page_key.as_ref().map(|previous_page_key| {
                ["previousPageKey".to_string(), previous_page_key.to_string()].join(",")
            }),
            self.total_elements.as_ref().map(|total_elements| {
                ["totalElements".to_string(), total_elements.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a PageMetadata value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PageMetadata {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub next_offset: Vec<String>,
            pub next_page_key: Vec<String>,
            pub prev_offset: Vec<String>,
            pub previous_page_key: Vec<String>,
            pub total_elements: Vec<i32>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PageMetadata".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "nextOffset" => intermediate_rep.next_offset.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nextPageKey" => intermediate_rep.next_page_key.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "prevOffset" => intermediate_rep.prev_offset.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "previousPageKey" => intermediate_rep.previous_page_key.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "totalElements" => intermediate_rep.total_elements.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PageMetadata".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(PageMetadata {
            next_offset: intermediate_rep.next_offset.into_iter().next(),
            next_page_key: intermediate_rep.next_page_key.into_iter().next(),
            prev_offset: intermediate_rep.prev_offset.into_iter().next(),
            previous_page_key: intermediate_rep.previous_page_key.into_iter().next(),
            total_elements: intermediate_rep.total_elements.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PageMetadata>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<PageMetadata>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PageMetadata - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PageMetadata> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PageMetadata as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PageMetadata - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Resource URLs for retrieving next or previous datasets
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PageMetadataLinks {
    /// Resource URL for retrieving next dataset
    #[serde(rename = "next")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<models::HateoasLink>,
    /// Resource URL for retrieving previous dataset
    #[serde(rename = "prev")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<models::HateoasLink>,
}
impl PageMetadataLinks {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PageMetadataLinks {
        PageMetadataLinks {
            next: None,
            prev: None,
        }
    }
}
/// Converts the PageMetadataLinks value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PageMetadataLinks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a PageMetadataLinks value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PageMetadataLinks {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub next: Vec<models::HateoasLink>,
            pub prev: Vec<models::HateoasLink>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PageMetadataLinks".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "next" => intermediate_rep.next.push(
                        <models::HateoasLink as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "prev" => intermediate_rep.prev.push(
                        <models::HateoasLink as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PageMetadataLinks".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(PageMetadataLinks {
            next: intermediate_rep.next.into_iter().next(),
            prev: intermediate_rep.prev.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PageMetadataLinks>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<PageMetadataLinks>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PageMetadataLinks - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PageMetadataLinks> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PageMetadataLinks as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PageMetadataLinks - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Base class for results that may be paginated
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaginatedArray {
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
}
impl PaginatedArray {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaginatedArray {
        PaginatedArray {
            page: None,
            links: None,
        }
    }
}
/// Converts the PaginatedArray value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaginatedArray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a PaginatedArray value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaginatedArray {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub page: Vec<models::PageMetadata>,
            pub links: Vec<models::PageMetadataLinks>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaginatedArray".to_string(),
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
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PaginatedArray".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(PaginatedArray {
            page: intermediate_rep.page.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaginatedArray>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<PaginatedArray>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaginatedArray - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PaginatedArray> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaginatedArray as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaginatedArray - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Details of this payment
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaymentDetails {
    /// The amount of payment applied to principal
    #[serde(rename = "principalAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_amount: Option<f64>,
    /// The amount of payment applied to interest
    #[serde(rename = "interestAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_amount: Option<f64>,
    /// The amount of payment applied to life/health/accident insurance on the loan
    #[serde(rename = "insuranceAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_amount: Option<f64>,
    /// The amount of payment applied to escrow
    #[serde(rename = "escrowAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escrow_amount: Option<f64>,
    /// The amount of payment applied to PMI
    #[serde(rename = "pmiAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pmi_amount: Option<f64>,
    /// The amount of payment applied to fees
    #[serde(rename = "feesAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fees_amount: Option<f64>,
}
impl PaymentDetails {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaymentDetails {
        PaymentDetails {
            principal_amount: None,
            interest_amount: None,
            insurance_amount: None,
            escrow_amount: None,
            pmi_amount: None,
            fees_amount: None,
        }
    }
}
/// Converts the PaymentDetails value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaymentDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.principal_amount.as_ref().map(|principal_amount| {
                ["principalAmount".to_string(), principal_amount.to_string()].join(",")
            }),
            self.interest_amount.as_ref().map(|interest_amount| {
                ["interestAmount".to_string(), interest_amount.to_string()].join(",")
            }),
            self.insurance_amount.as_ref().map(|insurance_amount| {
                ["insuranceAmount".to_string(), insurance_amount.to_string()].join(",")
            }),
            self.escrow_amount.as_ref().map(|escrow_amount| {
                ["escrowAmount".to_string(), escrow_amount.to_string()].join(",")
            }),
            self.pmi_amount
                .as_ref()
                .map(|pmi_amount| ["pmiAmount".to_string(), pmi_amount.to_string()].join(",")),
            self.fees_amount
                .as_ref()
                .map(|fees_amount| ["feesAmount".to_string(), fees_amount.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a PaymentDetails value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaymentDetails {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub principal_amount: Vec<f64>,
            pub interest_amount: Vec<f64>,
            pub insurance_amount: Vec<f64>,
            pub escrow_amount: Vec<f64>,
            pub pmi_amount: Vec<f64>,
            pub fees_amount: Vec<f64>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaymentDetails".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "principalAmount" => intermediate_rep.principal_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestAmount" => intermediate_rep.interest_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "insuranceAmount" => intermediate_rep.insurance_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "escrowAmount" => intermediate_rep.escrow_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "pmiAmount" => intermediate_rep.pmi_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "feesAmount" => intermediate_rep.fees_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PaymentDetails".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(PaymentDetails {
            principal_amount: intermediate_rep.principal_amount.into_iter().next(),
            interest_amount: intermediate_rep.interest_amount.into_iter().next(),
            insurance_amount: intermediate_rep.insurance_amount.into_iter().next(),
            escrow_amount: intermediate_rep.escrow_amount.into_iter().next(),
            pmi_amount: intermediate_rep.pmi_amount.into_iter().next(),
            fees_amount: intermediate_rep.fees_amount.into_iter().next(),
        })
    }
}
