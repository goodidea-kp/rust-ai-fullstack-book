use super::*;
impl std::str::FromStr for AccountCategoryLineOfCredit {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "BNPL_ACCOUNT" => std::result::Result::Ok(AccountCategoryLineOfCredit::BnplAccount),
            "LOAN_ACCOUNT" => std::result::Result::Ok(AccountCategoryLineOfCredit::LoanAccount),
            "LOC_ACCOUNT" => std::result::Result::Ok(AccountCategoryLineOfCredit::LocAccount),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Contact information for the account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct AccountContact {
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
    /// Owners of the account
    #[serde(rename = "holders")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holders: Option<Vec<models::AccountHolder>>,
}
impl AccountContact {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> AccountContact {
        AccountContact {
            emails: None,
            addresses: None,
            telephones: None,
            holders: None,
        }
    }
}
/// Converts the AccountContact value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for AccountContact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![self.emails.as_ref().map(|emails| {
            [
                "emails".to_string(),
                emails
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            ]
            .join(",")
        })];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a AccountContact value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountContact {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub emails: Vec<Vec<String>>,
            pub addresses: Vec<Vec<models::DeliveryAddress>>,
            pub telephones: Vec<Vec<models::TelephoneNumber>>,
            pub holders: Vec<Vec<models::AccountHolder>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing AccountContact".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    "emails" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountContact"
                                .to_string(),
                        );
                    }
                    "addresses" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountContact"
                                .to_string(),
                        );
                    }
                    "telephones" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountContact"
                                .to_string(),
                        );
                    }
                    "holders" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountContact"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing AccountContact".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(AccountContact {
            emails: intermediate_rep.emails.into_iter().next(),
            addresses: intermediate_rep.addresses.into_iter().next(),
            telephones: intermediate_rep.telephones.into_iter().next(),
            holders: intermediate_rep.holders.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<AccountContact>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<AccountContact>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for AccountContact - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<AccountContact> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <AccountContact as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into AccountContact - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// This descriptor provides minimal information about the account for use in lightweight arrays
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct AccountDescriptor {
    /// The entity type of this Account
    #[serde(rename = "accountCategory")]
    #[validate(nested)]
    pub account_category: models::AccountCategory,
    /// Value for a unique identifier
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Present if an error was encountered while retrieving this account
    #[serde(rename = "error")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<models::Error>,
    /// Account type
    #[serde(rename = "accountType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<models::AccountType>,
    /// Full account number for the end user for this account at the owning institution. If not masked this is sensitive data which should only be exchanged if encrypted. Deprecated with FDX v6.4, instead return through the `getAccountPaymentNetworks` operation as either `identifier` of `TOKENIZED_ACCOUNT_NUMBER` or as encrypted payload with `identifier` of `ACCOUNT_NUMBER`
    #[serde(rename = "accountNumber")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_number: Option<String>,
    /// Account display number for the end user's handle at the owning institution. This is to be displayed by the Interface Provider
    #[serde(rename = "accountNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_number_display: Option<String>,
    /// Value for a unique identifier
    #[serde(rename = "productId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Marketed product name for this account. Used in UIs to assist in account selection
    #[serde(rename = "productName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_name: Option<String>,
    /// Name given by the user. Used in UIs to assist in account selection
    #[serde(rename = "nickname")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// Account status. Suggested values are: OPEN, CLOSED, PENDINGOPEN, PENDINGCLOSE, PAID, DELINQUENT, NEGATIVECURRENTBALANCE, RESTRICTED
    #[serde(rename = "status")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<models::AccountStatus>,
    /// Description of account
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "accountOpenDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_open_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "accountCloseDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_close_date: Option<chrono::naive::NaiveDate>,
    /// Account currency
    #[serde(rename = "currency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<models::Currency>,
    /// Array of Financial institution-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
}
impl AccountDescriptor {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: models::AccountCategory) -> AccountDescriptor {
        AccountDescriptor {
            account_category,
            account_id: None,
            error: None,
            account_type: None,
            account_number: None,
            account_number_display: None,
            product_id: None,
            product_name: None,
            nickname: None,
            status: None,
            description: None,
            account_open_date: None,
            account_close_date: None,
            currency: None,
            fi_attributes: None,
        }
    }
}
/// Converts the AccountDescriptor value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for AccountDescriptor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            self.account_number.as_ref().map(|account_number| {
                ["accountNumber".to_string(), account_number.to_string()].join(",")
            }),
            self.account_number_display
                .as_ref()
                .map(|account_number_display| {
                    [
                        "accountNumberDisplay".to_string(),
                        account_number_display.to_string(),
                    ]
                    .join(",")
                }),
            self.product_id
                .as_ref()
                .map(|product_id| ["productId".to_string(), product_id.to_string()].join(",")),
            self.product_name.as_ref().map(|product_name| {
                ["productName".to_string(), product_name.to_string()].join(",")
            }),
            self.nickname
                .as_ref()
                .map(|nickname| ["nickname".to_string(), nickname.to_string()].join(",")),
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
/// Converts Query Parameters representation (style=form, explode=false) to a AccountDescriptor value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountDescriptor {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_category: Vec<models::AccountCategory>,
            pub account_id: Vec<String>,
            pub error: Vec<models::Error>,
            pub account_type: Vec<models::AccountType>,
            pub account_number: Vec<String>,
            pub account_number_display: Vec<String>,
            pub product_id: Vec<String>,
            pub product_name: Vec<String>,
            pub nickname: Vec<String>,
            pub status: Vec<models::AccountStatus>,
            pub description: Vec<String>,
            pub account_open_date: Vec<chrono::naive::NaiveDate>,
            pub account_close_date: Vec<chrono::naive::NaiveDate>,
            pub currency: Vec<models::Currency>,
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
                        "Missing value while parsing AccountDescriptor".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(
                        <models::AccountCategory as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountId" => intermediate_rep.account_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "error" => intermediate_rep.error.push(
                        <models::Error as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountType" => intermediate_rep.account_type.push(
                        <models::AccountType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountNumber" => intermediate_rep.account_number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountNumberDisplay" => intermediate_rep.account_number_display.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "productId" => intermediate_rep.product_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "productName" => intermediate_rep.product_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nickname" => intermediate_rep.nickname.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "status" => intermediate_rep.status.push(
                        <models::AccountStatus as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountOpenDate" => intermediate_rep.account_open_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountCloseDate" => intermediate_rep.account_close_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currency" => intermediate_rep.currency.push(
                        <models::Currency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountDescriptor"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing AccountDescriptor".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(AccountDescriptor {
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in AccountDescriptor".to_string())?,
            account_id: intermediate_rep.account_id.into_iter().next(),
            error: intermediate_rep.error.into_iter().next(),
            account_type: intermediate_rep.account_type.into_iter().next(),
            account_number: intermediate_rep.account_number.into_iter().next(),
            account_number_display: intermediate_rep.account_number_display.into_iter().next(),
            product_id: intermediate_rep.product_id.into_iter().next(),
            product_name: intermediate_rep.product_name.into_iter().next(),
            nickname: intermediate_rep.nickname.into_iter().next(),
            status: intermediate_rep.status.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            account_open_date: intermediate_rep.account_open_date.into_iter().next(),
            account_close_date: intermediate_rep.account_close_date.into_iter().next(),
            currency: intermediate_rep.currency.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<AccountDescriptor>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<AccountDescriptor>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for AccountDescriptor - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<AccountDescriptor> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <AccountDescriptor as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into AccountDescriptor - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Extends `Customer` and adds a `relationship` field to define the customer's relationship with an account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct AccountHolder {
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
    /// Customer's relationship to the account
    #[serde(rename = "relationship")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship: Option<models::AccountHolderRelationship>,
}
impl AccountHolder {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> AccountHolder {
        AccountHolder {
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
            relationship: None,
        }
    }
}
/// Converts the AccountHolder value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for AccountHolder {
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
/// Converts Query Parameters representation (style=form, explode=false) to a AccountHolder value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountHolder {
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
                        "Missing value while parsing AccountHolder".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    "emails" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountHolder"
                                .to_string(),
                        );
                    }
                    "addresses" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountHolder"
                                .to_string(),
                        );
                    }
                    "telephones" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountHolder"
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
                            "Parsing a container in this style is not supported in AccountHolder"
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
                            "Unexpected key while parsing AccountHolder".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(AccountHolder {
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
            relationship: intermediate_rep.relationship.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<AccountHolder>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<AccountHolder>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for AccountHolder - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<AccountHolder> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <AccountHolder as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into AccountHolder - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Types of relationships between accounts and holders. Some definitions:   - AUTHORIZED_SIGNER - An Authorized Signer is an individual who has been given permission     by the account owner/holder to sign checks, make withdrawals, and conduct transactions     on behalf of an account holder for deposit account types, such as checking or savings,     but does not own the account. They may also have an ability to make changes to the account     (e.g. can close the account)   - AUTHORIZED_USER - An Authorized User is an individual added to a credit card account by     the primary account holder, who has been authorized to make purchases using the card,     but has no legal responsibility to repay the debt. The primary account holder remains     legally responsible for repaying the debt for all charges incurred, including those of     the Authorized User. Authorized User may not have access to the full account control     (e.g. cannot close the account)
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AccountHolderRelationship {
    #[serde(rename = "AUTHORIZED_SIGNER")]
    AuthorizedSigner,
    #[serde(rename = "AUTHORIZED_USER")]
    AuthorizedUser,
    #[serde(rename = "BUSINESS")]
    Business,
    #[serde(rename = "FOR_BENEFIT_OF")]
    ForBenefitOf,
    #[serde(rename = "FOR_BENEFIT_OF_PRIMARY")]
    ForBenefitOfPrimary,
    #[serde(rename = "FOR_BENEFIT_OF_PRIMARY_JOINT_RESTRICTED")]
    ForBenefitOfPrimaryJointRestricted,
    #[serde(rename = "FOR_BENEFIT_OF_SECONDARY")]
    ForBenefitOfSecondary,
    #[serde(rename = "FOR_BENEFIT_OF_SECONDARY_JOINT_RESTRICTED")]
    ForBenefitOfSecondaryJointRestricted,
    #[serde(rename = "FOR_BENEFIT_OF_SOLE_OWNER_RESTRICTED")]
    ForBenefitOfSoleOwnerRestricted,
    #[serde(rename = "POWER_OF_ATTORNEY")]
    PowerOfAttorney,
    #[serde(rename = "PRIMARY")]
    Primary,
    #[serde(rename = "PRIMARY_BORROWER")]
    PrimaryBorrower,
    #[serde(rename = "PRIMARY_JOINT")]
    PrimaryJoint,
    #[serde(rename = "PRIMARY_JOINT_TENANTS")]
    PrimaryJointTenants,
    #[serde(rename = "SECONDARY")]
    Secondary,
    #[serde(rename = "SECONDARY_BORROWER")]
    SecondaryBorrower,
    #[serde(rename = "SECONDARY_JOINT")]
    SecondaryJoint,
    #[serde(rename = "SECONDARY_JOINT_TENANTS")]
    SecondaryJointTenants,
    #[serde(rename = "SOLE_OWNER")]
    SoleOwner,
    #[serde(rename = "TRUSTEE")]
    Trustee,
    #[serde(rename = "UNIFORM_TRANSFER_TO_MINOR")]
    UniformTransferToMinor,
}
impl validator::Validate for AccountHolderRelationship {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for AccountHolderRelationship {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AccountHolderRelationship::AuthorizedSigner => write!(f, "AUTHORIZED_SIGNER"),
            AccountHolderRelationship::AuthorizedUser => write!(f, "AUTHORIZED_USER"),
            AccountHolderRelationship::Business => write!(f, "BUSINESS"),
            AccountHolderRelationship::ForBenefitOf => write!(f, "FOR_BENEFIT_OF"),
            AccountHolderRelationship::ForBenefitOfPrimary => {
                write!(f, "FOR_BENEFIT_OF_PRIMARY")
            }
            AccountHolderRelationship::ForBenefitOfPrimaryJointRestricted => {
                write!(f, "FOR_BENEFIT_OF_PRIMARY_JOINT_RESTRICTED")
            }
            AccountHolderRelationship::ForBenefitOfSecondary => {
                write!(f, "FOR_BENEFIT_OF_SECONDARY")
            }
            AccountHolderRelationship::ForBenefitOfSecondaryJointRestricted => {
                write!(f, "FOR_BENEFIT_OF_SECONDARY_JOINT_RESTRICTED")
            }
            AccountHolderRelationship::ForBenefitOfSoleOwnerRestricted => {
                write!(f, "FOR_BENEFIT_OF_SOLE_OWNER_RESTRICTED")
            }
            AccountHolderRelationship::PowerOfAttorney => write!(f, "POWER_OF_ATTORNEY"),
            AccountHolderRelationship::Primary => write!(f, "PRIMARY"),
            AccountHolderRelationship::PrimaryBorrower => write!(f, "PRIMARY_BORROWER"),
            AccountHolderRelationship::PrimaryJoint => write!(f, "PRIMARY_JOINT"),
            AccountHolderRelationship::PrimaryJointTenants => {
                write!(f, "PRIMARY_JOINT_TENANTS")
            }
            AccountHolderRelationship::Secondary => write!(f, "SECONDARY"),
            AccountHolderRelationship::SecondaryBorrower => {
                write!(f, "SECONDARY_BORROWER")
            }
            AccountHolderRelationship::SecondaryJoint => write!(f, "SECONDARY_JOINT"),
            AccountHolderRelationship::SecondaryJointTenants => {
                write!(f, "SECONDARY_JOINT_TENANTS")
            }
            AccountHolderRelationship::SoleOwner => write!(f, "SOLE_OWNER"),
            AccountHolderRelationship::Trustee => write!(f, "TRUSTEE"),
            AccountHolderRelationship::UniformTransferToMinor => {
                write!(f, "UNIFORM_TRANSFER_TO_MINOR")
            }
        }
    }
}
impl std::str::FromStr for AccountHolderRelationship {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AUTHORIZED_SIGNER" => {
                std::result::Result::Ok(AccountHolderRelationship::AuthorizedSigner)
            }
            "AUTHORIZED_USER" => std::result::Result::Ok(AccountHolderRelationship::AuthorizedUser),
            "BUSINESS" => std::result::Result::Ok(AccountHolderRelationship::Business),
            "FOR_BENEFIT_OF" => std::result::Result::Ok(AccountHolderRelationship::ForBenefitOf),
            "FOR_BENEFIT_OF_PRIMARY" => {
                std::result::Result::Ok(AccountHolderRelationship::ForBenefitOfPrimary)
            }
            "FOR_BENEFIT_OF_PRIMARY_JOINT_RESTRICTED" => std::result::Result::Ok(
                AccountHolderRelationship::ForBenefitOfPrimaryJointRestricted,
            ),
            "FOR_BENEFIT_OF_SECONDARY" => {
                std::result::Result::Ok(AccountHolderRelationship::ForBenefitOfSecondary)
            }
            "FOR_BENEFIT_OF_SECONDARY_JOINT_RESTRICTED" => std::result::Result::Ok(
                AccountHolderRelationship::ForBenefitOfSecondaryJointRestricted,
            ),
            "FOR_BENEFIT_OF_SOLE_OWNER_RESTRICTED" => {
                std::result::Result::Ok(AccountHolderRelationship::ForBenefitOfSoleOwnerRestricted)
            }
            "POWER_OF_ATTORNEY" => {
                std::result::Result::Ok(AccountHolderRelationship::PowerOfAttorney)
            }
            "PRIMARY" => std::result::Result::Ok(AccountHolderRelationship::Primary),
            "PRIMARY_BORROWER" => {
                std::result::Result::Ok(AccountHolderRelationship::PrimaryBorrower)
            }
            "PRIMARY_JOINT" => std::result::Result::Ok(AccountHolderRelationship::PrimaryJoint),
            "PRIMARY_JOINT_TENANTS" => {
                std::result::Result::Ok(AccountHolderRelationship::PrimaryJointTenants)
            }
            "SECONDARY" => std::result::Result::Ok(AccountHolderRelationship::Secondary),
            "SECONDARY_BORROWER" => {
                std::result::Result::Ok(AccountHolderRelationship::SecondaryBorrower)
            }
            "SECONDARY_JOINT" => std::result::Result::Ok(AccountHolderRelationship::SecondaryJoint),
            "SECONDARY_JOINT_TENANTS" => {
                std::result::Result::Ok(AccountHolderRelationship::SecondaryJointTenants)
            }
            "SOLE_OWNER" => std::result::Result::Ok(AccountHolderRelationship::SoleOwner),
            "TRUSTEE" => std::result::Result::Ok(AccountHolderRelationship::Trustee),
            "UNIFORM_TRANSFER_TO_MINOR" => {
                std::result::Result::Ok(AccountHolderRelationship::UniformTransferToMinor)
            }
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// This provides details required to execute a transaction against the account within the payment network. Replaces data elements formerly on `AccountDescriptor` and `Account`. If identifier is `ACCOUNT_NUMBER` and is not masked this is sensitive data which should only be exchanged if encrypted. For detailed information on implementing encryption see the FDX API Security Model document's \"Part 4 End to End Encryption\" in the Security folder of the latest FDX Release download.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct AccountPaymentNetwork {
    /// Bank identifier used by the payment network. Typically the 9-digit routing transit number (RTN) associated with the account number at a US institution. FDX v6.3 adds separate bankInstitutionId and bankTransitId properties and deprecates the prior approach to use this field for concatenated Canadian institution IDs
    #[serde(rename = "bankId")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_id: Option<String>,
    /// The number used to identify the account within the payment network. If `identifierType` is `ACCOUNT_NUMBER`, this is the account number; if `identifierType` is `TOKENIZED_ACCOUNT_NUMBER`, this is a tokenized account number
    #[serde(rename = "identifier")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    /// Type of `identifier`; one of `ACCOUNT_NUMBER` or `TOKENIZED_ACCOUNT_NUMBER`
    #[serde(rename = "identifierType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier_type: Option<models::PaymentNetworkIdentifierType>,
    /// Type of Canadian or U.S. payment network, `CA_ACSS`, `CA_LVTS`, `US_ACH`, `US_CHIPS`, `US_FEDNOW`, `US_FEDWIRE`, `US_RTP`
    #[serde(rename = "type")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r_type: Option<models::PaymentNetworkType>,
    /// Can transfer funds to the account over this payment network
    #[serde(rename = "transferIn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_in: Option<bool>,
    /// Can transfer funds from the account over this payment network
    #[serde(rename = "transferOut")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_out: Option<bool>,
    /// Can receive Request for Payments
    #[serde(rename = "supportsRequestForPayment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_request_for_payment: Option<bool>,
    /// The amount limits for transfers over this payment network
    #[serde(rename = "transferLimits")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_limits: Option<models::TransferLimits>,
    /// The Canadian 3-digit Institution (FID) associated with the account number, including leading zeros
    #[serde(rename = "bankInstitutionId")]
    #[validate(
        regex(path = *RE_ACCOUNTPAYMENTNETWORK_BANK_INSTITUTION_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_institution_id: Option<String>,
    /// The Canadian 5-digit Transit number associated with the account number, including leading zeros
    #[serde(rename = "bankTransitId")]
    #[validate(
        regex(path = *RE_ACCOUNTPAYMENTNETWORK_BANK_TRANSIT_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_transit_id: Option<String>,
}
impl AccountPaymentNetwork {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> AccountPaymentNetwork {
        AccountPaymentNetwork {
            bank_id: None,
            identifier: None,
            identifier_type: None,
            r_type: None,
            transfer_in: None,
            transfer_out: None,
            supports_request_for_payment: None,
            transfer_limits: None,
            bank_institution_id: None,
            bank_transit_id: None,
        }
    }
}
/// Converts the AccountPaymentNetwork value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for AccountPaymentNetwork {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.bank_id
                .as_ref()
                .map(|bank_id| ["bankId".to_string(), bank_id.to_string()].join(",")),
            self.identifier
                .as_ref()
                .map(|identifier| ["identifier".to_string(), identifier.to_string()].join(",")),
            self.transfer_in
                .as_ref()
                .map(|transfer_in| ["transferIn".to_string(), transfer_in.to_string()].join(",")),
            self.transfer_out.as_ref().map(|transfer_out| {
                ["transferOut".to_string(), transfer_out.to_string()].join(",")
            }),
            self.supports_request_for_payment
                .as_ref()
                .map(|supports_request_for_payment| {
                    [
                        "supportsRequestForPayment".to_string(),
                        supports_request_for_payment.to_string(),
                    ]
                    .join(",")
                }),
            self.bank_institution_id
                .as_ref()
                .map(|bank_institution_id| {
                    [
                        "bankInstitutionId".to_string(),
                        bank_institution_id.to_string(),
                    ]
                    .join(",")
                }),
            self.bank_transit_id.as_ref().map(|bank_transit_id| {
                ["bankTransitId".to_string(), bank_transit_id.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a AccountPaymentNetwork value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountPaymentNetwork {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub bank_id: Vec<String>,
            pub identifier: Vec<String>,
            pub identifier_type: Vec<models::PaymentNetworkIdentifierType>,
            pub r_type: Vec<models::PaymentNetworkType>,
            pub transfer_in: Vec<bool>,
            pub transfer_out: Vec<bool>,
            pub supports_request_for_payment: Vec<bool>,
            pub transfer_limits: Vec<models::TransferLimits>,
            pub bank_institution_id: Vec<String>,
            pub bank_transit_id: Vec<String>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing AccountPaymentNetwork".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "bankId" => intermediate_rep.bank_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "identifier" => intermediate_rep.identifier.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "identifierType" => intermediate_rep.identifier_type.push(
                        <models::PaymentNetworkIdentifierType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "type" => intermediate_rep.r_type.push(
                        <models::PaymentNetworkType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferIn" => intermediate_rep.transfer_in.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferOut" => intermediate_rep.transfer_out.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "supportsRequestForPayment" => {
                        intermediate_rep.supports_request_for_payment.push(
                            <bool as std::str::FromStr>::from_str(val)
                                .map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "transferLimits" => intermediate_rep.transfer_limits.push(
                        <models::TransferLimits as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "bankInstitutionId" => intermediate_rep.bank_institution_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "bankTransitId" => intermediate_rep.bank_transit_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing AccountPaymentNetwork".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(AccountPaymentNetwork {
            bank_id: intermediate_rep.bank_id.into_iter().next(),
            identifier: intermediate_rep.identifier.into_iter().next(),
            identifier_type: intermediate_rep.identifier_type.into_iter().next(),
            r_type: intermediate_rep.r_type.into_iter().next(),
            transfer_in: intermediate_rep.transfer_in.into_iter().next(),
            transfer_out: intermediate_rep.transfer_out.into_iter().next(),
            supports_request_for_payment: intermediate_rep
                .supports_request_for_payment
                .into_iter()
                .next(),
            transfer_limits: intermediate_rep.transfer_limits.into_iter().next(),
            bank_institution_id: intermediate_rep.bank_institution_id.into_iter().next(),
            bank_transit_id: intermediate_rep.bank_transit_id.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<AccountPaymentNetwork>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<AccountPaymentNetwork>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for AccountPaymentNetwork - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<AccountPaymentNetwork> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <AccountPaymentNetwork as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into AccountPaymentNetwork - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// An optionally paginated array of payment networks supported by the account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct AccountPaymentNetworkList {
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
    /// Array of payment networks
    #[serde(rename = "paymentNetworks")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_networks: Option<Vec<models::AccountPaymentNetwork>>,
}
