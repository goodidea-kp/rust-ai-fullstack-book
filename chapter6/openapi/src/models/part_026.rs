use super::*;
/// Optionally paginated array of account transaction summaries with rewards
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct RewardTransactions {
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
    /// An array of transaction summaries on which the account has earned rewards or adjustments
    #[serde(rename = "rewardTransactions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_transactions: Option<Vec<models::TransactionSummary>>,
}
impl RewardTransactions {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> RewardTransactions {
        RewardTransactions {
            page: None,
            links: None,
            reward_transactions: None,
        }
    }
}
/// Converts the RewardTransactions value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for RewardTransactions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a RewardTransactions value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for RewardTransactions {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub page: Vec<models::PageMetadata>,
            pub links: Vec<models::PageMetadataLinks>,
            pub reward_transactions: Vec<Vec<models::TransactionSummary>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing RewardTransactions".to_string(),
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
                    "rewardTransactions" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardTransactions"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing RewardTransactions".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(RewardTransactions {
            page: intermediate_rep.page.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            reward_transactions: intermediate_rep.reward_transactions.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<RewardTransactions>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<RewardTransactions>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for RewardTransactions - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<RewardTransactions> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <RewardTransactions as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into RewardTransactions - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The type of the reward balance. Example: a reward program awarding \"Stars\" for purchases would use the `POINTS` reward type.   * `CASHBACK`: Rewards balances enumerated using a monetary amount   * `MILES`: Rewards balances enumerated using distance   * `POINTS`: Default when a reward balance is not of type CASHBACK or MILES
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum RewardType {
    #[serde(rename = "CASHBACK")]
    Cashback,
    #[serde(rename = "MILES")]
    Miles,
    #[serde(rename = "POINTS")]
    Points,
}
impl validator::Validate for RewardType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for RewardType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            RewardType::Cashback => write!(f, "CASHBACK"),
            RewardType::Miles => write!(f, "MILES"),
            RewardType::Points => write!(f, "POINTS"),
        }
    }
}
impl std::str::FromStr for RewardType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CASHBACK" => std::result::Result::Ok(RewardType::Cashback),
            "MILES" => std::result::Result::Ok(RewardType::Miles),
            "POINTS" => std::result::Result::Ok(RewardType::Points),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// The terms and conditions data elements for the account rewards
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct RewardsTermsAndConditions {
    /// Value for a unique identifier
    #[serde(rename = "rewardProgramId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_program_id: Option<String>,
    /// Static public-facing URIs which return the reward program's terms and conditions as PDF files or web content
    #[serde(rename = "uris")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uris: Option<Vec<models::TermsAndConditionsUri>>,
    /// Rewards earned for base category transactions
    #[serde(rename = "baseEarning")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_earning: Option<String>,
    /// Rewards earned during bonus period
    #[serde(rename = "bonusEarning")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus_earning: Option<String>,
    /// The type of the reward balance - CASHBACK, MILES, POINTS
    #[serde(rename = "rewardType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_type: Option<models::RewardType>,
    /// What minimum balance is required for initial redemption options
    #[serde(rename = "minimumRedemption")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_redemption: Option<String>,
    /// Whether earned rewards can expire
    #[serde(rename = "pointsExpire")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_expire: Option<bool>,
    /// What are the rules for rewards expiration
    #[serde(rename = "expirationRules")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_rules: Option<String>,
    /// What are the rules for rewards forfeiture
    #[serde(rename = "forfeiture")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forfeiture: Option<String>,
    /// Description of Points Calculation
    #[serde(rename = "pointsCalculation")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_calculation: Option<String>,
    /// Description of Base Points calculation
    #[serde(rename = "basePointsCalculation")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_points_calculation: Option<String>,
    /// How to redeem Travel Credit Rewards
    #[serde(rename = "travelCreditRewards")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub travel_credit_rewards: Option<String>,
    /// How to redeem Cash Rewards
    #[serde(rename = "cashRewards")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_rewards: Option<String>,
    /// How to redeem Gift Card Rewards
    #[serde(rename = "giftCardRewards")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_card_rewards: Option<String>,
    /// What are the rules for transactions ineligible to earn points
    #[serde(rename = "ineligible")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ineligible: Option<String>,
    /// Array of Financial institution-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
}
impl RewardsTermsAndConditions {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> RewardsTermsAndConditions {
        RewardsTermsAndConditions {
            reward_program_id: None,
            uris: None,
            base_earning: None,
            bonus_earning: None,
            reward_type: None,
            minimum_redemption: None,
            points_expire: None,
            expiration_rules: None,
            forfeiture: None,
            points_calculation: None,
            base_points_calculation: None,
            travel_credit_rewards: None,
            cash_rewards: None,
            gift_card_rewards: None,
            ineligible: None,
            fi_attributes: None,
        }
    }
}
/// Converts the RewardsTermsAndConditions value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for RewardsTermsAndConditions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.reward_program_id.as_ref().map(|reward_program_id| {
                ["rewardProgramId".to_string(), reward_program_id.to_string()].join(",")
            }),
            self.base_earning.as_ref().map(|base_earning| {
                ["baseEarning".to_string(), base_earning.to_string()].join(",")
            }),
            self.bonus_earning.as_ref().map(|bonus_earning| {
                ["bonusEarning".to_string(), bonus_earning.to_string()].join(",")
            }),
            self.minimum_redemption.as_ref().map(|minimum_redemption| {
                [
                    "minimumRedemption".to_string(),
                    minimum_redemption.to_string(),
                ]
                .join(",")
            }),
            self.points_expire.as_ref().map(|points_expire| {
                ["pointsExpire".to_string(), points_expire.to_string()].join(",")
            }),
            self.expiration_rules.as_ref().map(|expiration_rules| {
                ["expirationRules".to_string(), expiration_rules.to_string()].join(",")
            }),
            self.forfeiture
                .as_ref()
                .map(|forfeiture| ["forfeiture".to_string(), forfeiture.to_string()].join(",")),
            self.points_calculation.as_ref().map(|points_calculation| {
                [
                    "pointsCalculation".to_string(),
                    points_calculation.to_string(),
                ]
                .join(",")
            }),
            self.base_points_calculation
                .as_ref()
                .map(|base_points_calculation| {
                    [
                        "basePointsCalculation".to_string(),
                        base_points_calculation.to_string(),
                    ]
                    .join(",")
                }),
            self.travel_credit_rewards
                .as_ref()
                .map(|travel_credit_rewards| {
                    [
                        "travelCreditRewards".to_string(),
                        travel_credit_rewards.to_string(),
                    ]
                    .join(",")
                }),
            self.cash_rewards.as_ref().map(|cash_rewards| {
                ["cashRewards".to_string(), cash_rewards.to_string()].join(",")
            }),
            self.gift_card_rewards.as_ref().map(|gift_card_rewards| {
                ["giftCardRewards".to_string(), gift_card_rewards.to_string()].join(",")
            }),
            self.ineligible
                .as_ref()
                .map(|ineligible| ["ineligible".to_string(), ineligible.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a RewardsTermsAndConditions value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for RewardsTermsAndConditions {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub reward_program_id: Vec<String>,
            pub uris: Vec<Vec<models::TermsAndConditionsUri>>,
            pub base_earning: Vec<String>,
            pub bonus_earning: Vec<String>,
            pub reward_type: Vec<models::RewardType>,
            pub minimum_redemption: Vec<String>,
            pub points_expire: Vec<bool>,
            pub expiration_rules: Vec<String>,
            pub forfeiture: Vec<String>,
            pub points_calculation: Vec<String>,
            pub base_points_calculation: Vec<String>,
            pub travel_credit_rewards: Vec<String>,
            pub cash_rewards: Vec<String>,
            pub gift_card_rewards: Vec<String>,
            pub ineligible: Vec<String>,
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
                        "Missing value while parsing RewardsTermsAndConditions".to_string(),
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
                    "uris" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardsTermsAndConditions"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "baseEarning" => intermediate_rep.base_earning.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "bonusEarning" => intermediate_rep.bonus_earning.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "rewardType" => intermediate_rep.reward_type.push(
                        <models::RewardType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "minimumRedemption" => intermediate_rep.minimum_redemption.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "pointsExpire" => intermediate_rep.points_expire.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "expirationRules" => intermediate_rep.expiration_rules.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "forfeiture" => intermediate_rep.forfeiture.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "pointsCalculation" => intermediate_rep.points_calculation.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "basePointsCalculation" => intermediate_rep.base_points_calculation.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "travelCreditRewards" => intermediate_rep.travel_credit_rewards.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cashRewards" => intermediate_rep.cash_rewards.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "giftCardRewards" => intermediate_rep.gift_card_rewards.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "ineligible" => intermediate_rep.ineligible.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardsTermsAndConditions"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing RewardsTermsAndConditions".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(RewardsTermsAndConditions {
            reward_program_id: intermediate_rep.reward_program_id.into_iter().next(),
            uris: intermediate_rep.uris.into_iter().next(),
            base_earning: intermediate_rep.base_earning.into_iter().next(),
            bonus_earning: intermediate_rep.bonus_earning.into_iter().next(),
            reward_type: intermediate_rep.reward_type.into_iter().next(),
            minimum_redemption: intermediate_rep.minimum_redemption.into_iter().next(),
            points_expire: intermediate_rep.points_expire.into_iter().next(),
            expiration_rules: intermediate_rep.expiration_rules.into_iter().next(),
            forfeiture: intermediate_rep.forfeiture.into_iter().next(),
            points_calculation: intermediate_rep.points_calculation.into_iter().next(),
            base_points_calculation: intermediate_rep.base_points_calculation.into_iter().next(),
            travel_credit_rewards: intermediate_rep.travel_credit_rewards.into_iter().next(),
            cash_rewards: intermediate_rep.cash_rewards.into_iter().next(),
            gift_card_rewards: intermediate_rep.gift_card_rewards.into_iter().next(),
            ineligible: intermediate_rep.ineligible.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<RewardsTermsAndConditions>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<RewardsTermsAndConditions>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for RewardsTermsAndConditions - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<RewardsTermsAndConditions> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <RewardsTermsAndConditions as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into RewardsTermsAndConditions - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The type of a payment scheduled on the account
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum ScheduledPaymentType {
    #[serde(rename = "AUTOPAY")]
    Autopay,
    #[serde(rename = "ONE_TIME")]
    OneTime,
    #[serde(rename = "REPEATING")]
    Repeating,
}
impl validator::Validate for ScheduledPaymentType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for ScheduledPaymentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            ScheduledPaymentType::Autopay => write!(f, "AUTOPAY"),
            ScheduledPaymentType::OneTime => write!(f, "ONE_TIME"),
            ScheduledPaymentType::Repeating => write!(f, "REPEATING"),
        }
    }
}
impl std::str::FromStr for ScheduledPaymentType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AUTOPAY" => std::result::Result::Ok(ScheduledPaymentType::Autopay),
            "ONE_TIME" => std::result::Result::Ok(ScheduledPaymentType::OneTime),
            "REPEATING" => std::result::Result::Ok(ScheduledPaymentType::Repeating),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// The payments scheduled on the account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct ScheduledPayments {
    /// Total payment due or next payment due. Monthly payment due for loans
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "date")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<chrono::naive::NaiveDate>,
    /// Type of payment (`AUTOPAY`, `ONE_TIME`, `REPEATING`)
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::ScheduledPaymentType>,
    /// Whether payment is applied to principal or not
    #[serde(rename = "payToPrincipal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_to_principal: Option<bool>,
}
impl ScheduledPayments {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> ScheduledPayments {
        ScheduledPayments {
            amount: None,
            date: None,
            r_type: None,
            pay_to_principal: None,
        }
    }
}
/// Converts the ScheduledPayments value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for ScheduledPayments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            self.pay_to_principal.as_ref().map(|pay_to_principal| {
                ["payToPrincipal".to_string(), pay_to_principal.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a ScheduledPayments value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for ScheduledPayments {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub amount: Vec<f64>,
            pub date: Vec<chrono::naive::NaiveDate>,
            pub r_type: Vec<models::ScheduledPaymentType>,
            pub pay_to_principal: Vec<bool>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing ScheduledPayments".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "date" => intermediate_rep.date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::ScheduledPaymentType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payToPrincipal" => intermediate_rep.pay_to_principal.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing ScheduledPayments".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(ScheduledPayments {
            amount: intermediate_rep.amount.into_iter().next(),
            date: intermediate_rep.date.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            pay_to_principal: intermediate_rep.pay_to_principal.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<ScheduledPayments>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<ScheduledPayments>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for ScheduledPayments - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<ScheduledPayments> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <ScheduledPayments as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into ScheduledPayments - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// How the option is secured
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum Secured {
    #[serde(rename = "COVERED")]
    Covered,
    #[serde(rename = "NAKED")]
    Naked,
}
impl validator::Validate for Secured {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for Secured {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Secured::Covered => write!(f, "COVERED"),
            Secured::Naked => write!(f, "NAKED"),
        }
    }
}
impl std::str::FromStr for Secured {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "COVERED" => std::result::Result::Ok(Secured::Covered),
            "NAKED" => std::result::Result::Ok(Secured::Naked),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
