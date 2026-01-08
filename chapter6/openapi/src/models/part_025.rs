use super::*;
/// An optionally paginated array of reward categories
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct RewardCategories {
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
    /// Array of reward categories
    #[serde(rename = "rewardCategories")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_categories: Option<Vec<models::RewardCategory>>,
}
impl RewardCategories {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> RewardCategories {
        RewardCategories {
            page: None,
            links: None,
            reward_categories: None,
        }
    }
}
/// Converts the RewardCategories value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for RewardCategories {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a RewardCategories value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for RewardCategories {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub page: Vec<models::PageMetadata>,
            pub links: Vec<models::PageMetadataLinks>,
            pub reward_categories: Vec<Vec<models::RewardCategory>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing RewardCategories".to_string(),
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
                    "rewardCategories" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardCategories"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing RewardCategories".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(RewardCategories {
            page: intermediate_rep.page.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            reward_categories: intermediate_rep.reward_categories.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<RewardCategories>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<RewardCategories>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for RewardCategories - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<RewardCategories> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <RewardCategories as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into RewardCategories - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Reward category used to calculate rewards on a transaction
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct RewardCategory {
    /// Value for a unique identifier
    #[serde(rename = "rewardProgramId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_program_id: Option<String>,
    /// Reward category name
    #[serde(rename = "categoryName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_name: Option<String>,
    /// Value for a unique identifier
    #[serde(rename = "categoryId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
    /// Factor used to calculate rewards accrued
    #[serde(rename = "multiplier")]
    #[validate(range(min = 0f64))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplier: Option<f64>,
    /// Description of the reward category
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
}
impl RewardCategory {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> RewardCategory {
        RewardCategory {
            reward_program_id: None,
            category_name: None,
            category_id: None,
            multiplier: None,
            description: None,
            fi_attributes: None,
        }
    }
}
/// Converts the RewardCategory value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for RewardCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.reward_program_id.as_ref().map(|reward_program_id| {
                ["rewardProgramId".to_string(), reward_program_id.to_string()].join(",")
            }),
            self.category_name.as_ref().map(|category_name| {
                ["categoryName".to_string(), category_name.to_string()].join(",")
            }),
            self.category_id
                .as_ref()
                .map(|category_id| ["categoryId".to_string(), category_id.to_string()].join(",")),
            self.multiplier
                .as_ref()
                .map(|multiplier| ["multiplier".to_string(), multiplier.to_string()].join(",")),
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
/// Converts Query Parameters representation (style=form, explode=false) to a RewardCategory value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for RewardCategory {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub reward_program_id: Vec<String>,
            pub category_name: Vec<String>,
            pub category_id: Vec<String>,
            pub multiplier: Vec<f64>,
            pub description: Vec<String>,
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
                        "Missing value while parsing RewardCategory".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "rewardProgramId" => intermediate_rep.reward_program_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "categoryName" => intermediate_rep.category_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "categoryId" => intermediate_rep.category_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "multiplier" => intermediate_rep.multiplier.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardCategory"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing RewardCategory".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(RewardCategory {
            reward_program_id: intermediate_rep.reward_program_id.into_iter().next(),
            category_name: intermediate_rep.category_name.into_iter().next(),
            category_id: intermediate_rep.category_id.into_iter().next(),
            multiplier: intermediate_rep.multiplier.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<RewardCategory>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<RewardCategory>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for RewardCategory - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<RewardCategory> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <RewardCategory as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into RewardCategory - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Details of a single membership in a reward programs
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct RewardMembership {
    /// accountIds associated to the reward program
    #[serde(rename = "accountIds")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_ids: Option<Vec<models::Identifier>>,
    /// Value for a unique identifier
    #[serde(rename = "customerId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    /// Value for a unique identifier
    #[serde(rename = "memberId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// Reward program membership number
    #[serde(rename = "memberNumber")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_number: Option<String>,
    /// If the reward program is tiered, member's current tier
    #[serde(rename = "memberTier")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_tier: Option<String>,
    /// BUSINESS or CONSUMER membership
    #[serde(rename = "businessOrConsumer")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_or_consumer: Option<models::BusinessOrConsumer>,
    /// Array of balances
    #[serde(rename = "balances")]
    #[validate(length(min = 1), nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balances: Option<Vec<models::RewardBalance>>,
}
impl RewardMembership {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> RewardMembership {
        RewardMembership {
            account_ids: None,
            customer_id: None,
            member_id: None,
            member_number: None,
            member_tier: None,
            business_or_consumer: None,
            balances: None,
        }
    }
}
/// Converts the RewardMembership value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for RewardMembership {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_ids.as_ref().map(|account_ids| {
                [
                    "accountIds".to_string(),
                    account_ids
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                ]
                .join(",")
            }),
            self.customer_id
                .as_ref()
                .map(|customer_id| ["customerId".to_string(), customer_id.to_string()].join(",")),
            self.member_id
                .as_ref()
                .map(|member_id| ["memberId".to_string(), member_id.to_string()].join(",")),
            self.member_number.as_ref().map(|member_number| {
                ["memberNumber".to_string(), member_number.to_string()].join(",")
            }),
            self.member_tier
                .as_ref()
                .map(|member_tier| ["memberTier".to_string(), member_tier.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a RewardMembership value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for RewardMembership {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_ids: Vec<Vec<models::Identifier>>,
            pub customer_id: Vec<String>,
            pub member_id: Vec<String>,
            pub member_number: Vec<String>,
            pub member_tier: Vec<String>,
            pub business_or_consumer: Vec<models::BusinessOrConsumer>,
            pub balances: Vec<Vec<models::RewardBalance>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing RewardMembership".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    "accountIds" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardMembership"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "customerId" => intermediate_rep.customer_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "memberId" => intermediate_rep.member_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "memberNumber" => intermediate_rep.member_number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "memberTier" => intermediate_rep.member_tier.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "businessOrConsumer" => intermediate_rep.business_or_consumer.push(
                        <models::BusinessOrConsumer as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "balances" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardMembership"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing RewardMembership".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(RewardMembership {
            account_ids: intermediate_rep.account_ids.into_iter().next(),
            customer_id: intermediate_rep.customer_id.into_iter().next(),
            member_id: intermediate_rep.member_id.into_iter().next(),
            member_number: intermediate_rep.member_number.into_iter().next(),
            member_tier: intermediate_rep.member_tier.into_iter().next(),
            business_or_consumer: intermediate_rep.business_or_consumer.into_iter().next(),
            balances: intermediate_rep.balances.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<RewardMembership>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<RewardMembership>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for RewardMembership - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<RewardMembership> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <RewardMembership as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into RewardMembership - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Reward program detail
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct RewardProgram {
    /// Value for a unique identifier
    #[serde(rename = "rewardProgramId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_program_id: Option<String>,
    /// Name of reward program
    #[serde(rename = "programName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_name: Option<String>,
    /// URL of reward program
    #[serde(rename = "programUrl")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_url: Option<String>,
    /// Array of reward memberships
    #[serde(rename = "memberships")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memberships: Option<Vec<models::RewardMembership>>,
    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
}
impl RewardProgram {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> RewardProgram {
        RewardProgram {
            reward_program_id: None,
            program_name: None,
            program_url: None,
            memberships: None,
            fi_attributes: None,
        }
    }
}
/// Converts the RewardProgram value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for RewardProgram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.reward_program_id.as_ref().map(|reward_program_id| {
                ["rewardProgramId".to_string(), reward_program_id.to_string()].join(",")
            }),
            self.program_name.as_ref().map(|program_name| {
                ["programName".to_string(), program_name.to_string()].join(",")
            }),
            self.program_url
                .as_ref()
                .map(|program_url| ["programUrl".to_string(), program_url.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a RewardProgram value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for RewardProgram {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub reward_program_id: Vec<String>,
            pub program_name: Vec<String>,
            pub program_url: Vec<String>,
            pub memberships: Vec<Vec<models::RewardMembership>>,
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
                        "Missing value while parsing RewardProgram".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "rewardProgramId" => intermediate_rep.reward_program_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "programName" => intermediate_rep.program_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "programUrl" => intermediate_rep.program_url.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "memberships" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardProgram"
                                .to_string(),
                        );
                    }
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardProgram"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing RewardProgram".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(RewardProgram {
            reward_program_id: intermediate_rep.reward_program_id.into_iter().next(),
            program_name: intermediate_rep.program_name.into_iter().next(),
            program_url: intermediate_rep.program_url.into_iter().next(),
            memberships: intermediate_rep.memberships.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<RewardProgram>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<RewardProgram>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for RewardProgram - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<RewardProgram> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <RewardProgram as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into RewardProgram - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// An optionally paginated array of reward programs
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct RewardPrograms {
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
    /// Array of reward programs
    #[serde(rename = "rewardPrograms")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_programs: Option<Vec<models::RewardProgram>>,
}
impl RewardPrograms {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> RewardPrograms {
        RewardPrograms {
            page: None,
            links: None,
            reward_programs: None,
        }
    }
}
/// Converts the RewardPrograms value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for RewardPrograms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a RewardPrograms value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for RewardPrograms {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub page: Vec<models::PageMetadata>,
            pub links: Vec<models::PageMetadataLinks>,
            pub reward_programs: Vec<Vec<models::RewardProgram>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing RewardPrograms".to_string(),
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
                    "rewardPrograms" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardPrograms"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing RewardPrograms".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(RewardPrograms {
            page: intermediate_rep.page.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            reward_programs: intermediate_rep.reward_programs.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<RewardPrograms>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<RewardPrograms>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for RewardPrograms - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<RewardPrograms> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <RewardPrograms as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into RewardPrograms - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
