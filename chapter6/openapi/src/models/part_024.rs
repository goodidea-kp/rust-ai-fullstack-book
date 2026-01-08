use super::*;
/// The status of an insurance policy account.    | Value | Description |   |-----|-----|   | ACTIVE | At least one component of the insurance policy is in force |   | DEATH_CLAIM_PAID | Benefits for a death claim have been settled with the insured |   | DEATH_CLAIM_PENDING | A death claim has been submitted but not yet settled |   | EXPIRED | Nonpayment of premium has exhausted the policy's Grace Period |   | GRACE_PERIOD | A premium is due but before lapse in coverage begins |   | LAPSE_PENDING | After the Grace Period has been exhausted but before final expiration; during Lapse Pending, policy reinstatement may still be possible |   | TERMINATED | Either the insurance company or the insured cancel the coverage of a cancellable insurance policy |   | WAIVER | A premium payment is waived under certain conditions due to a payer benefit clause |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PolicyStatus {
    #[serde(rename = "ACTIVE")]
    Active,
    #[serde(rename = "DEATH_CLAIM_PAID")]
    DeathClaimPaid,
    #[serde(rename = "DEATH_CLAIM_PENDING")]
    DeathClaimPending,
    #[serde(rename = "EXPIRED")]
    Expired,
    #[serde(rename = "GRACE_PERIOD")]
    GracePeriod,
    #[serde(rename = "LAPSE_PENDING")]
    LapsePending,
    #[serde(rename = "TERMINATED")]
    Terminated,
    #[serde(rename = "WAIVER")]
    Waiver,
}
impl validator::Validate for PolicyStatus {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for PolicyStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PolicyStatus::Active => write!(f, "ACTIVE"),
            PolicyStatus::DeathClaimPaid => write!(f, "DEATH_CLAIM_PAID"),
            PolicyStatus::DeathClaimPending => write!(f, "DEATH_CLAIM_PENDING"),
            PolicyStatus::Expired => write!(f, "EXPIRED"),
            PolicyStatus::GracePeriod => write!(f, "GRACE_PERIOD"),
            PolicyStatus::LapsePending => write!(f, "LAPSE_PENDING"),
            PolicyStatus::Terminated => write!(f, "TERMINATED"),
            PolicyStatus::Waiver => write!(f, "WAIVER"),
        }
    }
}
impl std::str::FromStr for PolicyStatus {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ACTIVE" => std::result::Result::Ok(PolicyStatus::Active),
            "DEATH_CLAIM_PAID" => std::result::Result::Ok(PolicyStatus::DeathClaimPaid),
            "DEATH_CLAIM_PENDING" => std::result::Result::Ok(PolicyStatus::DeathClaimPending),
            "EXPIRED" => std::result::Result::Ok(PolicyStatus::Expired),
            "GRACE_PERIOD" => std::result::Result::Ok(PolicyStatus::GracePeriod),
            "LAPSE_PENDING" => std::result::Result::Ok(PolicyStatus::LapsePending),
            "TERMINATED" => std::result::Result::Ok(PolicyStatus::Terminated),
            "WAIVER" => std::result::Result::Ok(PolicyStatus::Waiver),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// An asset allocation with class and percentage
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Portion {
    /// The asset class for this allocation
    #[serde(rename = "assetClass")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_class: Option<models::AssetClass>,
    /// The percentage of this allocation
    #[serde(rename = "percent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<f64>,
}
impl Portion {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Portion {
        Portion {
            asset_class: None,
            percent: None,
        }
    }
}
/// Converts the Portion value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Portion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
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
/// Converts Query Parameters representation (style=form, explode=false) to a Portion value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Portion {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub asset_class: Vec<models::AssetClass>,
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
                        "Missing value while parsing Portion".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "assetClass" => intermediate_rep.asset_class.push(
                        <models::AssetClass as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "percent" => intermediate_rep.percent.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Portion".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Portion {
            asset_class: intermediate_rep.asset_class.into_iter().next(),
            percent: intermediate_rep.percent.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Portion>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Portion>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Portion - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Portion> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Portion as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Portion - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The type of an investment position
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PositionType {
    #[serde(rename = "LONG")]
    Long,
    #[serde(rename = "SHORT")]
    Short,
}
impl validator::Validate for PositionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for PositionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PositionType::Long => write!(f, "LONG"),
            PositionType::Short => write!(f, "SHORT"),
        }
    }
}
impl std::str::FromStr for PositionType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "LONG" => std::result::Result::Ok(PositionType::Long),
            "SHORT" => std::result::Result::Ok(PositionType::Short),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// The promotions originally defined in Ts & Cs or currently active for a promotion on a loan or line of credit account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Promotion {
    /// Defined or active Promotion Type
    #[serde(rename = "type")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<String>,
    /// Defined or active Promotion balance
    #[serde(rename = "balance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<f64>,
    /// Current annual percentage rate (APR) for defined or active Promotion
    #[serde(rename = "promotionApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promotion_apr: Option<f64>,
    /// Defined or active Promotion balance subject to Interest Rate
    #[serde(rename = "balanceSubjectToInterestRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_subject_to_interest_rate: Option<f64>,
    /// Defined or active Promotion - Days in Billing Cycle
    #[serde(rename = "daysInBillingCycle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days_in_billing_cycle: Option<i32>,
    /// Defined or active Promotion - Interest Charge
    #[serde(rename = "interestCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_charge: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "startDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "endDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "transactionDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "specialTermsEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_terms_end_date: Option<chrono::naive::NaiveDate>,
    /// Defined or active Promotion - Balance Subject to Deferred Interest
    #[serde(rename = "balanceSubjectToDeferredInterest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_subject_to_deferred_interest: Option<f64>,
    /// Defined or active Promotion - Deferred Interest Charge
    #[serde(rename = "deferredInterestCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred_interest_charge: Option<f64>,
    /// Defined or active Promotion - Special Terms Balance
    #[serde(rename = "specialTermsBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_terms_balance: Option<f64>,
}
impl Promotion {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Promotion {
        Promotion {
            r_type: None,
            balance: None,
            promotion_apr: None,
            balance_subject_to_interest_rate: None,
            days_in_billing_cycle: None,
            interest_charge: None,
            start_date: None,
            end_date: None,
            transaction_date: None,
            special_terms_end_date: None,
            balance_subject_to_deferred_interest: None,
            deferred_interest_charge: None,
            special_terms_balance: None,
        }
    }
}
/// Converts the Promotion value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Promotion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.r_type
                .as_ref()
                .map(|r_type| ["type".to_string(), r_type.to_string()].join(",")),
            self.balance
                .as_ref()
                .map(|balance| ["balance".to_string(), balance.to_string()].join(",")),
            self.promotion_apr.as_ref().map(|promotion_apr| {
                ["promotionApr".to_string(), promotion_apr.to_string()].join(",")
            }),
            self.balance_subject_to_interest_rate.as_ref().map(
                |balance_subject_to_interest_rate| {
                    [
                        "balanceSubjectToInterestRate".to_string(),
                        balance_subject_to_interest_rate.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.days_in_billing_cycle
                .as_ref()
                .map(|days_in_billing_cycle| {
                    [
                        "daysInBillingCycle".to_string(),
                        days_in_billing_cycle.to_string(),
                    ]
                    .join(",")
                }),
            self.interest_charge.as_ref().map(|interest_charge| {
                ["interestCharge".to_string(), interest_charge.to_string()].join(",")
            }),
            self.balance_subject_to_deferred_interest.as_ref().map(
                |balance_subject_to_deferred_interest| {
                    [
                        "balanceSubjectToDeferredInterest".to_string(),
                        balance_subject_to_deferred_interest.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.deferred_interest_charge
                .as_ref()
                .map(|deferred_interest_charge| {
                    [
                        "deferredInterestCharge".to_string(),
                        deferred_interest_charge.to_string(),
                    ]
                    .join(",")
                }),
            self.special_terms_balance
                .as_ref()
                .map(|special_terms_balance| {
                    [
                        "specialTermsBalance".to_string(),
                        special_terms_balance.to_string(),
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
/// Converts Query Parameters representation (style=form, explode=false) to a Promotion value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Promotion {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub r_type: Vec<String>,
            pub balance: Vec<f64>,
            pub promotion_apr: Vec<f64>,
            pub balance_subject_to_interest_rate: Vec<f64>,
            pub days_in_billing_cycle: Vec<i32>,
            pub interest_charge: Vec<f64>,
            pub start_date: Vec<chrono::naive::NaiveDate>,
            pub end_date: Vec<chrono::naive::NaiveDate>,
            pub transaction_date: Vec<chrono::naive::NaiveDate>,
            pub special_terms_end_date: Vec<chrono::naive::NaiveDate>,
            pub balance_subject_to_deferred_interest: Vec<f64>,
            pub deferred_interest_charge: Vec<f64>,
            pub special_terms_balance: Vec<f64>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Promotion".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balance" => intermediate_rep.balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "promotionApr" => intermediate_rep.promotion_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceSubjectToInterestRate" => {
                        intermediate_rep.balance_subject_to_interest_rate.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "daysInBillingCycle" => intermediate_rep.days_in_billing_cycle.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestCharge" => intermediate_rep.interest_charge.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "startDate" => intermediate_rep.start_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "endDate" => intermediate_rep.end_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionDate" => intermediate_rep.transaction_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "specialTermsEndDate" => intermediate_rep.special_terms_end_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceSubjectToDeferredInterest" => {
                        intermediate_rep.balance_subject_to_deferred_interest.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "deferredInterestCharge" => intermediate_rep.deferred_interest_charge.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "specialTermsBalance" => intermediate_rep.special_terms_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Promotion".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Promotion {
            r_type: intermediate_rep.r_type.into_iter().next(),
            balance: intermediate_rep.balance.into_iter().next(),
            promotion_apr: intermediate_rep.promotion_apr.into_iter().next(),
            balance_subject_to_interest_rate: intermediate_rep
                .balance_subject_to_interest_rate
                .into_iter()
                .next(),
            days_in_billing_cycle: intermediate_rep.days_in_billing_cycle.into_iter().next(),
            interest_charge: intermediate_rep.interest_charge.into_iter().next(),
            start_date: intermediate_rep.start_date.into_iter().next(),
            end_date: intermediate_rep.end_date.into_iter().next(),
            transaction_date: intermediate_rep.transaction_date.into_iter().next(),
            special_terms_end_date: intermediate_rep.special_terms_end_date.into_iter().next(),
            balance_subject_to_deferred_interest: intermediate_rep
                .balance_subject_to_deferred_interest
                .into_iter()
                .next(),
            deferred_interest_charge: intermediate_rep.deferred_interest_charge.into_iter().next(),
            special_terms_balance: intermediate_rep.special_terms_balance.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Promotion>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Promotion>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Promotion - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Promotion> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Promotion as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Promotion - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Flag to indicate if you want a lightweight array of metadata (AccountDescriptor or Tax or Operations) or full item details (Account or a Tax subclass or Availability details). If set to 'lightweight', should only return the fields associated with the metadata entity.
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum ResultType {
    #[serde(rename = "details")]
    Details,
    #[serde(rename = "lightweight")]
    Lightweight,
}
impl validator::Validate for ResultType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for ResultType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            ResultType::Details => write!(f, "details"),
            ResultType::Lightweight => write!(f, "lightweight"),
        }
    }
}
impl std::str::FromStr for ResultType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "details" => std::result::Result::Ok(ResultType::Details),
            "lightweight" => std::result::Result::Ok(ResultType::Lightweight),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Reward program balance
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct RewardBalance {
    /// Name used to denominate the balance
    #[serde(rename = "name")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The type of the reward balance - CASHBACK, MILES, POINTS
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::RewardType>,
    /// Total units available for redemption at time of download
    #[serde(rename = "balance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<f64>,
    /// Total units accrued in the current program year at time of download
    #[serde(rename = "accruedYtd")]
    #[validate(range(min = 0f64))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accrued_ytd: Option<f64>,
    /// Total units redeemed in the current program year at time of download
    #[serde(rename = "redeemedYtd")]
    #[validate(range(min = 0f64))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redeemed_ytd: Option<f64>,
    /// Balance used for qualifying purposes
    #[serde(rename = "qualifying")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualifying: Option<bool>,
    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
}
impl RewardBalance {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> RewardBalance {
        RewardBalance {
            name: None,
            r_type: None,
            balance: None,
            accrued_ytd: None,
            redeemed_ytd: None,
            qualifying: Some(false),
            fi_attributes: None,
        }
    }
}
/// Converts the RewardBalance value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for RewardBalance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.name
                .as_ref()
                .map(|name| ["name".to_string(), name.to_string()].join(",")),
            self.balance
                .as_ref()
                .map(|balance| ["balance".to_string(), balance.to_string()].join(",")),
            self.accrued_ytd
                .as_ref()
                .map(|accrued_ytd| ["accruedYtd".to_string(), accrued_ytd.to_string()].join(",")),
            self.redeemed_ytd.as_ref().map(|redeemed_ytd| {
                ["redeemedYtd".to_string(), redeemed_ytd.to_string()].join(",")
            }),
            self.qualifying
                .as_ref()
                .map(|qualifying| ["qualifying".to_string(), qualifying.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a RewardBalance value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for RewardBalance {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub name: Vec<String>,
            pub r_type: Vec<models::RewardType>,
            pub balance: Vec<f64>,
            pub accrued_ytd: Vec<f64>,
            pub redeemed_ytd: Vec<f64>,
            pub qualifying: Vec<bool>,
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
                        "Missing value while parsing RewardBalance".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "name" => intermediate_rep.name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::RewardType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balance" => intermediate_rep.balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accruedYtd" => intermediate_rep.accrued_ytd.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "redeemedYtd" => intermediate_rep.redeemed_ytd.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "qualifying" => intermediate_rep.qualifying.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in RewardBalance"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing RewardBalance".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(RewardBalance {
            name: intermediate_rep.name.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            balance: intermediate_rep.balance.into_iter().next(),
            accrued_ytd: intermediate_rep.accrued_ytd.into_iter().next(),
            redeemed_ytd: intermediate_rep.redeemed_ytd.into_iter().next(),
            qualifying: intermediate_rep.qualifying.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<RewardBalance>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<RewardBalance>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for RewardBalance - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<RewardBalance> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <RewardBalance as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into RewardBalance - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
