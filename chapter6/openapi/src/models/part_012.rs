use super::*;
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<DigitalWalletTransaction> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <DigitalWalletTransaction as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into DigitalWalletTransaction - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The type of a digital wallet transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DigitalWalletTransactionType {
    #[serde(rename = "ADJUSTMENT")]
    Adjustment,
    #[serde(rename = "BILL_PAYMENT")]
    BillPayment,
    #[serde(rename = "CREDIT")]
    Credit,
    #[serde(rename = "DEBIT")]
    Debit,
    #[serde(rename = "DEPOSIT")]
    Deposit,
    #[serde(rename = "DIRECT_DEPOSIT")]
    DirectDeposit,
    #[serde(rename = "DIVIDEND")]
    Dividend,
    #[serde(rename = "FEE")]
    Fee,
    #[serde(rename = "INTEREST")]
    Interest,
    #[serde(rename = "MERCHANT_PAYMENT")]
    MerchantPayment,
    #[serde(rename = "MERCHANT_REFUND")]
    MerchantRefund,
    #[serde(rename = "TRANSFER_IN")]
    TransferIn,
    #[serde(rename = "TRANSFER_OUT")]
    TransferOut,
    #[serde(rename = "WITHDRAWAL")]
    Withdrawal,
}
impl validator::Validate for DigitalWalletTransactionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for DigitalWalletTransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DigitalWalletTransactionType::Adjustment => write!(f, "ADJUSTMENT"),
            DigitalWalletTransactionType::BillPayment => write!(f, "BILL_PAYMENT"),
            DigitalWalletTransactionType::Credit => write!(f, "CREDIT"),
            DigitalWalletTransactionType::Debit => write!(f, "DEBIT"),
            DigitalWalletTransactionType::Deposit => write!(f, "DEPOSIT"),
            DigitalWalletTransactionType::DirectDeposit => write!(f, "DIRECT_DEPOSIT"),
            DigitalWalletTransactionType::Dividend => write!(f, "DIVIDEND"),
            DigitalWalletTransactionType::Fee => write!(f, "FEE"),
            DigitalWalletTransactionType::Interest => write!(f, "INTEREST"),
            DigitalWalletTransactionType::MerchantPayment => {
                write!(f, "MERCHANT_PAYMENT")
            }
            DigitalWalletTransactionType::MerchantRefund => write!(f, "MERCHANT_REFUND"),
            DigitalWalletTransactionType::TransferIn => write!(f, "TRANSFER_IN"),
            DigitalWalletTransactionType::TransferOut => write!(f, "TRANSFER_OUT"),
            DigitalWalletTransactionType::Withdrawal => write!(f, "WITHDRAWAL"),
        }
    }
}
impl std::str::FromStr for DigitalWalletTransactionType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ADJUSTMENT" => std::result::Result::Ok(DigitalWalletTransactionType::Adjustment),
            "BILL_PAYMENT" => std::result::Result::Ok(DigitalWalletTransactionType::BillPayment),
            "CREDIT" => std::result::Result::Ok(DigitalWalletTransactionType::Credit),
            "DEBIT" => std::result::Result::Ok(DigitalWalletTransactionType::Debit),
            "DEPOSIT" => std::result::Result::Ok(DigitalWalletTransactionType::Deposit),
            "DIRECT_DEPOSIT" => {
                std::result::Result::Ok(DigitalWalletTransactionType::DirectDeposit)
            }
            "DIVIDEND" => std::result::Result::Ok(DigitalWalletTransactionType::Dividend),
            "FEE" => std::result::Result::Ok(DigitalWalletTransactionType::Fee),
            "INTEREST" => std::result::Result::Ok(DigitalWalletTransactionType::Interest),
            "MERCHANT_PAYMENT" => {
                std::result::Result::Ok(DigitalWalletTransactionType::MerchantPayment)
            }
            "MERCHANT_REFUND" => {
                std::result::Result::Ok(DigitalWalletTransactionType::MerchantRefund)
            }
            "TRANSFER_IN" => std::result::Result::Ok(DigitalWalletTransactionType::TransferIn),
            "TRANSFER_OUT" => std::result::Result::Ok(DigitalWalletTransactionType::TransferOut),
            "WITHDRAWAL" => std::result::Result::Ok(DigitalWalletTransactionType::Withdrawal),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Defines the status of a document
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DocumentStatus {
    #[serde(rename = "AVAILABLE")]
    Available,
    #[serde(rename = "PROCESSING")]
    Processing,
    #[serde(rename = "FAILED")]
    Failed,
}
impl validator::Validate for DocumentStatus {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for DocumentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DocumentStatus::Available => write!(f, "AVAILABLE"),
            DocumentStatus::Processing => write!(f, "PROCESSING"),
            DocumentStatus::Failed => write!(f, "FAILED"),
        }
    }
}
impl std::str::FromStr for DocumentStatus {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AVAILABLE" => std::result::Result::Ok(DocumentStatus::Available),
            "PROCESSING" => std::result::Result::Ok(DocumentStatus::Processing),
            "FAILED" => std::result::Result::Ok(DocumentStatus::Failed),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Country and region of country for the legal jurisdiction of an entity
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Domicile {
    /// String of maximum length 64
    #[serde(rename = "region")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// ISO 3166 Country Code
    #[serde(rename = "country")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<models::Iso3166CountryCode>,
}
impl Domicile {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Domicile {
        Domicile {
            region: None,
            country: None,
        }
    }
}
/// Converts the Domicile value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Domicile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.region
                .as_ref()
                .map(|region| ["region".to_string(), region.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Domicile value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Domicile {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub region: Vec<String>,
            pub country: Vec<models::Iso3166CountryCode>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Domicile".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "region" => intermediate_rep.region.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "country" => intermediate_rep.country.push(
                        <models::Iso3166CountryCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Domicile".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Domicile {
            region: intermediate_rep.region.into_iter().next(),
            country: intermediate_rep.country.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Domicile>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Domicile>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Domicile - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Domicile> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Domicile as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Domicile - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// An error entity which can be used at the API level for error responses or at the account level to indicate a problem specific to a particular account. See the error codes and descriptions defined in the latest FDX API Specification document, section 6.2 Errors
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Error {
    /// Error code defined by FDX API Specification or Data Provider indicating the error situation which has occurred
    #[serde(rename = "code")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// End user displayable information which might help the customer diagnose an error
    #[serde(rename = "message")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Message used to debug the root cause of the error. Contents should not be used in consumer's business logic. Can change at any time and should only be used for consumer to communicate with the data provider about an issue. Provider can include an error GUID in message for their use.
    #[serde(rename = "debugMessage")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug_message: Option<String>,
}
impl Error {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Error {
        Error {
            code: None,
            message: None,
            debug_message: None,
        }
    }
}
/// Converts the Error value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.code
                .as_ref()
                .map(|code| ["code".to_string(), code.to_string()].join(",")),
            self.message
                .as_ref()
                .map(|message| ["message".to_string(), message.to_string()].join(",")),
            self.debug_message.as_ref().map(|debug_message| {
                ["debugMessage".to_string(), debug_message.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Error value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Error {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub code: Vec<String>,
            pub message: Vec<String>,
            pub debug_message: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Error".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "code" => intermediate_rep.code.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "message" => intermediate_rep.message.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "debugMessage" => intermediate_rep.debug_message.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Error".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Error {
            code: intermediate_rep.code.into_iter().next(),
            message: intermediate_rep.message.into_iter().next(),
            debug_message: intermediate_rep.debug_message.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Error>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Error>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Error - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Error> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => match <Error as std::str::FromStr>::from_str(value) {
                std::result::Result::Ok(value) => {
                    std::result::Result::Ok(header::IntoHeaderValue(value))
                }
                std::result::Result::Err(err) => std::result::Result::Err(format!(
                    r#"Unable to convert header value '{value}' into Error - {err}"#
                )),
            },
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Universally unique identifier for this interaction, used across all FDX API requests and responses
#[derive(Debug, Clone, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct FapiInteractionId(uuid::Uuid);
impl validator::Validate for FapiInteractionId {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::convert::From<uuid::Uuid> for FapiInteractionId {
    fn from(x: uuid::Uuid) -> Self {
        FapiInteractionId(x)
    }
}
impl std::convert::From<FapiInteractionId> for uuid::Uuid {
    fn from(x: FapiInteractionId) -> Self {
        x.0
    }
}
/// Financial Institution provider-specific attribute
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct FiAttribute {
    /// Name of attribute
    #[serde(rename = "name")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Value of attribute
    #[serde(rename = "value")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
impl FiAttribute {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> FiAttribute {
        FiAttribute {
            name: None,
            value: None,
        }
    }
}
/// Converts the FiAttribute value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for FiAttribute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.name
                .as_ref()
                .map(|name| ["name".to_string(), name.to_string()].join(",")),
            self.value
                .as_ref()
                .map(|value| ["value".to_string(), value.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a FiAttribute value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for FiAttribute {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub name: Vec<String>,
            pub value: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing FiAttribute".to_string(),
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
                    "value" => intermediate_rep.value.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing FiAttribute".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(FiAttribute {
            name: intermediate_rep.name.into_iter().next(),
            value: intermediate_rep.value.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<FiAttribute>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<FiAttribute>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for FiAttribute - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}

mod deref_impls {
    use super::*;
    impl std::ops::Deref for FapiInteractionId {
        type Target = uuid::Uuid;
        fn deref(&self) -> &uuid::Uuid {
            &self.0
        }
    }
    impl std::ops::DerefMut for FapiInteractionId {
        fn deref_mut(&mut self) -> &mut uuid::Uuid {
            &mut self.0
        }
    }
}
