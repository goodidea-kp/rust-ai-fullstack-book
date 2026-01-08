use super::*;
impl std::str::FromStr for CouponMatureFrequency {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "ANNUAL" => std::result::Result::Ok(CouponMatureFrequency::Annual),
            "MONTHLY" => std::result::Result::Ok(CouponMatureFrequency::Monthly),
            "OTHER" => std::result::Result::Ok(CouponMatureFrequency::Other),
            "QUARTERLY" => std::result::Result::Ok(CouponMatureFrequency::Quarterly),
            "SEMIANNUAL" => std::result::Result::Ok(CouponMatureFrequency::Semiannual),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Represents an international currency
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Currency {
    /// Currency rate between original and converted currency
    #[serde(rename = "currencyRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_rate: Option<f64>,
    /// ISO 4217 currency code
    #[serde(rename = "currencyCode")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<models::Iso4217CurrencyCode>,
    /// Original ISO 4217 currency code
    #[serde(rename = "originalCurrencyCode")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_currency_code: Option<models::Iso4217CurrencyCode>,
}
impl Currency {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Currency {
        Currency {
            currency_rate: None,
            currency_code: None,
            original_currency_code: None,
        }
    }
}
/// Converts the Currency value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Currency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![self.currency_rate.as_ref().map(|currency_rate| {
            ["currencyRate".to_string(), currency_rate.to_string()].join(",")
        })];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Currency value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Currency {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub currency_rate: Vec<f64>,
            pub currency_code: Vec<models::Iso4217CurrencyCode>,
            pub original_currency_code: Vec<models::Iso4217CurrencyCode>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Currency".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "currencyRate" => intermediate_rep.currency_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currencyCode" => intermediate_rep.currency_code.push(
                        <models::Iso4217CurrencyCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "originalCurrencyCode" => intermediate_rep.original_currency_code.push(
                        <models::Iso4217CurrencyCode as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Currency".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Currency {
            currency_rate: intermediate_rep.currency_rate.into_iter().next(),
            currency_code: intermediate_rep.currency_code.into_iter().next(),
            original_currency_code: intermediate_rep.original_currency_code.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Currency>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Currency>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Currency - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Currency> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Currency as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Currency - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Represents a customer
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Customer {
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
    /// Value for a unique identifier
    #[serde(rename = "customerId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    /// Type of entity. One of BUSINESS or CONSUMER
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::BusinessOrConsumer>,
    /// The customer's name
    #[serde(rename = "name")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<models::CustomerName>,
    /// The business customer information, only used if 'type' is 'BUSINESS'.
    #[serde(rename = "businessCustomer")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_customer: Option<models::BusinessCustomer>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "customerStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_start_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "lastActivityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity_date: Option<chrono::naive::NaiveDate>,
    /// List of accounts related to this customer
    #[serde(rename = "accounts")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<models::CustomerToAccountRelationship>>,
}
impl Customer {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Customer {
        Customer {
            emails: None,
            addresses: None,
            telephones: None,
            date_of_birth: None,
            tax_id: None,
            tax_id_country: None,
            government_id: None,
            customer_id: None,
            r_type: None,
            name: None,
            business_customer: None,
            customer_start_date: None,
            last_activity_date: None,
            accounts: None,
        }
    }
}
/// Converts the Customer value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Customer {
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
            self.customer_id
                .as_ref()
                .map(|customer_id| ["customerId".to_string(), customer_id.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Customer value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Customer {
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
            pub customer_id: Vec<String>,
            pub r_type: Vec<models::BusinessOrConsumer>,
            pub name: Vec<models::CustomerName>,
            pub business_customer: Vec<models::BusinessCustomer>,
            pub customer_start_date: Vec<chrono::naive::NaiveDate>,
            pub last_activity_date: Vec<chrono::naive::NaiveDate>,
            pub accounts: Vec<Vec<models::CustomerToAccountRelationship>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Customer".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    "emails" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Customer"
                                .to_string(),
                        );
                    }
                    "addresses" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Customer"
                                .to_string(),
                        );
                    }
                    "telephones" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Customer"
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
                    #[allow(clippy::redundant_clone)]
                    "customerId" => intermediate_rep.customer_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::BusinessOrConsumer as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "name" => intermediate_rep.name.push(
                        <models::CustomerName as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "businessCustomer" => intermediate_rep.business_customer.push(
                        <models::BusinessCustomer as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "customerStartDate" => intermediate_rep.customer_start_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastActivityDate" => intermediate_rep.last_activity_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "accounts" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Customer"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Customer".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Customer {
            emails: intermediate_rep.emails.into_iter().next(),
            addresses: intermediate_rep.addresses.into_iter().next(),
            telephones: intermediate_rep.telephones.into_iter().next(),
            date_of_birth: intermediate_rep.date_of_birth.into_iter().next(),
            tax_id: intermediate_rep.tax_id.into_iter().next(),
            tax_id_country: intermediate_rep.tax_id_country.into_iter().next(),
            government_id: intermediate_rep.government_id.into_iter().next(),
            customer_id: intermediate_rep.customer_id.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            name: intermediate_rep.name.into_iter().next(),
            business_customer: intermediate_rep.business_customer.into_iter().next(),
            customer_start_date: intermediate_rep.customer_start_date.into_iter().next(),
            last_activity_date: intermediate_rep.last_activity_date.into_iter().next(),
            accounts: intermediate_rep.accounts.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Customer>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Customer>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Customer - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Customer> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Customer as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Customer - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The name of an individual in their role as a customer. Japanese participants should send 'Kana' values in name fields using the character set defined by Zengin (Japanese Banks' Payment Clearing Network)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct CustomerName {
    /// First name
    #[serde(rename = "first")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Middle initial
    #[serde(rename = "middle")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub middle: Option<String>,
    /// Last name
    #[serde(rename = "last")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Generational or academic suffix
    #[serde(rename = "suffix")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    /// Name prefix, e.g. Mr.
    #[serde(rename = "prefix")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Company name
    #[serde(rename = "company")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
}
impl CustomerName {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> CustomerName {
        CustomerName {
            first: None,
            middle: None,
            last: None,
            suffix: None,
            prefix: None,
            company: None,
        }
    }
}
/// Converts the CustomerName value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for CustomerName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.first
                .as_ref()
                .map(|first| ["first".to_string(), first.to_string()].join(",")),
            self.middle
                .as_ref()
                .map(|middle| ["middle".to_string(), middle.to_string()].join(",")),
            self.last
                .as_ref()
                .map(|last| ["last".to_string(), last.to_string()].join(",")),
            self.suffix
                .as_ref()
                .map(|suffix| ["suffix".to_string(), suffix.to_string()].join(",")),
            self.prefix
                .as_ref()
                .map(|prefix| ["prefix".to_string(), prefix.to_string()].join(",")),
            self.company
                .as_ref()
                .map(|company| ["company".to_string(), company.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a CustomerName value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for CustomerName {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub first: Vec<String>,
            pub middle: Vec<String>,
            pub last: Vec<String>,
            pub suffix: Vec<String>,
            pub prefix: Vec<String>,
            pub company: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing CustomerName".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "first" => intermediate_rep.first.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "middle" => intermediate_rep.middle.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "last" => intermediate_rep.last.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "suffix" => intermediate_rep.suffix.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "prefix" => intermediate_rep.prefix.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "company" => intermediate_rep.company.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing CustomerName".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(CustomerName {
            first: intermediate_rep.first.into_iter().next(),
            middle: intermediate_rep.middle.into_iter().next(),
            last: intermediate_rep.last.into_iter().next(),
            suffix: intermediate_rep.suffix.into_iter().next(),
            prefix: intermediate_rep.prefix.into_iter().next(),
            company: intermediate_rep.company.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<CustomerName>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<CustomerName>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for CustomerName - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<CustomerName> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <CustomerName as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into CustomerName - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Describes an account related to a customer
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct CustomerToAccountRelationship {
    /// Value for a unique identifier
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Links relative to this containing entity
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink>>,
    /// Type of relationship to the account
    #[serde(rename = "relationship")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship: Option<models::AccountHolderRelationship>,
}
impl CustomerToAccountRelationship {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> CustomerToAccountRelationship {
        CustomerToAccountRelationship {
            account_id: None,
            links: None,
            relationship: None,
        }
    }
}
/// Converts the CustomerToAccountRelationship value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for CustomerToAccountRelationship {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a CustomerToAccountRelationship value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for CustomerToAccountRelationship {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_id: Vec<String>,
            pub links: Vec<Vec<models::HateoasLink>>,
            pub relationship: Vec<models::AccountHolderRelationship>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing CustomerToAccountRelationship".to_string(),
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
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in CustomerToAccountRelationship"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "relationship" => intermediate_rep.relationship.push(
                        <models::AccountHolderRelationship as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing CustomerToAccountRelationship"
                                .to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(CustomerToAccountRelationship {
            account_id: intermediate_rep.account_id.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            relationship: intermediate_rep.relationship.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<CustomerToAccountRelationship>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<CustomerToAccountRelationship>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for CustomerToAccountRelationship - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<CustomerToAccountRelationship> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <CustomerToAccountRelationship as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into CustomerToAccountRelationship - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
#[derive(Debug, Clone, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct DateString(chrono::naive::NaiveDate);
impl validator::Validate for DateString {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::convert::From<chrono::naive::NaiveDate> for DateString {
    fn from(x: chrono::naive::NaiveDate) -> Self {
        DateString(x)
    }
}
impl std::convert::From<DateString> for chrono::naive::NaiveDate {
    fn from(x: DateString) -> Self {
        x.0
    }
}
/// The posting type of a transaction
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum DebitCreditMemo {
    #[serde(rename = "CREDIT")]
    Credit,
    #[serde(rename = "DEBIT")]
    Debit,
    #[serde(rename = "MEMO")]
    Memo,
}

mod deref_impls {
    use super::*;
    impl std::ops::Deref for DateString {
        type Target = chrono::naive::NaiveDate;
        fn deref(&self) -> &chrono::naive::NaiveDate {
            &self.0
        }
    }
    impl std::ops::DerefMut for DateString {
        fn deref_mut(&mut self) -> &mut chrono::naive::NaiveDate {
            &mut self.0
        }
    }
}
