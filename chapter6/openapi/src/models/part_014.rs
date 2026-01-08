use super::*;
impl validator::Validate for HoldingSecurity {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        match self {
            Self::DebtSecurity(v) => v.validate(),
            Self::MutualFundSecurity(v) => v.validate(),
            Self::OptionSecurity(v) => v.validate(),
            Self::OtherSecurity(v) => v.validate(),
            Self::StockSecurity(v) => v.validate(),
            Self::SweepSecurity(v) => v.validate(),
        }
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a HoldingSecurity value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for HoldingSecurity {
    type Err = serde_json::Error;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        serde_json::from_str(s)
    }
}
impl From<models::DebtSecurity> for HoldingSecurity {
    fn from(value: models::DebtSecurity) -> Self {
        Self::DebtSecurity(value)
    }
}
impl From<models::MutualFundSecurity> for HoldingSecurity {
    fn from(value: models::MutualFundSecurity) -> Self {
        Self::MutualFundSecurity(value)
    }
}
impl From<models::OptionSecurity> for HoldingSecurity {
    fn from(value: models::OptionSecurity) -> Self {
        Self::OptionSecurity(value)
    }
}
impl From<models::OtherSecurity> for HoldingSecurity {
    fn from(value: models::OtherSecurity) -> Self {
        Self::OtherSecurity(value)
    }
}
impl From<models::StockSecurity> for HoldingSecurity {
    fn from(value: models::StockSecurity) -> Self {
        Self::StockSecurity(value)
    }
}
impl From<models::SweepSecurity> for HoldingSecurity {
    fn from(value: models::SweepSecurity) -> Self {
        Self::SweepSecurity(value)
    }
}
/// The subtype of an investment holding
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum HoldingSubType {
    #[serde(rename = "CASH")]
    Cash,
    #[serde(rename = "MONEYMARKET")]
    Moneymarket,
}
impl validator::Validate for HoldingSubType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for HoldingSubType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            HoldingSubType::Cash => write!(f, "CASH"),
            HoldingSubType::Moneymarket => write!(f, "MONEYMARKET"),
        }
    }
}
impl std::str::FromStr for HoldingSubType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CASH" => std::result::Result::Ok(HoldingSubType::Cash),
            "MONEYMARKET" => std::result::Result::Ok(HoldingSubType::Moneymarket),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// The type of an investment holding    | Value | Description |   |-----|-----|   | ANNUITY | Financial product that pays out a fixed stream of payments |   | BOND | Debt security as a loan to a government, agency or company, repaid with interest |   | CD | Certificate of Deposit, a savings account with a fixed rate and term |   | DIGITALASSET | Digital representation of an asset or right that is stored and transferred on a digital network such as the internet or a blockchain |   | MUTUALFUND | Pooled collection of assets invested in stocks, bonds, and other securities |   | OPTION | The right to buy a specific number of stock shares at a pre-set price |   | OTHER | Another type of holding not listed here |   | STOCK | A share in the ownership of a company |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum HoldingType {
    #[serde(rename = "ANNUITY")]
    Annuity,
    #[serde(rename = "BOND")]
    Bond,
    #[serde(rename = "CD")]
    Cd,
    #[serde(rename = "DIGITALASSET")]
    Digitalasset,
    #[serde(rename = "MUTUALFUND")]
    Mutualfund,
    #[serde(rename = "OPTION")]
    Option,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "STOCK")]
    Stock,
}
impl validator::Validate for HoldingType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for HoldingType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            HoldingType::Annuity => write!(f, "ANNUITY"),
            HoldingType::Bond => write!(f, "BOND"),
            HoldingType::Cd => write!(f, "CD"),
            HoldingType::Digitalasset => write!(f, "DIGITALASSET"),
            HoldingType::Mutualfund => write!(f, "MUTUALFUND"),
            HoldingType::Option => write!(f, "OPTION"),
            HoldingType::Other => write!(f, "OTHER"),
            HoldingType::Stock => write!(f, "STOCK"),
        }
    }
}
impl std::str::FromStr for HoldingType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUITY" => std::result::Result::Ok(HoldingType::Annuity),
            "BOND" => std::result::Result::Ok(HoldingType::Bond),
            "CD" => std::result::Result::Ok(HoldingType::Cd),
            "DIGITALASSET" => std::result::Result::Ok(HoldingType::Digitalasset),
            "MUTUALFUND" => std::result::Result::Ok(HoldingType::Mutualfund),
            "OPTION" => std::result::Result::Ok(HoldingType::Option),
            "OTHER" => std::result::Result::Ok(HoldingType::Other),
            "STOCK" => std::result::Result::Ok(HoldingType::Stock),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// HTTP Methods to use for requests
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum HttpAction {
    #[serde(rename = "DELETE")]
    Delete,
    #[serde(rename = "GET")]
    Get,
    #[serde(rename = "PATCH")]
    Patch,
    #[serde(rename = "POST")]
    Post,
    #[serde(rename = "PUT")]
    Put,
}
impl validator::Validate for HttpAction {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for HttpAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            HttpAction::Delete => write!(f, "DELETE"),
            HttpAction::Get => write!(f, "GET"),
            HttpAction::Patch => write!(f, "PATCH"),
            HttpAction::Post => write!(f, "POST"),
            HttpAction::Put => write!(f, "PUT"),
        }
    }
}
impl std::str::FromStr for HttpAction {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "DELETE" => std::result::Result::Ok(HttpAction::Delete),
            "GET" => std::result::Result::Ok(HttpAction::Get),
            "PATCH" => std::result::Result::Ok(HttpAction::Patch),
            "POST" => std::result::Result::Ok(HttpAction::Post),
            "PUT" => std::result::Result::Ok(HttpAction::Put),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Value for a unique identifier
#[derive(Debug, Clone, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Identifier(String);
impl validator::Validate for Identifier {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::convert::From<String> for Identifier {
    fn from(x: String) -> Self {
        Identifier(x)
    }
}
impl std::fmt::Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
impl std::str::FromStr for Identifier {
    type Err = std::string::ParseError;
    fn from_str(x: &str) -> std::result::Result<Self, Self::Err> {
        std::result::Result::Ok(Identifier(x.to_string()))
    }
}
impl std::convert::From<Identifier> for String {
    fn from(x: Identifier) -> Self {
        x.0
    }
}
/// The type of income of an investment transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum IncomeType {
    #[serde(rename = "CGLONG")]
    Cglong,
    #[serde(rename = "CGSHORT")]
    Cgshort,
    #[serde(rename = "MISC")]
    Misc,
}
impl validator::Validate for IncomeType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for IncomeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            IncomeType::Cglong => write!(f, "CGLONG"),
            IncomeType::Cgshort => write!(f, "CGSHORT"),
            IncomeType::Misc => write!(f, "MISC"),
        }
    }
}
impl std::str::FromStr for IncomeType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CGLONG" => std::result::Result::Ok(IncomeType::Cglong),
            "CGSHORT" => std::result::Result::Ok(IncomeType::Cgshort),
            "MISC" => std::result::Result::Ok(IncomeType::Misc),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}

mod deref_impls {
    use super::*;
    impl std::ops::Deref for Identifier {
        type Target = String;
        fn deref(&self) -> &String {
            &self.0
        }
    }
    impl std::ops::DerefMut for Identifier {
        fn deref_mut(&mut self) -> &mut String {
            &mut self.0
        }
    }
}
