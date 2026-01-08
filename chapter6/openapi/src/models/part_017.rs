use super::*;
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<InvestmentAccount>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<InvestmentAccount>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for InvestmentAccount - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<InvestmentAccount> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <InvestmentAccount as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into InvestmentAccount - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// A point-in-time balance of the investment account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct InvestmentBalance {
    /// Name of the balance
    #[serde(rename = "balanceName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_name: Option<String>,
    /// Description of balance
    #[serde(rename = "balanceDescription")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_description: Option<String>,
    /// AMOUNT, PERCENTAGE
    #[serde(rename = "balanceType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_type: Option<models::InvestmentBalanceType>,
    /// Value of named balance
    #[serde(rename = "balanceValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_value: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "balanceDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_date: Option<chrono::naive::NaiveDate>,
    /// Currency if different from that of account
    #[serde(rename = "currency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<models::Currency>,
}
impl InvestmentBalance {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> InvestmentBalance {
        InvestmentBalance {
            balance_name: None,
            balance_description: None,
            balance_type: None,
            balance_value: None,
            balance_date: None,
            currency: None,
        }
    }
}
/// Converts the InvestmentBalance value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for InvestmentBalance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.balance_name.as_ref().map(|balance_name| {
                ["balanceName".to_string(), balance_name.to_string()].join(",")
            }),
            self.balance_description
                .as_ref()
                .map(|balance_description| {
                    [
                        "balanceDescription".to_string(),
                        balance_description.to_string(),
                    ]
                    .join(",")
                }),
            self.balance_value.as_ref().map(|balance_value| {
                ["balanceValue".to_string(), balance_value.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a InvestmentBalance value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for InvestmentBalance {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub balance_name: Vec<String>,
            pub balance_description: Vec<String>,
            pub balance_type: Vec<models::InvestmentBalanceType>,
            pub balance_value: Vec<f64>,
            pub balance_date: Vec<chrono::naive::NaiveDate>,
            pub currency: Vec<models::Currency>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing InvestmentBalance".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "balanceName" => intermediate_rep.balance_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceDescription" => intermediate_rep.balance_description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceType" => intermediate_rep.balance_type.push(
                        <models::InvestmentBalanceType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceValue" => intermediate_rep.balance_value.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceDate" => intermediate_rep.balance_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currency" => intermediate_rep.currency.push(
                        <models::Currency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing InvestmentBalance".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(InvestmentBalance {
            balance_name: intermediate_rep.balance_name.into_iter().next(),
            balance_description: intermediate_rep.balance_description.into_iter().next(),
            balance_type: intermediate_rep.balance_type.into_iter().next(),
            balance_value: intermediate_rep.balance_value.into_iter().next(),
            balance_date: intermediate_rep.balance_date.into_iter().next(),
            currency: intermediate_rep.currency.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<InvestmentBalance>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<InvestmentBalance>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for InvestmentBalance - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<InvestmentBalance> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <InvestmentBalance as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into InvestmentBalance - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The type of an investment balance
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum InvestmentBalanceType {
    #[serde(rename = "AMOUNT")]
    Amount,
    #[serde(rename = "PERCENTAGE")]
    Percentage,
}
impl validator::Validate for InvestmentBalanceType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for InvestmentBalanceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            InvestmentBalanceType::Amount => write!(f, "AMOUNT"),
            InvestmentBalanceType::Percentage => write!(f, "PERCENTAGE"),
        }
    }
}
impl std::str::FromStr for InvestmentBalanceType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AMOUNT" => std::result::Result::Ok(InvestmentBalanceType::Amount),
            "PERCENTAGE" => std::result::Result::Ok(InvestmentBalanceType::Percentage),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Any loan information against an investment account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct InvestmentLoan {
    /// Unique identifier for this loan
    #[serde(rename = "loanId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_id: Option<String>,
    /// Description of loan
    #[serde(rename = "loanDescription")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_description: Option<String>,
    /// Initial loan balance amount
    #[serde(rename = "initialLoanBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_loan_balance: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "loanStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_start_date: Option<chrono::naive::NaiveDate>,
    /// Current loan principal balance amount
    #[serde(rename = "currentLoanBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_loan_balance: Option<f64>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "dateAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_as_of: Option<chrono::DateTime<chrono::Utc>>,
    /// Loan annual interest rate for the loan
    #[serde(rename = "loanRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_rate: Option<f64>,
    /// Loan payment amount
    #[serde(rename = "loanPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_payment_amount: Option<f64>,
    /// WEEKLY, BIWEEKLY, TWICEMONTHLY, MONTHLY, FOURWEEKS, BIMONTHLY, QUARTERLY, SEMIANNUALLY, ANNUALLY, OTHER
    #[serde(rename = "loanPaymentFrequency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_payment_frequency: Option<models::LoanPaymentFrequency>,
    /// Initial number of loan payments
    #[serde(rename = "loanPaymentInitial")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_payment_initial: Option<f64>,
    /// Remaining number of loan payments
    #[serde(rename = "loanPaymentsRemaining")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_payments_remaining: Option<i32>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "loanMaturityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_maturity_date: Option<chrono::naive::NaiveDate>,
    /// Total interest paid to date on this loan
    #[serde(rename = "loanInterestToDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_interest_to_date: Option<f64>,
    /// Total projected interest to be paid on this loan
    #[serde(rename = "loanTotalProjectedInterest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_total_projected_interest: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "loanNextPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_next_payment_date: Option<chrono::naive::NaiveDate>,
}
impl InvestmentLoan {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> InvestmentLoan {
        InvestmentLoan {
            loan_id: None,
            loan_description: None,
            initial_loan_balance: None,
            loan_start_date: None,
            current_loan_balance: None,
            date_as_of: None,
            loan_rate: None,
            loan_payment_amount: None,
            loan_payment_frequency: None,
            loan_payment_initial: None,
            loan_payments_remaining: None,
            loan_maturity_date: None,
            loan_interest_to_date: None,
            loan_total_projected_interest: None,
            loan_next_payment_date: None,
        }
    }
}
/// Converts the InvestmentLoan value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for InvestmentLoan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.loan_id
                .as_ref()
                .map(|loan_id| ["loanId".to_string(), loan_id.to_string()].join(",")),
            self.loan_description.as_ref().map(|loan_description| {
                ["loanDescription".to_string(), loan_description.to_string()].join(",")
            }),
            self.initial_loan_balance
                .as_ref()
                .map(|initial_loan_balance| {
                    [
                        "initialLoanBalance".to_string(),
                        initial_loan_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.current_loan_balance
                .as_ref()
                .map(|current_loan_balance| {
                    [
                        "currentLoanBalance".to_string(),
                        current_loan_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.loan_rate
                .as_ref()
                .map(|loan_rate| ["loanRate".to_string(), loan_rate.to_string()].join(",")),
            self.loan_payment_amount
                .as_ref()
                .map(|loan_payment_amount| {
                    [
                        "loanPaymentAmount".to_string(),
                        loan_payment_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.loan_payment_initial
                .as_ref()
                .map(|loan_payment_initial| {
                    [
                        "loanPaymentInitial".to_string(),
                        loan_payment_initial.to_string(),
                    ]
                    .join(",")
                }),
            self.loan_payments_remaining
                .as_ref()
                .map(|loan_payments_remaining| {
                    [
                        "loanPaymentsRemaining".to_string(),
                        loan_payments_remaining.to_string(),
                    ]
                    .join(",")
                }),
            self.loan_interest_to_date
                .as_ref()
                .map(|loan_interest_to_date| {
                    [
                        "loanInterestToDate".to_string(),
                        loan_interest_to_date.to_string(),
                    ]
                    .join(",")
                }),
            self.loan_total_projected_interest
                .as_ref()
                .map(|loan_total_projected_interest| {
                    [
                        "loanTotalProjectedInterest".to_string(),
                        loan_total_projected_interest.to_string(),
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
/// Converts Query Parameters representation (style=form, explode=false) to a InvestmentLoan value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for InvestmentLoan {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub loan_id: Vec<String>,
            pub loan_description: Vec<String>,
            pub initial_loan_balance: Vec<f64>,
            pub loan_start_date: Vec<chrono::naive::NaiveDate>,
            pub current_loan_balance: Vec<f64>,
            pub date_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub loan_rate: Vec<f64>,
            pub loan_payment_amount: Vec<f64>,
            pub loan_payment_frequency: Vec<models::LoanPaymentFrequency>,
            pub loan_payment_initial: Vec<f64>,
            pub loan_payments_remaining: Vec<i32>,
            pub loan_maturity_date: Vec<chrono::naive::NaiveDate>,
            pub loan_interest_to_date: Vec<f64>,
            pub loan_total_projected_interest: Vec<f64>,
            pub loan_next_payment_date: Vec<chrono::naive::NaiveDate>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing InvestmentLoan".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "loanId" => intermediate_rep.loan_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanDescription" => intermediate_rep.loan_description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "initialLoanBalance" => intermediate_rep.initial_loan_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanStartDate" => intermediate_rep.loan_start_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentLoanBalance" => intermediate_rep.current_loan_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "dateAsOf" => intermediate_rep.date_as_of.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanRate" => intermediate_rep.loan_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanPaymentAmount" => intermediate_rep.loan_payment_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanPaymentFrequency" => intermediate_rep.loan_payment_frequency.push(
                        <models::LoanPaymentFrequency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanPaymentInitial" => intermediate_rep.loan_payment_initial.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanPaymentsRemaining" => intermediate_rep.loan_payments_remaining.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanMaturityDate" => intermediate_rep.loan_maturity_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanInterestToDate" => intermediate_rep.loan_interest_to_date.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanTotalProjectedInterest" => {
                        intermediate_rep.loan_total_projected_interest.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "loanNextPaymentDate" => intermediate_rep.loan_next_payment_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing InvestmentLoan".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(InvestmentLoan {
            loan_id: intermediate_rep.loan_id.into_iter().next(),
            loan_description: intermediate_rep.loan_description.into_iter().next(),
            initial_loan_balance: intermediate_rep.initial_loan_balance.into_iter().next(),
            loan_start_date: intermediate_rep.loan_start_date.into_iter().next(),
            current_loan_balance: intermediate_rep.current_loan_balance.into_iter().next(),
            date_as_of: intermediate_rep.date_as_of.into_iter().next(),
            loan_rate: intermediate_rep.loan_rate.into_iter().next(),
            loan_payment_amount: intermediate_rep.loan_payment_amount.into_iter().next(),
            loan_payment_frequency: intermediate_rep.loan_payment_frequency.into_iter().next(),
            loan_payment_initial: intermediate_rep.loan_payment_initial.into_iter().next(),
            loan_payments_remaining: intermediate_rep.loan_payments_remaining.into_iter().next(),
            loan_maturity_date: intermediate_rep.loan_maturity_date.into_iter().next(),
            loan_interest_to_date: intermediate_rep.loan_interest_to_date.into_iter().next(),
            loan_total_projected_interest: intermediate_rep
                .loan_total_projected_interest
                .into_iter()
                .next(),
            loan_next_payment_date: intermediate_rep.loan_next_payment_date.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<InvestmentLoan>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<InvestmentLoan>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for InvestmentLoan - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<InvestmentLoan> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <InvestmentLoan as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into InvestmentLoan - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Specific transaction information
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct InvestmentTransaction {
    /// Value for a unique identifier
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Value for a unique identifier
    #[serde(rename = "transactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "postedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "transactionTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    /// The description of the transaction, such as information about a merchant's name or place of business in a manner that is user friendly and accessible to the customer. Detailed information on a payee, such as address, can be sent in `transactionPayee`
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The merchant or individual payee who was involved in the transaction
    #[serde(rename = "transactionPayee")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_payee: Option<models::TransactionPayee>,
    /// DEBIT, CREDIT, MEMO
    #[serde(rename = "debitCreditMemo")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debit_credit_memo: Option<models::DebitCreditMemo>,
    /// PENDING, MEMO, POSTED, AUTHORIZATION
    #[serde(rename = "status")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<models::TransactionStatus>,
    /// The amount of money in the account currency
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Rewards earned with this transaction. If data provider does not have rewards data available alongside full Transaction details, instead of including in full `/transactions` response this can be returned as part of `/reward-transactions` endpoint
    #[serde(rename = "reward")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward: Option<models::TransactionReward>,
    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
    /// Links relative to this containing entity
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink>>,
    #[serde(rename = "accountCategory")]
    pub account_category: crate::types::Object,
    /// Value for a unique identifier
    #[serde(rename = "referenceTransactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_transaction_id: Option<String>,
    /// The payment card number (e.g. debit, credit or digital), suitably masked, used to originate the transaction. May differ from primary account number as a secondary or employee card or a one-time use number. This is an optional field and won't be returned for certain types of transactions such as cash or check deposits
    #[serde(rename = "cardNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_number_display: Option<String>,
    /// String of maximum length 255
    #[serde(rename = "memo")]
    #[validate(length(max = 255), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    /// Transaction category, preferably MCC or SIC.
    #[serde(rename = "category")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Transaction category detail specifying the standard of the transaction category. For example, \"MCC\"
    #[serde(rename = "subCategory")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_category: Option<String>,
    /// A tracking reference identifier
    #[serde(rename = "reference")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// The amount of money in the foreign currency
    #[serde(rename = "foreignAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_amount: Option<f64>,
    /// The ISO 4217 code of the foreign currency
    #[serde(rename = "foreignCurrency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_currency: Option<models::Iso4217CurrencyCode>,
    /// Array of Image Identifiers (unique to this transaction) used to retrieve Images of check or transaction receipt
    #[serde(rename = "imageIds")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_ids: Option<Vec<String>>,
    /// Breakdown of the transaction details
    #[serde(rename = "lineItem")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_item: Option<Vec<models::LineItem>>,
    /// PURCHASED, SOLD, PURCHASEDTOCOVER, ADJUSTMENT, PURCHASETOOPEN, PURCHASETOCLOSE, SOLDTOOPEN, SOLDTOCLOSE, INTEREST, MARGININTEREST, REINVESTOFINCOME, RETURNOFCAPITAL, TRANSFER, CONTRIBUTION, FEE, OPTIONEXERCISE, OPTIONEXPIRATION, DIVIDEND, DIVIDENDREINVEST, SPLIT, CLOSURE, INCOME, EXPENSE, CLOSUREOPT, INVEXPENSE, JRNLSEC, JRNLFUND, OTHER, DIV, SRVCHG, DEP, DEPOSIT, ATM, POS, XFER, CHECK, PAYMENT, CASH, DIRECTDEP, DIRECTDEBIT, REPEATPMT
    #[serde(rename = "transactionType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<models::InvestmentTransactionType>,
    /// Required for stock, mutual funds. Number of shares (with decimals). Negative numbers indicate securities are being removed from the account
    #[serde(rename = "shares")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<f64>,
    /// Cash value for bonds
    #[serde(rename = "faceValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_value: Option<f64>,
    /// Unit purchase price
    #[serde(rename = "price")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// Unique identifier of security
    #[serde(rename = "securityId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_id: Option<String>,
    /// CINS, CMC, CME, CUSIP, ISIN, ITSA, NASDAQ, SEDOL, SICC, VALOR, WKN
    #[serde(rename = "securityIdType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_id_type: Option<models::SecurityIdType>,
    /// BOND, DEBT, DIGITALASSET, MUTUALFUND, OPTION, OTHER, STOCK, SWEEP
    #[serde(rename = "securityType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_type: Option<models::SecurityType>,
    /// Ticker symbol
    #[serde(rename = "symbol")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Portion of unit price that is attributed to the dealer markup
    #[serde(rename = "markup")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub markup: Option<f64>,
    /// Transaction commission
    #[serde(rename = "commission")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commission: Option<f64>,
    /// Taxes on the trade
    #[serde(rename = "taxes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taxes: Option<f64>,
    /// Fees applied to the trade
    #[serde(rename = "fees")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fees: Option<f64>,
    /// Load on the transaction
    #[serde(rename = "load")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load: Option<f64>,
    /// Source of money. One of PRETAX, AFTERTAX, MATCH, PROFITSHARING, ROLLOVER, OTHERVEST, OTHERNONVEST
    #[serde(rename = "inv401kSource")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inv401k_source: Option<models::Inv401kSourceType>,
    /// Confirmation number of the transaction
    #[serde(rename = "confirmationNumber")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmation_number: Option<String>,
    /// Cash for fractional units (used for stock splits)
    #[serde(rename = "fractionalCash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fractional_cash: Option<f64>,
    /// Type of investment income. One of CGLONG (capital gains-long term), CGSHORT (capital gains-short term), MISC
    #[serde(rename = "incomeType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub income_type: Option<models::IncomeType>,
    /// Number of shares before split
    #[serde(rename = "oldUnits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_units: Option<f64>,
    /// Split ratio numerator
    #[serde(rename = "splitRatioNumerator")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split_ratio_numerator: Option<f64>,
    /// Split ratio denominator
    #[serde(rename = "splitRatioDenominator")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split_ratio_denominator: Option<f64>,
    /// Number of shares after split
    #[serde(rename = "newUnits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_units: Option<f64>,
    /// Sub-account security Type. One of CASH, MARGIN, SHORT, OTHERS
    #[serde(rename = "subAccountSec")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_account_sec: Option<models::SubAccountType>,
    /// From which account money came in. One of CASH, MARGIN, SHORT, OTHERS
    #[serde(rename = "subAccountFund")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_account_fund: Option<models::SubAccountType>,
    /// For 401k accounts only. This indicates the transaction was due to a loan or a loan repayment
    #[serde(rename = "loanId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_id: Option<String>,
    /// How much loan pre-payment is principal
    #[serde(rename = "loanPrincipal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_principal: Option<f64>,
    /// How much loan pre-payment is interest
    #[serde(rename = "loanInterest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loan_interest: Option<f64>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "payrollDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payroll_date: Option<chrono::naive::NaiveDate>,
    /// Indicates this buy was made using prior year's contribution
    #[serde(rename = "priorYearContrib")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_year_contrib: Option<bool>,
    /// Federal tax withholding
    #[serde(rename = "withholding")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withholding: Option<f64>,
    /// Tax-exempt transaction
    #[serde(rename = "taxExempt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_exempt: Option<bool>,
    /// For sales
    #[serde(rename = "gain")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain: Option<f64>,
    /// State tax withholding
    #[serde(rename = "stateWithholding")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_withholding: Option<f64>,
    /// Indicates amount withheld due to a penalty
    #[serde(rename = "penalty")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalty: Option<f64>,
    /// Running balance of the position
    #[serde(rename = "runningBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub running_balance: Option<f64>,
    /// Price per commonly-quoted unit. Does not include markup/markdown, unitprice. Share price for stocks, mutual funds, and others. Percentage of par for bonds. Per share (not contract) for options
    #[serde(rename = "unitPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price: Option<f64>,
    /// For security-based actions other than stock splits, quantity. Shares for stocks, mutual funds, and others. Face value for bonds. Contracts for options
    #[serde(rename = "units")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub units: Option<f64>,
    /// SHARES, CURRENCY
    #[serde(rename = "unitType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_type: Option<models::UnitType>,
    /// Reason for this transaction; CALL (the debt was called), SELL (the debt was sold), MATURITY (the debt reached maturity)
    #[serde(rename = "transactionReason")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_reason: Option<models::TransactionReason>,
    /// Accrued interest
    #[serde(rename = "accruedInterest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accrued_interest: Option<f64>,
    /// Transfer direction
    #[serde(rename = "transferAction")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_action: Option<models::TransferDirection>,
    /// LONG, SHORT
    #[serde(rename = "positionType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position_type: Option<models::PositionType>,
    /// Full precision unit number, unlimited digits after decimal point
    #[serde(rename = "digitalUnits")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digital_units: Option<String>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "settlementTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settlement_timestamp: Option<chrono::DateTime<chrono::Utc>>,
}
impl InvestmentTransaction {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> InvestmentTransaction {
        InvestmentTransaction {
            account_id: None,
            transaction_id: None,
            posted_timestamp: None,
            transaction_timestamp: None,
            description: None,
            transaction_payee: None,
            debit_credit_memo: None,
            status: None,
            amount: None,
            reward: None,
            fi_attributes: None,
            links: None,
            account_category,
            reference_transaction_id: None,
            card_number_display: None,
            memo: None,
            category: None,
            sub_category: None,
            reference: None,
            foreign_amount: None,
            foreign_currency: None,
            image_ids: None,
            line_item: None,
            transaction_type: None,
            shares: None,
            face_value: None,
            price: None,
            security_id: None,
            security_id_type: None,
            security_type: None,
            symbol: None,
            markup: None,
            commission: None,
            taxes: None,
            fees: None,
            load: None,
            inv401k_source: None,
            confirmation_number: None,
            fractional_cash: None,
            income_type: None,
            old_units: None,
            split_ratio_numerator: None,
            split_ratio_denominator: None,
            new_units: None,
            sub_account_sec: None,
            sub_account_fund: None,
            loan_id: None,
            loan_principal: None,
            loan_interest: None,
            payroll_date: None,
            prior_year_contrib: None,
            withholding: None,
            tax_exempt: None,
            gain: None,
            state_withholding: None,
            penalty: None,
            running_balance: None,
            unit_price: None,
            units: None,
            unit_type: None,
            transaction_reason: None,
            accrued_interest: None,
            transfer_action: None,
            position_type: None,
            digital_units: None,
            settlement_timestamp: None,
        }
    }
}
/// Converts the InvestmentTransaction value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for InvestmentTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            self.transaction_id.as_ref().map(|transaction_id| {
                ["transactionId".to_string(), transaction_id.to_string()].join(",")
            }),
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            self.reference_transaction_id
                .as_ref()
                .map(|reference_transaction_id| {
                    [
                        "referenceTransactionId".to_string(),
                        reference_transaction_id.to_string(),
                    ]
                    .join(",")
                }),
            self.card_number_display
                .as_ref()
                .map(|card_number_display| {
                    [
                        "cardNumberDisplay".to_string(),
                        card_number_display.to_string(),
                    ]
                    .join(",")
                }),
            self.memo
                .as_ref()
                .map(|memo| ["memo".to_string(), memo.to_string()].join(",")),
            self.category
                .as_ref()
                .map(|category| ["category".to_string(), category.to_string()].join(",")),
            self.sub_category.as_ref().map(|sub_category| {
                ["subCategory".to_string(), sub_category.to_string()].join(",")
            }),
            self.reference
                .as_ref()
                .map(|reference| ["reference".to_string(), reference.to_string()].join(",")),
            self.foreign_amount.as_ref().map(|foreign_amount| {
                ["foreignAmount".to_string(), foreign_amount.to_string()].join(",")
            }),
            self.image_ids.as_ref().map(|image_ids| {
                [
                    "imageIds".to_string(),
                    image_ids
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                ]
                .join(",")
            }),
            self.shares
                .as_ref()
                .map(|shares| ["shares".to_string(), shares.to_string()].join(",")),
            self.face_value
                .as_ref()
                .map(|face_value| ["faceValue".to_string(), face_value.to_string()].join(",")),
            self.price
                .as_ref()
                .map(|price| ["price".to_string(), price.to_string()].join(",")),
            self.security_id
                .as_ref()
                .map(|security_id| ["securityId".to_string(), security_id.to_string()].join(",")),
            self.symbol
                .as_ref()
                .map(|symbol| ["symbol".to_string(), symbol.to_string()].join(",")),
            self.markup
                .as_ref()
                .map(|markup| ["markup".to_string(), markup.to_string()].join(",")),
            self.commission
                .as_ref()
                .map(|commission| ["commission".to_string(), commission.to_string()].join(",")),
            self.taxes
                .as_ref()
                .map(|taxes| ["taxes".to_string(), taxes.to_string()].join(",")),
            self.fees
                .as_ref()
                .map(|fees| ["fees".to_string(), fees.to_string()].join(",")),
            self.load
                .as_ref()
                .map(|load| ["load".to_string(), load.to_string()].join(",")),
            self.confirmation_number
                .as_ref()
                .map(|confirmation_number| {
                    [
                        "confirmationNumber".to_string(),
                        confirmation_number.to_string(),
                    ]
                    .join(",")
                }),
            self.fractional_cash.as_ref().map(|fractional_cash| {
                ["fractionalCash".to_string(), fractional_cash.to_string()].join(",")
            }),
            self.old_units
                .as_ref()
                .map(|old_units| ["oldUnits".to_string(), old_units.to_string()].join(",")),
            self.split_ratio_numerator
                .as_ref()
                .map(|split_ratio_numerator| {
                    [
                        "splitRatioNumerator".to_string(),
                        split_ratio_numerator.to_string(),
                    ]
                    .join(",")
                }),
            self.split_ratio_denominator
                .as_ref()
                .map(|split_ratio_denominator| {
                    [
                        "splitRatioDenominator".to_string(),
                        split_ratio_denominator.to_string(),
                    ]
                    .join(",")
                }),
            self.new_units
                .as_ref()
                .map(|new_units| ["newUnits".to_string(), new_units.to_string()].join(",")),
            self.loan_id
                .as_ref()
                .map(|loan_id| ["loanId".to_string(), loan_id.to_string()].join(",")),
            self.loan_principal.as_ref().map(|loan_principal| {
                ["loanPrincipal".to_string(), loan_principal.to_string()].join(",")
            }),
            self.loan_interest.as_ref().map(|loan_interest| {
                ["loanInterest".to_string(), loan_interest.to_string()].join(",")
            }),
            self.prior_year_contrib.as_ref().map(|prior_year_contrib| {
                [
                    "priorYearContrib".to_string(),
                    prior_year_contrib.to_string(),
                ]
                .join(",")
            }),
            self.withholding
                .as_ref()
                .map(|withholding| ["withholding".to_string(), withholding.to_string()].join(",")),
            self.tax_exempt
                .as_ref()
                .map(|tax_exempt| ["taxExempt".to_string(), tax_exempt.to_string()].join(",")),
            self.gain
                .as_ref()
                .map(|gain| ["gain".to_string(), gain.to_string()].join(",")),
            self.state_withholding.as_ref().map(|state_withholding| {
                [
                    "stateWithholding".to_string(),
                    state_withholding.to_string(),
                ]
                .join(",")
            }),
            self.penalty
                .as_ref()
                .map(|penalty| ["penalty".to_string(), penalty.to_string()].join(",")),
            self.running_balance.as_ref().map(|running_balance| {
                ["runningBalance".to_string(), running_balance.to_string()].join(",")
            }),
            self.unit_price
                .as_ref()
                .map(|unit_price| ["unitPrice".to_string(), unit_price.to_string()].join(",")),
            self.units
                .as_ref()
                .map(|units| ["units".to_string(), units.to_string()].join(",")),
            self.accrued_interest.as_ref().map(|accrued_interest| {
                ["accruedInterest".to_string(), accrued_interest.to_string()].join(",")
            }),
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
/// Converts Query Parameters representation (style=form, explode=false) to a InvestmentTransaction value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for InvestmentTransaction {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_id: Vec<String>,
            pub transaction_id: Vec<String>,
            pub posted_timestamp: Vec<chrono::DateTime<chrono::Utc>>,
            pub transaction_timestamp: Vec<chrono::DateTime<chrono::Utc>>,
            pub description: Vec<String>,
            pub transaction_payee: Vec<models::TransactionPayee>,
            pub debit_credit_memo: Vec<models::DebitCreditMemo>,
            pub status: Vec<models::TransactionStatus>,
            pub amount: Vec<f64>,
            pub reward: Vec<models::TransactionReward>,
            pub fi_attributes: Vec<Vec<models::FiAttribute>>,
            pub links: Vec<Vec<models::HateoasLink>>,
            pub account_category: Vec<crate::types::Object>,
            pub reference_transaction_id: Vec<String>,
            pub card_number_display: Vec<String>,
            pub memo: Vec<String>,
            pub category: Vec<String>,
            pub sub_category: Vec<String>,
            pub reference: Vec<String>,
            pub foreign_amount: Vec<f64>,
            pub foreign_currency: Vec<models::Iso4217CurrencyCode>,
            pub image_ids: Vec<Vec<String>>,
            pub line_item: Vec<Vec<models::LineItem>>,
            pub transaction_type: Vec<models::InvestmentTransactionType>,
            pub shares: Vec<f64>,
            pub face_value: Vec<f64>,
            pub price: Vec<f64>,
            pub security_id: Vec<String>,
            pub security_id_type: Vec<models::SecurityIdType>,
            pub security_type: Vec<models::SecurityType>,
            pub symbol: Vec<String>,
            pub markup: Vec<f64>,
            pub commission: Vec<f64>,
            pub taxes: Vec<f64>,
            pub fees: Vec<f64>,
            pub load: Vec<f64>,
            pub inv401k_source: Vec<models::Inv401kSourceType>,
            pub confirmation_number: Vec<String>,
            pub fractional_cash: Vec<f64>,
            pub income_type: Vec<models::IncomeType>,
            pub old_units: Vec<f64>,
            pub split_ratio_numerator: Vec<f64>,
            pub split_ratio_denominator: Vec<f64>,
            pub new_units: Vec<f64>,
            pub sub_account_sec: Vec<models::SubAccountType>,
            pub sub_account_fund: Vec<models::SubAccountType>,
            pub loan_id: Vec<String>,
            pub loan_principal: Vec<f64>,
            pub loan_interest: Vec<f64>,
            pub payroll_date: Vec<chrono::naive::NaiveDate>,
            pub prior_year_contrib: Vec<bool>,
            pub withholding: Vec<f64>,
            pub tax_exempt: Vec<bool>,
            pub gain: Vec<f64>,
            pub state_withholding: Vec<f64>,
            pub penalty: Vec<f64>,
            pub running_balance: Vec<f64>,
            pub unit_price: Vec<f64>,
            pub units: Vec<f64>,
            pub unit_type: Vec<models::UnitType>,
            pub transaction_reason: Vec<models::TransactionReason>,
            pub accrued_interest: Vec<f64>,
            pub transfer_action: Vec<models::TransferDirection>,
            pub position_type: Vec<models::PositionType>,
            pub digital_units: Vec<String>,
            pub settlement_timestamp: Vec<chrono::DateTime<chrono::Utc>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing InvestmentTransaction".to_string(),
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
                    "transactionId" => intermediate_rep.transaction_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "postedTimestamp" => intermediate_rep.posted_timestamp.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionTimestamp" => intermediate_rep.transaction_timestamp.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionPayee" => intermediate_rep.transaction_payee.push(
                        <models::TransactionPayee as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "debitCreditMemo" => intermediate_rep.debit_credit_memo.push(
                        <models::DebitCreditMemo as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "status" => intermediate_rep.status.push(
                        <models::TransactionStatus as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "reward" => intermediate_rep.reward.push(
                        <models::TransactionReward as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in InvestmentTransaction"
                                .to_string(),
                        );
                    }
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in InvestmentTransaction"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "referenceTransactionId" => intermediate_rep.reference_transaction_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cardNumberDisplay" => intermediate_rep.card_number_display.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "memo" => intermediate_rep.memo.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "category" => intermediate_rep.category.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "subCategory" => intermediate_rep.sub_category.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "reference" => intermediate_rep.reference.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "foreignAmount" => intermediate_rep.foreign_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "foreignCurrency" => intermediate_rep.foreign_currency.push(
                        <models::Iso4217CurrencyCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "imageIds" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in InvestmentTransaction"
                                .to_string(),
                        );
                    }
                    "lineItem" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in InvestmentTransaction"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "transactionType" => intermediate_rep.transaction_type.push(
                        <models::InvestmentTransactionType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "shares" => intermediate_rep.shares.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "faceValue" => intermediate_rep.face_value.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "price" => intermediate_rep.price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "securityId" => intermediate_rep.security_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "securityIdType" => intermediate_rep.security_id_type.push(
                        <models::SecurityIdType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "securityType" => intermediate_rep.security_type.push(
                        <models::SecurityType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "symbol" => intermediate_rep.symbol.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "markup" => intermediate_rep.markup.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "commission" => intermediate_rep.commission.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "taxes" => intermediate_rep.taxes.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "fees" => intermediate_rep.fees.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "load" => intermediate_rep.load.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "inv401kSource" => intermediate_rep.inv401k_source.push(
                        <models::Inv401kSourceType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "confirmationNumber" => intermediate_rep.confirmation_number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "fractionalCash" => intermediate_rep.fractional_cash.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "incomeType" => intermediate_rep.income_type.push(
                        <models::IncomeType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "oldUnits" => intermediate_rep.old_units.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "splitRatioNumerator" => intermediate_rep.split_ratio_numerator.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "splitRatioDenominator" => intermediate_rep.split_ratio_denominator.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "newUnits" => intermediate_rep.new_units.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "subAccountSec" => intermediate_rep.sub_account_sec.push(
                        <models::SubAccountType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "subAccountFund" => intermediate_rep.sub_account_fund.push(
                        <models::SubAccountType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanId" => intermediate_rep.loan_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanPrincipal" => intermediate_rep.loan_principal.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "loanInterest" => intermediate_rep.loan_interest.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "payrollDate" => intermediate_rep.payroll_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "priorYearContrib" => intermediate_rep.prior_year_contrib.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "withholding" => intermediate_rep.withholding.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "taxExempt" => intermediate_rep.tax_exempt.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "gain" => intermediate_rep.gain.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "stateWithholding" => intermediate_rep.state_withholding.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "penalty" => intermediate_rep.penalty.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "runningBalance" => intermediate_rep.running_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unitPrice" => intermediate_rep.unit_price.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "units" => intermediate_rep.units.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "unitType" => intermediate_rep.unit_type.push(
                        <models::UnitType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionReason" => intermediate_rep.transaction_reason.push(
                        <models::TransactionReason as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accruedInterest" => intermediate_rep.accrued_interest.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferAction" => intermediate_rep.transfer_action.push(
                        <models::TransferDirection as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "positionType" => intermediate_rep.position_type.push(
                        <models::PositionType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "digitalUnits" => intermediate_rep.digital_units.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "settlementTimestamp" => intermediate_rep.settlement_timestamp.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing InvestmentTransaction".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(InvestmentTransaction {
            account_id: intermediate_rep.account_id.into_iter().next(),
            transaction_id: intermediate_rep.transaction_id.into_iter().next(),
            posted_timestamp: intermediate_rep.posted_timestamp.into_iter().next(),
            transaction_timestamp: intermediate_rep.transaction_timestamp.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            transaction_payee: intermediate_rep.transaction_payee.into_iter().next(),
            debit_credit_memo: intermediate_rep.debit_credit_memo.into_iter().next(),
            status: intermediate_rep.status.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            reward: intermediate_rep.reward.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in InvestmentTransaction".to_string())?,
            reference_transaction_id: intermediate_rep.reference_transaction_id.into_iter().next(),
            card_number_display: intermediate_rep.card_number_display.into_iter().next(),
            memo: intermediate_rep.memo.into_iter().next(),
            category: intermediate_rep.category.into_iter().next(),
            sub_category: intermediate_rep.sub_category.into_iter().next(),
            reference: intermediate_rep.reference.into_iter().next(),
            foreign_amount: intermediate_rep.foreign_amount.into_iter().next(),
            foreign_currency: intermediate_rep.foreign_currency.into_iter().next(),
            image_ids: intermediate_rep.image_ids.into_iter().next(),
            line_item: intermediate_rep.line_item.into_iter().next(),
            transaction_type: intermediate_rep.transaction_type.into_iter().next(),
            shares: intermediate_rep.shares.into_iter().next(),
            face_value: intermediate_rep.face_value.into_iter().next(),
            price: intermediate_rep.price.into_iter().next(),
            security_id: intermediate_rep.security_id.into_iter().next(),
            security_id_type: intermediate_rep.security_id_type.into_iter().next(),
            security_type: intermediate_rep.security_type.into_iter().next(),
            symbol: intermediate_rep.symbol.into_iter().next(),
            markup: intermediate_rep.markup.into_iter().next(),
            commission: intermediate_rep.commission.into_iter().next(),
            taxes: intermediate_rep.taxes.into_iter().next(),
            fees: intermediate_rep.fees.into_iter().next(),
            load: intermediate_rep.load.into_iter().next(),
            inv401k_source: intermediate_rep.inv401k_source.into_iter().next(),
            confirmation_number: intermediate_rep.confirmation_number.into_iter().next(),
            fractional_cash: intermediate_rep.fractional_cash.into_iter().next(),
            income_type: intermediate_rep.income_type.into_iter().next(),
            old_units: intermediate_rep.old_units.into_iter().next(),
            split_ratio_numerator: intermediate_rep.split_ratio_numerator.into_iter().next(),
            split_ratio_denominator: intermediate_rep.split_ratio_denominator.into_iter().next(),
            new_units: intermediate_rep.new_units.into_iter().next(),
            sub_account_sec: intermediate_rep.sub_account_sec.into_iter().next(),
            sub_account_fund: intermediate_rep.sub_account_fund.into_iter().next(),
            loan_id: intermediate_rep.loan_id.into_iter().next(),
            loan_principal: intermediate_rep.loan_principal.into_iter().next(),
            loan_interest: intermediate_rep.loan_interest.into_iter().next(),
            payroll_date: intermediate_rep.payroll_date.into_iter().next(),
            prior_year_contrib: intermediate_rep.prior_year_contrib.into_iter().next(),
            withholding: intermediate_rep.withholding.into_iter().next(),
            tax_exempt: intermediate_rep.tax_exempt.into_iter().next(),
            gain: intermediate_rep.gain.into_iter().next(),
            state_withholding: intermediate_rep.state_withholding.into_iter().next(),
            penalty: intermediate_rep.penalty.into_iter().next(),
            running_balance: intermediate_rep.running_balance.into_iter().next(),
            unit_price: intermediate_rep.unit_price.into_iter().next(),
            units: intermediate_rep.units.into_iter().next(),
            unit_type: intermediate_rep.unit_type.into_iter().next(),
            transaction_reason: intermediate_rep.transaction_reason.into_iter().next(),
            accrued_interest: intermediate_rep.accrued_interest.into_iter().next(),
            transfer_action: intermediate_rep.transfer_action.into_iter().next(),
            position_type: intermediate_rep.position_type.into_iter().next(),
            digital_units: intermediate_rep.digital_units.into_iter().next(),
            settlement_timestamp: intermediate_rep.settlement_timestamp.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<InvestmentTransaction>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<InvestmentTransaction>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for InvestmentTransaction - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<InvestmentTransaction> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <InvestmentTransaction as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into InvestmentTransaction - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The type of an investment transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum InvestmentTransactionType {
    #[serde(rename = "ADJUSTMENT")]
    Adjustment,
    #[serde(rename = "AIRDROP")]
    Airdrop,
    #[serde(rename = "ATM")]
    Atm,
    #[serde(rename = "CASH")]
    Cash,
    #[serde(rename = "CHECK")]
    Check,
    #[serde(rename = "CLOSURE")]
    Closure,
    #[serde(rename = "CLOSUREOPT")]
    Closureopt,
    #[serde(rename = "CONTRIBUTION")]
    Contribution,
    #[serde(rename = "DEP")]
    Dep,
    #[serde(rename = "DEPOSIT")]
    Deposit,
    #[serde(rename = "DIRECTDEBIT")]
    Directdebit,
    #[serde(rename = "DIRECTDEP")]
    Directdep,
    #[serde(rename = "DIV")]
    Div,
    #[serde(rename = "DIVIDEND")]
    Dividend,
    #[serde(rename = "DIVIDENDREINVEST")]
    Dividendreinvest,
    #[serde(rename = "EXPENSE")]
    Expense,
    #[serde(rename = "FEE")]
    Fee,
    #[serde(rename = "FORKED")]
    Forked,
    #[serde(rename = "INCOME")]
    Income,
    #[serde(rename = "INTEREST")]
    Interest,
    #[serde(rename = "INVEXPENSE")]
    Invexpense,
    #[serde(rename = "JRNLFUND")]
    Jrnlfund,
    #[serde(rename = "JRNLSEC")]
    Jrnlsec,
    #[serde(rename = "MARGININTEREST")]
    Margininterest,
    #[serde(rename = "MINED")]
    Mined,
    #[serde(rename = "OPTIONEXERCISE")]
    Optionexercise,
    #[serde(rename = "OPTIONEXPIRATION")]
    Optionexpiration,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "PAYMENT")]
    Payment,
    #[serde(rename = "POS")]
    Pos,
    #[serde(rename = "PURCHASED")]
    Purchased,
    #[serde(rename = "PURCHASEDTOCOVER")]
    Purchasedtocover,
    #[serde(rename = "PURCHASETOCLOSE")]
    Purchasetoclose,
    #[serde(rename = "PURCHASETOOPEN")]
    Purchasetoopen,
    #[serde(rename = "REINVESTOFINCOME")]
    Reinvestofincome,
    #[serde(rename = "REPEATPMT")]
    Repeatpmt,
    #[serde(rename = "RETURNOFCAPITAL")]
    Returnofcapital,
    #[serde(rename = "SOLD")]
    Sold,
    #[serde(rename = "SOLDTOCLOSE")]
    Soldtoclose,
    #[serde(rename = "SOLDTOOPEN")]
    Soldtoopen,
    #[serde(rename = "SPLIT")]
    Split,
    #[serde(rename = "SRVCHG")]
    Srvchg,
    #[serde(rename = "STAKED")]
    Staked,
    #[serde(rename = "TRANSFER")]
    Transfer,
    #[serde(rename = "WITHDRAWAL")]
    Withdrawal,
    #[serde(rename = "XFER")]
    Xfer,
}
impl validator::Validate for InvestmentTransactionType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for InvestmentTransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            InvestmentTransactionType::Adjustment => write!(f, "ADJUSTMENT"),
            InvestmentTransactionType::Airdrop => write!(f, "AIRDROP"),
            InvestmentTransactionType::Atm => write!(f, "ATM"),
            InvestmentTransactionType::Cash => write!(f, "CASH"),
            InvestmentTransactionType::Check => write!(f, "CHECK"),
            InvestmentTransactionType::Closure => write!(f, "CLOSURE"),
            InvestmentTransactionType::Closureopt => write!(f, "CLOSUREOPT"),
            InvestmentTransactionType::Contribution => write!(f, "CONTRIBUTION"),
            InvestmentTransactionType::Dep => write!(f, "DEP"),
            InvestmentTransactionType::Deposit => write!(f, "DEPOSIT"),
            InvestmentTransactionType::Directdebit => write!(f, "DIRECTDEBIT"),
            InvestmentTransactionType::Directdep => write!(f, "DIRECTDEP"),
            InvestmentTransactionType::Div => write!(f, "DIV"),
            InvestmentTransactionType::Dividend => write!(f, "DIVIDEND"),
            InvestmentTransactionType::Dividendreinvest => write!(f, "DIVIDENDREINVEST"),
            InvestmentTransactionType::Expense => write!(f, "EXPENSE"),
            InvestmentTransactionType::Fee => write!(f, "FEE"),
            InvestmentTransactionType::Forked => write!(f, "FORKED"),
            InvestmentTransactionType::Income => write!(f, "INCOME"),
            InvestmentTransactionType::Interest => write!(f, "INTEREST"),
            InvestmentTransactionType::Invexpense => write!(f, "INVEXPENSE"),
            InvestmentTransactionType::Jrnlfund => write!(f, "JRNLFUND"),
            InvestmentTransactionType::Jrnlsec => write!(f, "JRNLSEC"),
            InvestmentTransactionType::Margininterest => write!(f, "MARGININTEREST"),
            InvestmentTransactionType::Mined => write!(f, "MINED"),
            InvestmentTransactionType::Optionexercise => write!(f, "OPTIONEXERCISE"),
            InvestmentTransactionType::Optionexpiration => write!(f, "OPTIONEXPIRATION"),
            InvestmentTransactionType::Other => write!(f, "OTHER"),
            InvestmentTransactionType::Payment => write!(f, "PAYMENT"),
            InvestmentTransactionType::Pos => write!(f, "POS"),
            InvestmentTransactionType::Purchased => write!(f, "PURCHASED"),
            InvestmentTransactionType::Purchasedtocover => write!(f, "PURCHASEDTOCOVER"),
            InvestmentTransactionType::Purchasetoclose => write!(f, "PURCHASETOCLOSE"),
            InvestmentTransactionType::Purchasetoopen => write!(f, "PURCHASETOOPEN"),
            InvestmentTransactionType::Reinvestofincome => write!(f, "REINVESTOFINCOME"),
            InvestmentTransactionType::Repeatpmt => write!(f, "REPEATPMT"),
            InvestmentTransactionType::Returnofcapital => write!(f, "RETURNOFCAPITAL"),
            InvestmentTransactionType::Sold => write!(f, "SOLD"),
            InvestmentTransactionType::Soldtoclose => write!(f, "SOLDTOCLOSE"),
            InvestmentTransactionType::Soldtoopen => write!(f, "SOLDTOOPEN"),
            InvestmentTransactionType::Split => write!(f, "SPLIT"),
            InvestmentTransactionType::Srvchg => write!(f, "SRVCHG"),
            InvestmentTransactionType::Staked => write!(f, "STAKED"),
            InvestmentTransactionType::Transfer => write!(f, "TRANSFER"),
            InvestmentTransactionType::Withdrawal => write!(f, "WITHDRAWAL"),
            InvestmentTransactionType::Xfer => write!(f, "XFER"),
        }
    }
}
impl std::str::FromStr for InvestmentTransactionType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ADJUSTMENT" => std::result::Result::Ok(InvestmentTransactionType::Adjustment),
            "AIRDROP" => std::result::Result::Ok(InvestmentTransactionType::Airdrop),
            "ATM" => std::result::Result::Ok(InvestmentTransactionType::Atm),
            "CASH" => std::result::Result::Ok(InvestmentTransactionType::Cash),
            "CHECK" => std::result::Result::Ok(InvestmentTransactionType::Check),
            "CLOSURE" => std::result::Result::Ok(InvestmentTransactionType::Closure),
            "CLOSUREOPT" => std::result::Result::Ok(InvestmentTransactionType::Closureopt),
            "CONTRIBUTION" => std::result::Result::Ok(InvestmentTransactionType::Contribution),
            "DEP" => std::result::Result::Ok(InvestmentTransactionType::Dep),
            "DEPOSIT" => std::result::Result::Ok(InvestmentTransactionType::Deposit),
            "DIRECTDEBIT" => std::result::Result::Ok(InvestmentTransactionType::Directdebit),
            "DIRECTDEP" => std::result::Result::Ok(InvestmentTransactionType::Directdep),
            "DIV" => std::result::Result::Ok(InvestmentTransactionType::Div),
            "DIVIDEND" => std::result::Result::Ok(InvestmentTransactionType::Dividend),
            "DIVIDENDREINVEST" => {
                std::result::Result::Ok(InvestmentTransactionType::Dividendreinvest)
            }
            "EXPENSE" => std::result::Result::Ok(InvestmentTransactionType::Expense),
            "FEE" => std::result::Result::Ok(InvestmentTransactionType::Fee),
            "FORKED" => std::result::Result::Ok(InvestmentTransactionType::Forked),
            "INCOME" => std::result::Result::Ok(InvestmentTransactionType::Income),
            "INTEREST" => std::result::Result::Ok(InvestmentTransactionType::Interest),
            "INVEXPENSE" => std::result::Result::Ok(InvestmentTransactionType::Invexpense),
            "JRNLFUND" => std::result::Result::Ok(InvestmentTransactionType::Jrnlfund),
            "JRNLSEC" => std::result::Result::Ok(InvestmentTransactionType::Jrnlsec),
            "MARGININTEREST" => std::result::Result::Ok(InvestmentTransactionType::Margininterest),
            "MINED" => std::result::Result::Ok(InvestmentTransactionType::Mined),
            "OPTIONEXERCISE" => std::result::Result::Ok(InvestmentTransactionType::Optionexercise),
            "OPTIONEXPIRATION" => {
                std::result::Result::Ok(InvestmentTransactionType::Optionexpiration)
            }
            "OTHER" => std::result::Result::Ok(InvestmentTransactionType::Other),
            "PAYMENT" => std::result::Result::Ok(InvestmentTransactionType::Payment),
            "POS" => std::result::Result::Ok(InvestmentTransactionType::Pos),
            "PURCHASED" => std::result::Result::Ok(InvestmentTransactionType::Purchased),
            "PURCHASEDTOCOVER" => {
                std::result::Result::Ok(InvestmentTransactionType::Purchasedtocover)
            }
            "PURCHASETOCLOSE" => {
                std::result::Result::Ok(InvestmentTransactionType::Purchasetoclose)
            }
            "PURCHASETOOPEN" => std::result::Result::Ok(InvestmentTransactionType::Purchasetoopen),
            "REINVESTOFINCOME" => {
                std::result::Result::Ok(InvestmentTransactionType::Reinvestofincome)
            }
            "REPEATPMT" => std::result::Result::Ok(InvestmentTransactionType::Repeatpmt),
            "RETURNOFCAPITAL" => {
                std::result::Result::Ok(InvestmentTransactionType::Returnofcapital)
            }
            "SOLD" => std::result::Result::Ok(InvestmentTransactionType::Sold),
            "SOLDTOCLOSE" => std::result::Result::Ok(InvestmentTransactionType::Soldtoclose),
            "SOLDTOOPEN" => std::result::Result::Ok(InvestmentTransactionType::Soldtoopen),
            "SPLIT" => std::result::Result::Ok(InvestmentTransactionType::Split),
            "SRVCHG" => std::result::Result::Ok(InvestmentTransactionType::Srvchg),
            "STAKED" => std::result::Result::Ok(InvestmentTransactionType::Staked),
            "TRANSFER" => std::result::Result::Ok(InvestmentTransactionType::Transfer),
            "WITHDRAWAL" => std::result::Result::Ok(InvestmentTransactionType::Withdrawal),
            "XFER" => std::result::Result::Ok(InvestmentTransactionType::Xfer),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// ISO 3166-1 alpha-2 codes as of April 5, 2023, from officially assigned Country Codes on [ISO Online Browsing Platform](https://www.iso.org/obp/ui/). Change log is at [ISO 3166 Maintenance Agency](https://www.iso.org/fr/committee/48750.html?t=3V3rukDb61p05Wd6ojyTRvE0S3Yg_fZgUjrLjHWcd9-mDmTKHOGjbX3nEJ3SqHar&view=documents#section-isodocuments-top)
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum Iso3166CountryCode {
    #[serde(rename = "AD")]
    Ad,
    #[serde(rename = "AE")]
    Ae,
    #[serde(rename = "AF")]
    Af,
    #[serde(rename = "AG")]
    Ag,
    #[serde(rename = "AI")]
    Ai,
    #[serde(rename = "AL")]
    Al,
    #[serde(rename = "AM")]
    Am,
    #[serde(rename = "AO")]
    Ao,
    #[serde(rename = "AQ")]
    Aq,
    #[serde(rename = "AR")]
    Ar,
    #[serde(rename = "AS")]
    As,
    #[serde(rename = "AT")]
    At,
    #[serde(rename = "AU")]
    Au,
    #[serde(rename = "AW")]
    Aw,
    #[serde(rename = "AX")]
    Ax,
    #[serde(rename = "AZ")]
    Az,
    #[serde(rename = "BA")]
    Ba,
    #[serde(rename = "BB")]
    Bb,
    #[serde(rename = "BD")]
    Bd,
    #[serde(rename = "BE")]
    Be,
    #[serde(rename = "BF")]
    Bf,
    #[serde(rename = "BG")]
    Bg,
    #[serde(rename = "BH")]
    Bh,
    #[serde(rename = "BI")]
    Bi,
    #[serde(rename = "BJ")]
    Bj,
    #[serde(rename = "BL")]
    Bl,
    #[serde(rename = "BM")]
    Bm,
    #[serde(rename = "BN")]
    Bn,
    #[serde(rename = "BO")]
    Bo,
    #[serde(rename = "BQ")]
    Bq,
    #[serde(rename = "BR")]
    Br,
    #[serde(rename = "BS")]
    Bs,
    #[serde(rename = "BT")]
    Bt,
    #[serde(rename = "BV")]
    Bv,
    #[serde(rename = "BW")]
    Bw,
    #[serde(rename = "BY")]
    By,
    #[serde(rename = "BZ")]
    Bz,
    #[serde(rename = "CA")]
    Ca,
    #[serde(rename = "CC")]
    Cc,
    #[serde(rename = "CD")]
    Cd,
    #[serde(rename = "CF")]
    Cf,
    #[serde(rename = "CG")]
    Cg,
    #[serde(rename = "CH")]
    Ch,
    #[serde(rename = "CI")]
    Ci,
    #[serde(rename = "CK")]
    Ck,
    #[serde(rename = "CL")]
    Cl,
    #[serde(rename = "CM")]
    Cm,
    #[serde(rename = "CN")]
    Cn,
    #[serde(rename = "CO")]
    Co,
    #[serde(rename = "CR")]
    Cr,
    #[serde(rename = "CU")]
    Cu,
    #[serde(rename = "CV")]
    Cv,
    #[serde(rename = "CW")]
    Cw,
    #[serde(rename = "CX")]
    Cx,
    #[serde(rename = "CY")]
    Cy,
    #[serde(rename = "CZ")]
    Cz,
    #[serde(rename = "DE")]
    De,
    #[serde(rename = "DJ")]
    Dj,
    #[serde(rename = "DK")]
    Dk,
    #[serde(rename = "DM")]
    Dm,
    #[serde(rename = "DO")]
    Do,
    #[serde(rename = "DZ")]
    Dz,
    #[serde(rename = "EC")]
    Ec,
    #[serde(rename = "EE")]
    Ee,
    #[serde(rename = "EG")]
    Eg,
    #[serde(rename = "EH")]
    Eh,
    #[serde(rename = "ER")]
    Er,
    #[serde(rename = "ES")]
    Es,
    #[serde(rename = "ET")]
    Et,
    #[serde(rename = "FI")]
    Fi,
    #[serde(rename = "FJ")]
    Fj,
    #[serde(rename = "FK")]
    Fk,
    #[serde(rename = "FM")]
    Fm,
    #[serde(rename = "FO")]
    Fo,
    #[serde(rename = "FR")]
    Fr,
    #[serde(rename = "GA")]
    Ga,
    #[serde(rename = "GB")]
    Gb,
    #[serde(rename = "GD")]
    Gd,
    #[serde(rename = "GE")]
    Ge,
    #[serde(rename = "GF")]
    Gf,
    #[serde(rename = "GG")]
    Gg,
    #[serde(rename = "GH")]
    Gh,
    #[serde(rename = "GI")]
    Gi,
    #[serde(rename = "GL")]
    Gl,
    #[serde(rename = "GM")]
    Gm,
    #[serde(rename = "GN")]
    Gn,
    #[serde(rename = "GP")]
    Gp,
    #[serde(rename = "GQ")]
    Gq,
    #[serde(rename = "GR")]
    Gr,
    #[serde(rename = "GS")]
    Gs,
    #[serde(rename = "GT")]
    Gt,
    #[serde(rename = "GU")]
    Gu,
    #[serde(rename = "GW")]
    Gw,
    #[serde(rename = "GY")]
    Gy,
    #[serde(rename = "HK")]
    Hk,
    #[serde(rename = "HM")]
    Hm,
    #[serde(rename = "HN")]
    Hn,
    #[serde(rename = "HR")]
    Hr,
    #[serde(rename = "HT")]
    Ht,
    #[serde(rename = "HU")]
    Hu,
    #[serde(rename = "ID")]
    Id,
    #[serde(rename = "IE")]
    Ie,
    #[serde(rename = "IL")]
    Il,
    #[serde(rename = "IM")]
    Im,
    #[serde(rename = "IN")]
    In,
    #[serde(rename = "IO")]
    Io,
    #[serde(rename = "IQ")]
    Iq,
    #[serde(rename = "IR")]
    Ir,
    #[serde(rename = "IS")]
    Is,
    #[serde(rename = "IT")]
    It,
    #[serde(rename = "JE")]
    Je,
    #[serde(rename = "JM")]
    Jm,
    #[serde(rename = "JO")]
    Jo,
    #[serde(rename = "JP")]
    Jp,
    #[serde(rename = "KE")]
    Ke,
    #[serde(rename = "KG")]
    Kg,
    #[serde(rename = "KH")]
    Kh,
    #[serde(rename = "KI")]
    Ki,
    #[serde(rename = "KM")]
    Km,
    #[serde(rename = "KN")]
    Kn,
    #[serde(rename = "KP")]
    Kp,
    #[serde(rename = "KR")]
    Kr,
    #[serde(rename = "KW")]
    Kw,
    #[serde(rename = "KY")]
    Ky,
    #[serde(rename = "KZ")]
    Kz,
    #[serde(rename = "LA")]
    La,
    #[serde(rename = "LB")]
    Lb,
    #[serde(rename = "LC")]
    Lc,
    #[serde(rename = "LI")]
    Li,
    #[serde(rename = "LK")]
    Lk,
    #[serde(rename = "LR")]
    Lr,
    #[serde(rename = "LS")]
    Ls,
    #[serde(rename = "LT")]
    Lt,
    #[serde(rename = "LU")]
    Lu,
    #[serde(rename = "LV")]
    Lv,
    #[serde(rename = "LY")]
    Ly,
    #[serde(rename = "MA")]
    Ma,
    #[serde(rename = "MC")]
    Mc,
    #[serde(rename = "MD")]
    Md,
    #[serde(rename = "ME")]
    Me,
    #[serde(rename = "MF")]
    Mf,
    #[serde(rename = "MG")]
    Mg,
    #[serde(rename = "MH")]
    Mh,
    #[serde(rename = "MK")]
    Mk,
    #[serde(rename = "ML")]
    Ml,
    #[serde(rename = "MM")]
    Mm,
    #[serde(rename = "MN")]
    Mn,
    #[serde(rename = "MO")]
    Mo,
    #[serde(rename = "MP")]
    Mp,
    #[serde(rename = "MQ")]
    Mq,
    #[serde(rename = "MR")]
    Mr,
    #[serde(rename = "MS")]
    Ms,
    #[serde(rename = "MT")]
    Mt,
    #[serde(rename = "MU")]
    Mu,
    #[serde(rename = "MV")]
    Mv,
    #[serde(rename = "MW")]
    Mw,
    #[serde(rename = "MX")]
    Mx,
    #[serde(rename = "MY")]
    My,
    #[serde(rename = "MZ")]
    Mz,
    #[serde(rename = "NA")]
    Na,
    #[serde(rename = "NC")]
    Nc,
    #[serde(rename = "NE")]
    Ne,
    #[serde(rename = "NF")]
    Nf,
    #[serde(rename = "NG")]
    Ng,
    #[serde(rename = "NI")]
    Ni,
    #[serde(rename = "NL")]
    Nl,
    #[serde(rename = "NO")]
    No,
    #[serde(rename = "NP")]
    Np,
    #[serde(rename = "NR")]
    Nr,
    #[serde(rename = "NU")]
    Nu,
    #[serde(rename = "NZ")]
    Nz,
    #[serde(rename = "OM")]
    Om,
    #[serde(rename = "PA")]
    Pa,
    #[serde(rename = "PE")]
    Pe,
    #[serde(rename = "PF")]
    Pf,
    #[serde(rename = "PG")]
    Pg,
    #[serde(rename = "PH")]
    Ph,
    #[serde(rename = "PK")]
    Pk,
    #[serde(rename = "PL")]
    Pl,
    #[serde(rename = "PM")]
    Pm,
    #[serde(rename = "PN")]
    Pn,
    #[serde(rename = "PR")]
    Pr,
    #[serde(rename = "PS")]
    Ps,
    #[serde(rename = "PT")]
    Pt,
    #[serde(rename = "PW")]
    Pw,
    #[serde(rename = "PY")]
    Py,
    #[serde(rename = "QA")]
    Qa,
    #[serde(rename = "RE")]
    Re,
    #[serde(rename = "RO")]
    Ro,
    #[serde(rename = "RS")]
    Rs,
    #[serde(rename = "RU")]
    Ru,
    #[serde(rename = "RW")]
    Rw,
    #[serde(rename = "SA")]
    Sa,
    #[serde(rename = "SB")]
    Sb,
    #[serde(rename = "SC")]
    Sc,
    #[serde(rename = "SD")]
    Sd,
    #[serde(rename = "SE")]
    Se,
    #[serde(rename = "SG")]
    Sg,
    #[serde(rename = "SH")]
    Sh,
    #[serde(rename = "SI")]
    Si,
    #[serde(rename = "SJ")]
    Sj,
    #[serde(rename = "SK")]
    Sk,
    #[serde(rename = "SL")]
    Sl,
    #[serde(rename = "SM")]
    Sm,
    #[serde(rename = "SN")]
    Sn,
    #[serde(rename = "SO")]
    So,
    #[serde(rename = "SR")]
    Sr,
    #[serde(rename = "SS")]
    Ss,
    #[serde(rename = "ST")]
    St,
    #[serde(rename = "SV")]
    Sv,
    #[serde(rename = "SX")]
    Sx,
    #[serde(rename = "SY")]
    Sy,
    #[serde(rename = "SZ")]
    Sz,
    #[serde(rename = "TC")]
    Tc,
    #[serde(rename = "TD")]
    Td,
    #[serde(rename = "TF")]
    Tf,
    #[serde(rename = "TG")]
    Tg,
    #[serde(rename = "TH")]
    Th,
    #[serde(rename = "TJ")]
    Tj,
    #[serde(rename = "TK")]
    Tk,
    #[serde(rename = "TL")]
    Tl,
    #[serde(rename = "TM")]
    Tm,
    #[serde(rename = "TN")]
    Tn,
    #[serde(rename = "TO")]
    To,
    #[serde(rename = "TR")]
    Tr,
    #[serde(rename = "TT")]
    Tt,
    #[serde(rename = "TV")]
    Tv,
    #[serde(rename = "TW")]
    Tw,
    #[serde(rename = "TZ")]
    Tz,
    #[serde(rename = "UA")]
    Ua,
    #[serde(rename = "UG")]
    Ug,
    #[serde(rename = "UM")]
    Um,
    #[serde(rename = "US")]
    Us,
    #[serde(rename = "UY")]
    Uy,
    #[serde(rename = "UZ")]
    Uz,
    #[serde(rename = "VA")]
    Va,
    #[serde(rename = "VC")]
    Vc,
    #[serde(rename = "VE")]
    Ve,
    #[serde(rename = "VG")]
    Vg,
    #[serde(rename = "VI")]
    Vi,
    #[serde(rename = "VN")]
    Vn,
    #[serde(rename = "VU")]
    Vu,
    #[serde(rename = "WF")]
    Wf,
    #[serde(rename = "WS")]
    Ws,
    #[serde(rename = "YE")]
    Ye,
    #[serde(rename = "YT")]
    Yt,
    #[serde(rename = "ZA")]
    Za,
    #[serde(rename = "ZM")]
    Zm,
    #[serde(rename = "ZW")]
    Zw,
}
impl validator::Validate for Iso3166CountryCode {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
