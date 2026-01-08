use super::*;
/// Converts the Transactions value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Transactions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Transactions value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Transactions {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub page: Vec<models::PageMetadata>,
            pub links: Vec<models::PageMetadataLinks>,
            pub transactions: Vec<Vec<models::TransactionsAllOfTransactions>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Transactions".to_string(),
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
                    "transactions" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Transactions"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Transactions".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Transactions {
            page: intermediate_rep.page.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            transactions: intermediate_rep.transactions.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Transactions>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Transactions>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Transactions - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Transactions> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Transactions as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Transactions - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[allow(non_camel_case_types, clippy::large_enum_variant)]
pub enum TransactionsAllOfTransactions {
    BuyNowPayLaterTransaction(models::BuyNowPayLaterTransaction),
    CommercialTransaction(models::CommercialTransaction),
    DepositTransaction(models::DepositTransaction),
    DigitalWalletTransaction(models::DigitalWalletTransaction),
    InsuranceTransaction(models::InsuranceTransaction),
    InvestmentTransaction(models::InvestmentTransaction),
    LineOfCreditTransaction(models::LineOfCreditTransaction),
    LoanTransaction(models::LoanTransaction),
}
impl validator::Validate for TransactionsAllOfTransactions {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        match self {
            Self::BuyNowPayLaterTransaction(v) => v.validate(),
            Self::CommercialTransaction(v) => v.validate(),
            Self::DepositTransaction(v) => v.validate(),
            Self::DigitalWalletTransaction(v) => v.validate(),
            Self::InsuranceTransaction(v) => v.validate(),
            Self::InvestmentTransaction(v) => v.validate(),
            Self::LineOfCreditTransaction(v) => v.validate(),
            Self::LoanTransaction(v) => v.validate(),
        }
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a TransactionsAllOfTransactions value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TransactionsAllOfTransactions {
    type Err = serde_json::Error;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        serde_json::from_str(s)
    }
}
impl From<models::BuyNowPayLaterTransaction> for TransactionsAllOfTransactions {
    fn from(value: models::BuyNowPayLaterTransaction) -> Self {
        Self::BuyNowPayLaterTransaction(value)
    }
}
impl From<models::CommercialTransaction> for TransactionsAllOfTransactions {
    fn from(value: models::CommercialTransaction) -> Self {
        Self::CommercialTransaction(value)
    }
}
impl From<models::DepositTransaction> for TransactionsAllOfTransactions {
    fn from(value: models::DepositTransaction) -> Self {
        Self::DepositTransaction(value)
    }
}
impl From<models::DigitalWalletTransaction> for TransactionsAllOfTransactions {
    fn from(value: models::DigitalWalletTransaction) -> Self {
        Self::DigitalWalletTransaction(value)
    }
}
impl From<models::InsuranceTransaction> for TransactionsAllOfTransactions {
    fn from(value: models::InsuranceTransaction) -> Self {
        Self::InsuranceTransaction(value)
    }
}
impl From<models::InvestmentTransaction> for TransactionsAllOfTransactions {
    fn from(value: models::InvestmentTransaction) -> Self {
        Self::InvestmentTransaction(value)
    }
}
impl From<models::LineOfCreditTransaction> for TransactionsAllOfTransactions {
    fn from(value: models::LineOfCreditTransaction) -> Self {
        Self::LineOfCreditTransaction(value)
    }
}
impl From<models::LoanTransaction> for TransactionsAllOfTransactions {
    fn from(value: models::LoanTransaction) -> Self {
        Self::LoanTransaction(value)
    }
}
/// Transaction transfer direction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum TransferDirection {
    #[serde(rename = "IN")]
    In,
    #[serde(rename = "OUT")]
    Out,
}
impl validator::Validate for TransferDirection {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for TransferDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            TransferDirection::In => write!(f, "IN"),
            TransferDirection::Out => write!(f, "OUT"),
        }
    }
}
impl std::str::FromStr for TransferDirection {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "IN" => std::result::Result::Ok(TransferDirection::In),
            "OUT" => std::result::Result::Ok(TransferDirection::Out),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// The amount limits for incoming and outgoing transfers
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct TransferLimits {
    /// Limits for outgoing transfers from the account
    #[serde(rename = "out")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out: Option<models::PaymentNetworkTransferLimits>,
    /// Limits for incoming transfers to the account
    #[serde(rename = "in")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_in: Option<models::PaymentNetworkTransferLimits>,
}
impl TransferLimits {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> TransferLimits {
        TransferLimits {
            out: None,
            r_in: None,
        }
    }
}
/// Converts the TransferLimits value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for TransferLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a TransferLimits value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for TransferLimits {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub out: Vec<models::PaymentNetworkTransferLimits>,
            pub r_in: Vec<models::PaymentNetworkTransferLimits>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing TransferLimits".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "out" => intermediate_rep.out.push(
                        <models::PaymentNetworkTransferLimits as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "in" => intermediate_rep.r_in.push(
                        <models::PaymentNetworkTransferLimits as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing TransferLimits".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(TransferLimits {
            out: intermediate_rep.out.into_iter().next(),
            r_in: intermediate_rep.r_in.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<TransferLimits>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<TransferLimits>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for TransferLimits - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<TransferLimits> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <TransferLimits as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into TransferLimits - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The source of Treasury Management account definition; one of BAI, BTRS, ISO, SWIFT
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum TreasuryManagementType {
    #[serde(rename = "BAI")]
    Bai,
    #[serde(rename = "BTRS")]
    Btrs,
    #[serde(rename = "ISO")]
    Iso,
    #[serde(rename = "SWIFT")]
    Swift,
}
impl validator::Validate for TreasuryManagementType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for TreasuryManagementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            TreasuryManagementType::Bai => write!(f, "BAI"),
            TreasuryManagementType::Btrs => write!(f, "BTRS"),
            TreasuryManagementType::Iso => write!(f, "ISO"),
            TreasuryManagementType::Swift => write!(f, "SWIFT"),
        }
    }
}
impl std::str::FromStr for TreasuryManagementType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BAI" => std::result::Result::Ok(TreasuryManagementType::Bai),
            "BTRS" => std::result::Result::Ok(TreasuryManagementType::Btrs),
            "ISO" => std::result::Result::Ok(TreasuryManagementType::Iso),
            "SWIFT" => std::result::Result::Ok(TreasuryManagementType::Swift),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// The units of an investment transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum UnitType {
    #[serde(rename = "CURRENCY")]
    Currency,
    #[serde(rename = "SHARES")]
    Shares,
}
