use super::*;
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaymentDetails>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<PaymentDetails>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaymentDetails - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PaymentDetails> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaymentDetails as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaymentDetails - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The frequency of payments
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PaymentFrequency {
    #[serde(rename = "ANNUALLY")]
    Annually,
    #[serde(rename = "BIWEEKLY")]
    Biweekly,
    #[serde(rename = "DAILY")]
    Daily,
    #[serde(rename = "MONTHLY")]
    Monthly,
    #[serde(rename = "SEMIANNUALLY")]
    Semiannually,
    #[serde(rename = "SEMIMONTHLY")]
    Semimonthly,
    #[serde(rename = "WEEKLY")]
    Weekly,
}
impl validator::Validate for PaymentFrequency {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for PaymentFrequency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PaymentFrequency::Annually => write!(f, "ANNUALLY"),
            PaymentFrequency::Biweekly => write!(f, "BIWEEKLY"),
            PaymentFrequency::Daily => write!(f, "DAILY"),
            PaymentFrequency::Monthly => write!(f, "MONTHLY"),
            PaymentFrequency::Semiannually => write!(f, "SEMIANNUALLY"),
            PaymentFrequency::Semimonthly => write!(f, "SEMIMONTHLY"),
            PaymentFrequency::Weekly => write!(f, "WEEKLY"),
        }
    }
}
impl std::str::FromStr for PaymentFrequency {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUALLY" => std::result::Result::Ok(PaymentFrequency::Annually),
            "BIWEEKLY" => std::result::Result::Ok(PaymentFrequency::Biweekly),
            "DAILY" => std::result::Result::Ok(PaymentFrequency::Daily),
            "MONTHLY" => std::result::Result::Ok(PaymentFrequency::Monthly),
            "SEMIANNUALLY" => std::result::Result::Ok(PaymentFrequency::Semiannually),
            "SEMIMONTHLY" => std::result::Result::Ok(PaymentFrequency::Semimonthly),
            "WEEKLY" => std::result::Result::Ok(PaymentFrequency::Weekly),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Suggested values for Payment Initiation Identifier Type
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PaymentNetworkIdentifierType {
    #[serde(rename = "ACCOUNT_NUMBER")]
    AccountNumber,
    #[serde(rename = "TOKENIZED_ACCOUNT_NUMBER")]
    TokenizedAccountNumber,
}
impl validator::Validate for PaymentNetworkIdentifierType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for PaymentNetworkIdentifierType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PaymentNetworkIdentifierType::AccountNumber => write!(f, "ACCOUNT_NUMBER"),
            PaymentNetworkIdentifierType::TokenizedAccountNumber => {
                write!(f, "TOKENIZED_ACCOUNT_NUMBER")
            }
        }
    }
}
impl std::str::FromStr for PaymentNetworkIdentifierType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ACCOUNT_NUMBER" => {
                std::result::Result::Ok(PaymentNetworkIdentifierType::AccountNumber)
            }
            "TOKENIZED_ACCOUNT_NUMBER" => {
                std::result::Result::Ok(PaymentNetworkIdentifierType::TokenizedAccountNumber)
            }
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// This provides the occurrence-based limits applied to the account within the payment network
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaymentNetworkOccurrenceTransferLimits {
    /// Maximum limit of funds that can be transferred to/from the account using the timeframe limits
    #[serde(rename = "transferMaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_max_amount: Option<f64>,
    /// Remaining value of the maximum limit of funds that can be transferred to/from the account using the timeframe limits
    #[serde(rename = "transferRemainingAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_remaining_amount: Option<f64>,
}
impl PaymentNetworkOccurrenceTransferLimits {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaymentNetworkOccurrenceTransferLimits {
        PaymentNetworkOccurrenceTransferLimits {
            transfer_max_amount: None,
            transfer_remaining_amount: None,
        }
    }
}
/// Converts the PaymentNetworkOccurrenceTransferLimits value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaymentNetworkOccurrenceTransferLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.transfer_max_amount
                .as_ref()
                .map(|transfer_max_amount| {
                    [
                        "transferMaxAmount".to_string(),
                        transfer_max_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.transfer_remaining_amount
                .as_ref()
                .map(|transfer_remaining_amount| {
                    [
                        "transferRemainingAmount".to_string(),
                        transfer_remaining_amount.to_string(),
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
/// Converts Query Parameters representation (style=form, explode=false) to a PaymentNetworkOccurrenceTransferLimits value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaymentNetworkOccurrenceTransferLimits {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub transfer_max_amount: Vec<f64>,
            pub transfer_remaining_amount: Vec<f64>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaymentNetworkOccurrenceTransferLimits"
                            .to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "transferMaxAmount" => intermediate_rep.transfer_max_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferRemainingAmount" => intermediate_rep.transfer_remaining_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PaymentNetworkOccurrenceTransferLimits"
                                .to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(PaymentNetworkOccurrenceTransferLimits {
            transfer_max_amount: intermediate_rep.transfer_max_amount.into_iter().next(),
            transfer_remaining_amount: intermediate_rep
                .transfer_remaining_amount
                .into_iter()
                .next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaymentNetworkOccurrenceTransferLimits>>
    for HeaderValue
{
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<PaymentNetworkOccurrenceTransferLimits>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaymentNetworkOccurrenceTransferLimits - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue>
    for header::IntoHeaderValue<PaymentNetworkOccurrenceTransferLimits>
{
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaymentNetworkOccurrenceTransferLimits as std::str::FromStr>::from_str(value)
                {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaymentNetworkOccurrenceTransferLimits - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// This provides the time-based limits applied to the account within the payment network
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaymentNetworkTimeframeTransferLimits {
    /// Date/time at which this timeframe will reset next
    #[serde(rename = "resetsOn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resets_on: Option<chrono::DateTime<chrono::Utc>>,
    /// Maximum limit of funds that can be transferred to/from the account in this timeframe
    #[serde(rename = "transferMaxAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_max_amount: Option<f64>,
    /// Remaining value of the maximum limit of funds that can be transferred to/from the account in this timeframe
    #[serde(rename = "transferRemainingAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_remaining_amount: Option<f64>,
    /// Maximum number of transfers that can be made in this direction for this timeframe
    #[serde(rename = "maxOccurrence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_occurrence: Option<i32>,
    /// Remaining number of transfers that can be made in this direction for this timeframe
    #[serde(rename = "remainingOccurrence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_occurrence: Option<i32>,
}
impl PaymentNetworkTimeframeTransferLimits {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaymentNetworkTimeframeTransferLimits {
        PaymentNetworkTimeframeTransferLimits {
            resets_on: None,
            transfer_max_amount: None,
            transfer_remaining_amount: None,
            max_occurrence: None,
            remaining_occurrence: None,
        }
    }
}
/// Converts the PaymentNetworkTimeframeTransferLimits value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaymentNetworkTimeframeTransferLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.transfer_max_amount
                .as_ref()
                .map(|transfer_max_amount| {
                    [
                        "transferMaxAmount".to_string(),
                        transfer_max_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.transfer_remaining_amount
                .as_ref()
                .map(|transfer_remaining_amount| {
                    [
                        "transferRemainingAmount".to_string(),
                        transfer_remaining_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.max_occurrence.as_ref().map(|max_occurrence| {
                ["maxOccurrence".to_string(), max_occurrence.to_string()].join(",")
            }),
            self.remaining_occurrence
                .as_ref()
                .map(|remaining_occurrence| {
                    [
                        "remainingOccurrence".to_string(),
                        remaining_occurrence.to_string(),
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
/// Converts Query Parameters representation (style=form, explode=false) to a PaymentNetworkTimeframeTransferLimits value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaymentNetworkTimeframeTransferLimits {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub resets_on: Vec<chrono::DateTime<chrono::Utc>>,
            pub transfer_max_amount: Vec<f64>,
            pub transfer_remaining_amount: Vec<f64>,
            pub max_occurrence: Vec<i32>,
            pub remaining_occurrence: Vec<i32>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaymentNetworkTimeframeTransferLimits"
                            .to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "resetsOn" => intermediate_rep.resets_on.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferMaxAmount" => intermediate_rep.transfer_max_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferRemainingAmount" => intermediate_rep.transfer_remaining_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "maxOccurrence" => intermediate_rep.max_occurrence.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "remainingOccurrence" => intermediate_rep.remaining_occurrence.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PaymentNetworkTimeframeTransferLimits"
                                .to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(PaymentNetworkTimeframeTransferLimits {
            resets_on: intermediate_rep.resets_on.into_iter().next(),
            transfer_max_amount: intermediate_rep.transfer_max_amount.into_iter().next(),
            transfer_remaining_amount: intermediate_rep
                .transfer_remaining_amount
                .into_iter()
                .next(),
            max_occurrence: intermediate_rep.max_occurrence.into_iter().next(),
            remaining_occurrence: intermediate_rep.remaining_occurrence.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaymentNetworkTimeframeTransferLimits>>
    for HeaderValue
{
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<PaymentNetworkTimeframeTransferLimits>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaymentNetworkTimeframeTransferLimits - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue>
    for header::IntoHeaderValue<PaymentNetworkTimeframeTransferLimits>
{
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(value)
                {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaymentNetworkTimeframeTransferLimits - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The transfer amount limits for each timeframe or occurrence
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PaymentNetworkTransferLimits {
    /// The transfer limits for the current day
    #[serde(rename = "day")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day: Option<models::PaymentNetworkTimeframeTransferLimits>,
    /// The transfer limits for the current week
    #[serde(rename = "week")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week: Option<models::PaymentNetworkTimeframeTransferLimits>,
    /// The transfer limits for the current month
    #[serde(rename = "month")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub month: Option<models::PaymentNetworkTimeframeTransferLimits>,
    /// The transfer limits for the current year
    #[serde(rename = "year")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<models::PaymentNetworkTimeframeTransferLimits>,
    /// The transfer limits taking effect from all the timeframe limits
    #[serde(rename = "transaction")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction: Option<models::PaymentNetworkOccurrenceTransferLimits>,
}
impl PaymentNetworkTransferLimits {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PaymentNetworkTransferLimits {
        PaymentNetworkTransferLimits {
            day: None,
            week: None,
            month: None,
            year: None,
            transaction: None,
        }
    }
}
/// Converts the PaymentNetworkTransferLimits value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PaymentNetworkTransferLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a PaymentNetworkTransferLimits value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PaymentNetworkTransferLimits {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub day: Vec<models::PaymentNetworkTimeframeTransferLimits>,
            pub week: Vec<models::PaymentNetworkTimeframeTransferLimits>,
            pub month: Vec<models::PaymentNetworkTimeframeTransferLimits>,
            pub year: Vec<models::PaymentNetworkTimeframeTransferLimits>,
            pub transaction: Vec<models::PaymentNetworkOccurrenceTransferLimits>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PaymentNetworkTransferLimits".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "day" => {
                        intermediate_rep
                            .day
                            .push(
                                <models::PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(
                                        val,
                                    )
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    #[allow(clippy::redundant_clone)]
                    "week" => {
                        intermediate_rep
                            .week
                            .push(
                                <models::PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(
                                        val,
                                    )
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    #[allow(clippy::redundant_clone)]
                    "month" => {
                        intermediate_rep
                            .month
                            .push(
                                <models::PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(
                                        val,
                                    )
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    #[allow(clippy::redundant_clone)]
                    "year" => {
                        intermediate_rep
                            .year
                            .push(
                                <models::PaymentNetworkTimeframeTransferLimits as std::str::FromStr>::from_str(
                                        val,
                                    )
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    #[allow(clippy::redundant_clone)]
                    "transaction" => {
                        intermediate_rep
                            .transaction
                            .push(
                                <models::PaymentNetworkOccurrenceTransferLimits as std::str::FromStr>::from_str(
                                        val,
                                    )
                                    .map_err(|x| x.to_string())?,
                            )
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PaymentNetworkTransferLimits"
                                .to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(PaymentNetworkTransferLimits {
            day: intermediate_rep.day.into_iter().next(),
            week: intermediate_rep.week.into_iter().next(),
            month: intermediate_rep.month.into_iter().next(),
            year: intermediate_rep.year.into_iter().next(),
            transaction: intermediate_rep.transaction.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PaymentNetworkTransferLimits>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<PaymentNetworkTransferLimits>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PaymentNetworkTransferLimits - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PaymentNetworkTransferLimits> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PaymentNetworkTransferLimits as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PaymentNetworkTransferLimits - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Suggested values for Payment Network Type.    | Value | Description |   |-----|-----|   | CA_ACSS | Automated Clearing House Settlement System |   | CA_LVTS | Large-Value Transfer System |   | US_ACH | Automated Clearing House |   | US_CHIPS | Clearinghouse Interbank Payments System |   | US_FEDNOW | Federal Reserve Instant Payment System |   | US_FEDWIRE | Fedwire Funds Service |   | US_RTP | US Real Time Payments System |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PaymentNetworkType {
    #[serde(rename = "CA_ACSS")]
    CaAcss,
    #[serde(rename = "CA_LVTS")]
    CaLvts,
    #[serde(rename = "US_ACH")]
    UsAch,
    #[serde(rename = "US_CHIPS")]
    UsChips,
    #[serde(rename = "US_FEDNOW")]
    UsFednow,
    #[serde(rename = "US_FEDWIRE")]
    UsFedwire,
    #[serde(rename = "US_RTP")]
    UsRtp,
}
impl validator::Validate for PaymentNetworkType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
