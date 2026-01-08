use super::*;
impl std::fmt::Display for PaymentNetworkType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PaymentNetworkType::CaAcss => write!(f, "CA_ACSS"),
            PaymentNetworkType::CaLvts => write!(f, "CA_LVTS"),
            PaymentNetworkType::UsAch => write!(f, "US_ACH"),
            PaymentNetworkType::UsChips => write!(f, "US_CHIPS"),
            PaymentNetworkType::UsFednow => write!(f, "US_FEDNOW"),
            PaymentNetworkType::UsFedwire => write!(f, "US_FEDWIRE"),
            PaymentNetworkType::UsRtp => write!(f, "US_RTP"),
        }
    }
}
impl std::str::FromStr for PaymentNetworkType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CA_ACSS" => std::result::Result::Ok(PaymentNetworkType::CaAcss),
            "CA_LVTS" => std::result::Result::Ok(PaymentNetworkType::CaLvts),
            "US_ACH" => std::result::Result::Ok(PaymentNetworkType::UsAch),
            "US_CHIPS" => std::result::Result::Ok(PaymentNetworkType::UsChips),
            "US_FEDNOW" => std::result::Result::Ok(PaymentNetworkType::UsFednow),
            "US_FEDWIRE" => std::result::Result::Ok(PaymentNetworkType::UsFedwire),
            "US_RTP" => std::result::Result::Ok(PaymentNetworkType::UsRtp),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Frequency of annuity payments.    | Value | Description |   |-----|-----|   | ANNUALLY | Paid Annually |   | BIWEEKLY | Paid Bi-weekly |   | DAILY | Paid Daily |   | MONTHLY | Paid Monthly |   | SEMIANNUALLY | Paid Semi-annually |   | SEMIMONTHLY | Paid Semi-monthly |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PayoutMode {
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
impl validator::Validate for PayoutMode {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for PayoutMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PayoutMode::Annually => write!(f, "ANNUALLY"),
            PayoutMode::Biweekly => write!(f, "BIWEEKLY"),
            PayoutMode::Daily => write!(f, "DAILY"),
            PayoutMode::Monthly => write!(f, "MONTHLY"),
            PayoutMode::Semiannually => write!(f, "SEMIANNUALLY"),
            PayoutMode::Semimonthly => write!(f, "SEMIMONTHLY"),
            PayoutMode::Weekly => write!(f, "WEEKLY"),
        }
    }
}
impl std::str::FromStr for PayoutMode {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUALLY" => std::result::Result::Ok(PayoutMode::Annually),
            "BIWEEKLY" => std::result::Result::Ok(PayoutMode::Biweekly),
            "DAILY" => std::result::Result::Ok(PayoutMode::Daily),
            "MONTHLY" => std::result::Result::Ok(PayoutMode::Monthly),
            "SEMIANNUALLY" => std::result::Result::Ok(PayoutMode::Semiannually),
            "SEMIMONTHLY" => std::result::Result::Ok(PayoutMode::Semimonthly),
            "WEEKLY" => std::result::Result::Ok(PayoutMode::Weekly),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Indicates a type of payout such as immediate or deferred.    | Value | Description |   |-----|-----|   | DEFERRED | Deferred payout starts at a predetermined date in the future |   | IMMEDIATE | Immediate payout begins paying out shortly after the annuity is purchased |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PayoutType {
    #[serde(rename = "DEFERRED")]
    Deferred,
    #[serde(rename = "IMMEDIATE")]
    Immediate,
}
impl validator::Validate for PayoutType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for PayoutType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PayoutType::Deferred => write!(f, "DEFERRED"),
            PayoutType::Immediate => write!(f, "IMMEDIATE"),
        }
    }
}
impl std::str::FromStr for PayoutType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "DEFERRED" => std::result::Result::Ok(PayoutType::Deferred),
            "IMMEDIATE" => std::result::Result::Ok(PayoutType::Immediate),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// The source of pension funds
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct PensionSource {
    /// Name of the source
    #[serde(rename = "displayName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Benefit Amount
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Form of payment
    #[serde(rename = "paymentOption")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_option: Option<String>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "asOfDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of_date: Option<chrono::naive::NaiveDate>,
    /// ANNUALLY, BIWEEKLY, DAILY, MONTHLY, SEMIANNUALLY, SEMIMONTHLY, WEEKLY
    #[serde(rename = "frequency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<models::PaymentFrequency>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "startDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::naive::NaiveDate>,
}
impl PensionSource {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> PensionSource {
        PensionSource {
            display_name: None,
            amount: None,
            payment_option: None,
            as_of_date: None,
            frequency: None,
            start_date: None,
        }
    }
}
/// Converts the PensionSource value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for PensionSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.display_name.as_ref().map(|display_name| {
                ["displayName".to_string(), display_name.to_string()].join(",")
            }),
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            self.payment_option.as_ref().map(|payment_option| {
                ["paymentOption".to_string(), payment_option.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a PensionSource value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for PensionSource {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub display_name: Vec<String>,
            pub amount: Vec<f64>,
            pub payment_option: Vec<String>,
            pub as_of_date: Vec<chrono::naive::NaiveDate>,
            pub frequency: Vec<models::PaymentFrequency>,
            pub start_date: Vec<chrono::naive::NaiveDate>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing PensionSource".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "displayName" => intermediate_rep.display_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "paymentOption" => intermediate_rep.payment_option.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "asOfDate" => intermediate_rep.as_of_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "frequency" => intermediate_rep.frequency.push(
                        <models::PaymentFrequency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "startDate" => intermediate_rep.start_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing PensionSource".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(PensionSource {
            display_name: intermediate_rep.display_name.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            payment_option: intermediate_rep.payment_option.into_iter().next(),
            as_of_date: intermediate_rep.as_of_date.into_iter().next(),
            frequency: intermediate_rep.frequency.into_iter().next(),
            start_date: intermediate_rep.start_date.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<PensionSource>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<PensionSource>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for PensionSource - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<PensionSource> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <PensionSource as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into PensionSource - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The number of modal periods comprising the duration of the certain period of an annuity payout.    | Value | Description |   |-----|-----|   | 5_YEAR | Five year duration |   | 10_YEAR | Ten year duration |   | 20_YEAR | Twenty year duration |   | 30_YEAR | Thirty year duration |   | NONE | Not a Period Certain |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PeriodCertainType {
    #[serde(rename = "5_YEAR")]
    Variant5Year,
    #[serde(rename = "10_YEAR")]
    Variant10Year,
    #[serde(rename = "20_YEAR")]
    Variant20Year,
    #[serde(rename = "30_YEAR")]
    Variant30Year,
    #[serde(rename = "NONE")]
    None,
}
impl validator::Validate for PeriodCertainType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for PeriodCertainType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PeriodCertainType::Variant5Year => write!(f, "5_YEAR"),
            PeriodCertainType::Variant10Year => write!(f, "10_YEAR"),
            PeriodCertainType::Variant20Year => write!(f, "20_YEAR"),
            PeriodCertainType::Variant30Year => write!(f, "30_YEAR"),
            PeriodCertainType::None => write!(f, "NONE"),
        }
    }
}
impl std::str::FromStr for PeriodCertainType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "5_YEAR" => std::result::Result::Ok(PeriodCertainType::Variant5Year),
            "10_YEAR" => std::result::Result::Ok(PeriodCertainType::Variant10Year),
            "20_YEAR" => std::result::Result::Ok(PeriodCertainType::Variant20Year),
            "30_YEAR" => std::result::Result::Ok(PeriodCertainType::Variant30Year),
            "NONE" => std::result::Result::Ok(PeriodCertainType::None),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Represents a person
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Person {
    /// Array of the contact email addresses
    #[serde(rename = "emails")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<String>>,
    /// Array of the contact physical addresses
    #[serde(rename = "addresses")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<models::DeliveryAddress>>,
    /// Array of the contact telephone numbers
    #[serde(rename = "telephones")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telephones: Option<Vec<models::TelephoneNumber>>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "dateOfBirth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<chrono::naive::NaiveDate>,
    /// Country specific Tax Id associated with this customer. Masked as last four, e.g. xxx-xx-0123, or passed in encrypted payload. (SIN or NAS in Canada, SSN or TIN in US, etc.)
    #[serde(rename = "taxId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// Country originating the Customer's taxId element
    #[serde(rename = "taxIdCountry")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id_country: Option<models::Iso3166CountryCode>,
    /// A federal (such as passport) or state (such as driver's license) issued identifier
    #[serde(rename = "governmentId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub government_id: Option<String>,
}
impl Person {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Person {
        Person {
            emails: None,
            addresses: None,
            telephones: None,
            date_of_birth: None,
            tax_id: None,
            tax_id_country: None,
            government_id: None,
        }
    }
}
/// Converts the Person value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.emails.as_ref().map(|emails| {
                [
                    "emails".to_string(),
                    emails
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                ]
                .join(",")
            }),
            self.tax_id
                .as_ref()
                .map(|tax_id| ["taxId".to_string(), tax_id.to_string()].join(",")),
            self.government_id.as_ref().map(|government_id| {
                ["governmentId".to_string(), government_id.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Person value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Person {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub emails: Vec<Vec<String>>,
            pub addresses: Vec<Vec<models::DeliveryAddress>>,
            pub telephones: Vec<Vec<models::TelephoneNumber>>,
            pub date_of_birth: Vec<chrono::naive::NaiveDate>,
            pub tax_id: Vec<String>,
            pub tax_id_country: Vec<models::Iso3166CountryCode>,
            pub government_id: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Person".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    "emails" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Person"
                                .to_string(),
                        );
                    }
                    "addresses" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Person"
                                .to_string(),
                        );
                    }
                    "telephones" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Person"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "dateOfBirth" => intermediate_rep.date_of_birth.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "taxId" => intermediate_rep.tax_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "taxIdCountry" => intermediate_rep.tax_id_country.push(
                        <models::Iso3166CountryCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "governmentId" => intermediate_rep.government_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Person".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Person {
            emails: intermediate_rep.emails.into_iter().next(),
            addresses: intermediate_rep.addresses.into_iter().next(),
            telephones: intermediate_rep.telephones.into_iter().next(),
            date_of_birth: intermediate_rep.date_of_birth.into_iter().next(),
            tax_id: intermediate_rep.tax_id.into_iter().next(),
            tax_id_country: intermediate_rep.tax_id_country.into_iter().next(),
            government_id: intermediate_rep.government_id.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Person>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Person>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Person - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Person> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Person as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Person - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Distinguishes options in annuity payouts; values are defined by the carrier.    | Value | Description |   |-----|-----|   | FIXED | Payout is based on a guaranteed rate of return by the carrier |   | VARIABLE | Payout is based on the variable performance of the investments the buyer chooses |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum PolicyProductType {
    #[serde(rename = "FIXED")]
    Fixed,
    #[serde(rename = "VARIABLE")]
    Variable,
}
impl validator::Validate for PolicyProductType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for PolicyProductType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            PolicyProductType::Fixed => write!(f, "FIXED"),
            PolicyProductType::Variable => write!(f, "VARIABLE"),
        }
    }
}
impl std::str::FromStr for PolicyProductType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "FIXED" => std::result::Result::Ok(PolicyProductType::Fixed),
            "VARIABLE" => std::result::Result::Ok(PolicyProductType::Variable),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
