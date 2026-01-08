use super::*;
impl AccountPaymentNetworkList {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> AccountPaymentNetworkList {
        AccountPaymentNetworkList {
            page: None,
            links: None,
            payment_networks: None,
        }
    }
}
/// Converts the AccountPaymentNetworkList value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for AccountPaymentNetworkList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a AccountPaymentNetworkList value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountPaymentNetworkList {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub page: Vec<models::PageMetadata>,
            pub links: Vec<models::PageMetadataLinks>,
            pub payment_networks: Vec<Vec<models::AccountPaymentNetwork>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing AccountPaymentNetworkList".to_string(),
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
                    "paymentNetworks" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in AccountPaymentNetworkList"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing AccountPaymentNetworkList".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(AccountPaymentNetworkList {
            page: intermediate_rep.page.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            payment_networks: intermediate_rep.payment_networks.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<AccountPaymentNetworkList>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<AccountPaymentNetworkList>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for AccountPaymentNetworkList - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<AccountPaymentNetworkList> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <AccountPaymentNetworkList as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into AccountPaymentNetworkList - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The status of an account
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AccountStatus {
    #[serde(rename = "CLOSED")]
    Closed,
    #[serde(rename = "DELINQUENT")]
    Delinquent,
    #[serde(rename = "NEGATIVECURRENTBALANCE")]
    Negativecurrentbalance,
    #[serde(rename = "OPEN")]
    Open,
    #[serde(rename = "PAID")]
    Paid,
    #[serde(rename = "PENDINGCLOSE")]
    Pendingclose,
    #[serde(rename = "PENDINGOPEN")]
    Pendingopen,
    #[serde(rename = "RESTRICTED")]
    Restricted,
}
impl validator::Validate for AccountStatus {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for AccountStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AccountStatus::Closed => write!(f, "CLOSED"),
            AccountStatus::Delinquent => write!(f, "DELINQUENT"),
            AccountStatus::Negativecurrentbalance => write!(f, "NEGATIVECURRENTBALANCE"),
            AccountStatus::Open => write!(f, "OPEN"),
            AccountStatus::Paid => write!(f, "PAID"),
            AccountStatus::Pendingclose => write!(f, "PENDINGCLOSE"),
            AccountStatus::Pendingopen => write!(f, "PENDINGOPEN"),
            AccountStatus::Restricted => write!(f, "RESTRICTED"),
        }
    }
}
impl std::str::FromStr for AccountStatus {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "CLOSED" => std::result::Result::Ok(AccountStatus::Closed),
            "DELINQUENT" => std::result::Result::Ok(AccountStatus::Delinquent),
            "NEGATIVECURRENTBALANCE" => {
                std::result::Result::Ok(AccountStatus::Negativecurrentbalance)
            }
            "OPEN" => std::result::Result::Ok(AccountStatus::Open),
            "PAID" => std::result::Result::Ok(AccountStatus::Paid),
            "PENDINGCLOSE" => std::result::Result::Ok(AccountStatus::Pendingclose),
            "PENDINGOPEN" => std::result::Result::Ok(AccountStatus::Pendingopen),
            "RESTRICTED" => std::result::Result::Ok(AccountStatus::Restricted),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// The type of an account.    | Value | Description |   |-----|-----|   | 401A | An employer-sponsored money-purchase retirement plan that allows dollar or percentage-based contributions from the employer, the employee, or both |   | 401K | An employer-sponsored defined-contribution pension account defined in subsection 401(k) of the Internal Revenue Code |   | 403B | A U.S. tax-advantaged retirement savings plan available for public education organizations, some non-profit employers (only Internal Revenue Code 501(c)(3) organizations), cooperative hospital service organizations, and self-employed ministers in the United States |   | 529 | A tax-advantaged savings plan designed to help pay for education |   | ANNUITY | A form of insurance or investment entitling the investor to a series of annual sums |   | AUTOLOAN | A type of loan used to finance a car purchase |   | BNPL | Buy Now Pay Later, a type of account that can be used to finance many, individual purchases with independent installment plans per purchase |   | BROKERAGEPRODUCT | Investment management offered by a licensed brokerage firm that places trades on behalf of the customer, utilizing any number of investment options |   | CD | A certificate of deposit (CD) is a product offered by banks and credit unions that provides an interest rate premium in exchange for the customer agreeing to leave a lump-sum deposit untouched for a predetermined period of time |   | CHARGE | An account to which goods and services may be charged on credit |   | CHECKING | A deposit account held at a financial institution that allows withdrawals and deposits |   | COMMERCIALDEPOSIT | Deposit Account for Commercial Customers e.g. Business Trust Account |   | COMMERCIALINVESTMENT | Investment Account for Commercial Customers. e.g. Commercial Brokerage Account |   | COMMERCIALLINEOFCREDIT | A preset borrowing limit that can be used at any time |   | COMMERCIALLOAN | A preset borrowing limit that can be used at any time |   | COVERDELL | A trust or custodial account set up in the United States solely for paying qualified education expenses for the designated beneficiary of the account |   | CREDITCARD | Allows cardholders to borrow funds with which to pay for goods and services with merchants that accept cards for payment |   | DEFERREDPROFITSHARINGPLAN | A deferred profit sharing plan (DPSP) is an employer-sponsored profit sharing plan that is registered with a government agency (such as the Canada Revenue Agency) |   | DEFINEDBENEFIT | An employer-sponsored retirement plan where employee benefits are computed using a formula that considers several factors, such as length of employment and salary history |   | DIGITALASSET | Encompasses cryptocurrencies as well as other digital assets such as NFTs |   | DIGITALWALLET | A digital wallet account enables digital financial transactions through a deposit value and one or more linked funding instruments |   | ESCROW | A contractual arrangement in which a third party (the stakeholder or escrow agent) receives and disburses money or property for the primary transacting parties, with the disbursement dependent on conditions agreed to by the transacting parties |   | ESOP | An employee stock ownership plan (ESOP) is an employee benefit plan that gives workers ownership interest in the company |   | FIRSTHOMESAVINGSACCOUNT | A First Home Savings Account (FHSA), registered with the Canadian federal government, which allows first-time home buyers to save to buy or build their first home tax free |   | FIXEDANNUITY | A type of insurance contract that promises to pay the buyer a specific, guaranteed interest rate on their contributions to the account |   | GUARDIAN | An account of a child in the parent's name, with legal title to the assets in the account, as well as all capital gains and tax liabilities produced from the account belonging to the parent |   | HIGHINTERESTSAVINGSACCOUNT | A High Interest Savings Account (HISA), is an account type recognized in Canada, which allows individuals to save at a higher interest rate than a standard savings account |   | HOMEEQUITYLOAN | A type of loan in which the borrower uses the equity of his or her home as collateral |   | HOMELINEOFCREDIT | A loan in which the lender agrees to lend a maximum amount within an agreed period, where the collateral is the borrower's equity in their house |   | INDIVIDUALPENSIONPLAN | An Individual Pension Plan (IPP) is an employer-sponsored, defined benefit pension plan that can be set up by and for a single person |   | INSTALLMENT | A type of agreement or contract involving a loan that is repaid over time with a set number of scheduled payments |   | INSTITUTIONALTRUST | |   | INVESTMENTACCOUNT | A standard investment account that is not registered |   | IRA | An individual retirement account (IRA) is a tax-advantaged account that individuals use to save and invest for retirement |   | KEOGH | A tax-deferred pension plan available to self-employed individuals or unincorporated businesses for retirement purposes |   | LIFEINCOMEFUND | A Life Income Fund (LIF) is a type of registered retirement income fund (RRIF) that can be used to hold locked-in pension funds as well as other assets for an eventual payout as retirement income |   | LINEOFCREDIT | A credit facility extended by a bank or other financial institution to a government, business or individual customer that enables the customer to draw on the facility when the customer needs funds |   | LOAN | The lending of money by one or more individuals, organizations, or other entities to other individuals, organizations etc |   | LOCKEDINRETIREMENTACCOUNT | A Locked-in Retirement Account (LIRA) is a pension savings account that holds funds that cannot be withdrawn until retirement |   | LOCKEDINRETIREMENTINCOMEFUND | A Locked-in Retirement Income Fund (LRIF) is a locked-in account which has been created with funds that originated with a registered pension plan (RPP) |   | LOCKEDINRETIREMENTSAVINGSPLAN | A Locked-in Retirement Savings plan (LRSP) is a pension savings account that holds funds that cannot be withdrawn until retirement (similar to LIRA)  |   | LONGTERMDISABILITY | Insurance that replaces a portion of the policyholder's income due to a disability for an extended period of time, usually more than a year |   | MILITARYLOAN | |   | MONEYMARKET | A deposit account that pays interest based on current interest rates in the money markets |   | MORTGAGE | A type of loan you can use to buy or refinance a home |   | NONQUALIFEDPLAN | A type of tax-deferred employer-sponsored retirement plan that falls outside of ERISA guidelines |   | OTHERDEPOSIT | Use when none of the listed enums apply |   | OTHERINVESTMENT | Use when none of the listed enums apply |   | PERSONALLOAN | A type of debt that is not protected by a guarantor, or collateralized by a lien on specific assets of the borrower |   | POOLEDREGISTEREDPENSIONPLAN | A Pooled Registered Pension Plan (PRPP) is a type of pension plan that is similar to a defined contribution plan; however, employer contributions are not mandatory |   | PREPAID | An account that is preloaded with funds before first use, such as a gift card |   | PRESCRIBEDREGISTEREDRETIREMENTINCOMEFUND | A Prescribed Registered Retirement Income Fund (PRRIF) is a personal retirement income fund that is governed by the federal Income Tax Act (Canada) |   | REGISTEREDDISABILITYSAVINGSPLAN | A Registered Disability Savings Plan (RDSP) is a savings plan intended to help parents and others save for the long term financial security of a person who is eligible for the disability tax credit (DTC) |   | REGISTEREDEDUCATIONSAVINGSPLAN | A Registered Education Savings Plan (RESP) is a special savings account for parents/custodians/others who want to save for their child's education after high school and is registered with the Canadian federal government |   | REGISTEREDPENSIONPLAN | A Registered Pension Plan (RPP) is a pension plan that has been set up by an employer, and registered by the Canadian federal government |   | REGISTEREDRETIREMENTINCOMEFUND | A Registered Retirement Income Fund (RRIF) is an arrangement between an individual and a carrier (an insurance company, a trust company or a bank) that is registered with the Canadian federal government |   | REGISTEREDRETIREMENTSAVINGSPLAN | A Registered Retirement Savings Plan (RRSP) is a savings plan, registered with the Canadian federal government that you can contribute to for retirement purposes |   | RESTRICTEDLIFEINCOMEFUND | Restricted Life Income Fund (RLIF) is a retirement option that operates like a LIF. The RLIF provides a one-time 50% unlocking option |   | RESTRICTEDLOCKEDINSAVINGSPLAN | A Restricted Locked-In Savings Plan (RLSP) is an investment account that can only be established as a result of a transfer of funds from an RLIF |   | ROLLOVER | |   | ROTH | An individual retirement account that offers tax-free growth and tax-free withdrawals in retirement |   | SARSEP | A simplified employee pension (SEP) plan set up before 1997 that includes a salary reduction arrangement |   | SAVINGS | An interest-bearing deposit account held at a bank or other financial institution |   | SMBLOAN | |   | SHORTTERMDISABILITY | Insurance that replaces a portion of the policyholder's income due to a disability for a short period of time, usually less than a year |   | SPECIFIEDPENSIONPLAN | A Specified Pension Plan (SPP) is a pension plan or similar arrangement that has been prescribed under the Income Tax Regulations as a \"specified pension plan\" for purposes of the Income Tax Act |   | STUDENTLOAN | A type of loan designed to help students pay for post-secondary education and the associated fees, such as tuition, books and supplies, and living expenses |   | TAXABLE | |   | TAXFREESAVINGSACCOUNT | A Tax-Free Savings Account (TFSA) is a way for over the age of 18 to set money aside, tax free, throughout their lifetime |   | TDA | |   | TERM | Life insurance that provides coverage at a fixed rate of payments for a limited period of time |   | TRUST | A type of financial account that is opened by an individual and managed by a designated trustee for the benefit of a third party in accordance with agreed-upon terms |   | UGMA | |   | UNIVERSALLIFE | A type of a cash value life insurance where the excess of premium payments above the current cost of insurance is credited to the cash value of the policy, which in turn is credited each month with interest |   | UTMA | |   | VARIABLEANNUITY | A type of insurance contract that promises to pay back the buyer based on the performance of an underlying portfolio of mutual funds selected by the buyer |   | WHOLELIFE | Life insurance which is guaranteed to remain in force for the insured's entire lifetime, provided required premiums are paid, or to the maturity date |
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum AccountType {
    #[serde(rename = "401A")]
    Variant401A,
    #[serde(rename = "401K")]
    Variant401K,
    #[serde(rename = "403B")]
    Variant403B,
    #[serde(rename = "529")]
    Variant529,
    #[serde(rename = "ANNUITY")]
    Annuity,
    #[serde(rename = "AUTOLOAN")]
    Autoloan,
    #[serde(rename = "BNPL")]
    Bnpl,
    #[serde(rename = "BROKERAGEPRODUCT")]
    Brokerageproduct,
    #[serde(rename = "CD")]
    Cd,
    #[serde(rename = "CHARGE")]
    Charge,
    #[serde(rename = "CHECKING")]
    Checking,
    #[serde(rename = "COMMERCIALDEPOSIT")]
    Commercialdeposit,
    #[serde(rename = "COMMERCIALINVESTMENT")]
    Commercialinvestment,
    #[serde(rename = "COMMERCIALLINEOFCREDIT")]
    Commerciallineofcredit,
    #[serde(rename = "COMMERCIALLOAN")]
    Commercialloan,
    #[serde(rename = "COVERDELL")]
    Coverdell,
    #[serde(rename = "CREDITCARD")]
    Creditcard,
    #[serde(rename = "DEFERREDPROFITSHARINGPLAN")]
    Deferredprofitsharingplan,
    #[serde(rename = "DEFINEDBENEFIT")]
    Definedbenefit,
    #[serde(rename = "DIGITALASSET")]
    Digitalasset,
    #[serde(rename = "DIGITALWALLET")]
    Digitalwallet,
    #[serde(rename = "ESCROW")]
    Escrow,
    #[serde(rename = "ESOP")]
    Esop,
    #[serde(rename = "FIRSTHOMESAVINGSACCOUNT")]
    Firsthomesavingsaccount,
    #[serde(rename = "FIXEDANNUITY")]
    Fixedannuity,
    #[serde(rename = "GUARDIAN")]
    Guardian,
    #[serde(rename = "HIGHINTERESTSAVINGSACCOUNT")]
    Highinterestsavingsaccount,
    #[serde(rename = "HOMEEQUITYLOAN")]
    Homeequityloan,
    #[serde(rename = "HOMELINEOFCREDIT")]
    Homelineofcredit,
    #[serde(rename = "INDIVIDUALPENSIONPLAN")]
    Individualpensionplan,
    #[serde(rename = "INSTALLMENT")]
    Installment,
    #[serde(rename = "INSTITUTIONALTRUST")]
    Institutionaltrust,
    #[serde(rename = "INVESTMENTACCOUNT")]
    Investmentaccount,
    #[serde(rename = "IRA")]
    Ira,
    #[serde(rename = "KEOGH")]
    Keogh,
    #[serde(rename = "LIFEINCOMEFUND")]
    Lifeincomefund,
    #[serde(rename = "LINEOFCREDIT")]
    Lineofcredit,
    #[serde(rename = "LOAN")]
    Loan,
    #[serde(rename = "LOCKEDINRETIREMENTACCOUNT")]
    Lockedinretirementaccount,
    #[serde(rename = "LOCKEDINRETIREMENTINCOMEFUND")]
    Lockedinretirementincomefund,
    #[serde(rename = "LOCKEDINRETIREMENTSAVINGSPLAN")]
    Lockedinretirementsavingsplan,
    #[serde(rename = "LONGTERMDISABILITY")]
    Longtermdisability,
    #[serde(rename = "MILITARYLOAN")]
    Militaryloan,
    #[serde(rename = "MONEYMARKET")]
    Moneymarket,
    #[serde(rename = "MORTGAGE")]
    Mortgage,
    #[serde(rename = "NONQUALIFIEDPLAN")]
    Nonqualifiedplan,
    #[serde(rename = "OTHERDEPOSIT")]
    Otherdeposit,
    #[serde(rename = "OTHERINVESTMENT")]
    Otherinvestment,
    #[serde(rename = "PERSONALLOAN")]
    Personalloan,
    #[serde(rename = "POOLEDREGISTEREDPENSIONPLAN")]
    Pooledregisteredpensionplan,
    #[serde(rename = "PREPAID")]
    Prepaid,
    #[serde(rename = "PRESCRIBEDREGISTEREDRETIREMENTINCOMEFUND")]
    Prescribedregisteredretirementincomefund,
    #[serde(rename = "REGISTEREDDISABILITYSAVINGSPLAN")]
    Registereddisabilitysavingsplan,
    #[serde(rename = "REGISTEREDEDUCATIONSAVINGSPLAN")]
    Registerededucationsavingsplan,
    #[serde(rename = "REGISTEREDPENSIONPLAN")]
    Registeredpensionplan,
    #[serde(rename = "REGISTEREDRETIREMENTINCOMEFUND")]
    Registeredretirementincomefund,
    #[serde(rename = "REGISTEREDRETIREMENTSAVINGSPLAN")]
    Registeredretirementsavingsplan,
    #[serde(rename = "RESTRICTEDLIFEINCOMEFUND")]
    Restrictedlifeincomefund,
    #[serde(rename = "RESTRICTEDLOCKEDINSAVINGSPLAN")]
    Restrictedlockedinsavingsplan,
    #[serde(rename = "ROLLOVER")]
    Rollover,
    #[serde(rename = "ROTH")]
    Roth,
    #[serde(rename = "SARSEP")]
    Sarsep,
    #[serde(rename = "SAVINGS")]
    Savings,
    #[serde(rename = "SHORTTERMDISABILITY")]
    Shorttermdisability,
    #[serde(rename = "SMBLOAN")]
    Smbloan,
    #[serde(rename = "SPECIFIEDPENSIONPLAN")]
    Specifiedpensionplan,
    #[serde(rename = "STUDENTLOAN")]
    Studentloan,
    #[serde(rename = "TAXABLE")]
    Taxable,
    #[serde(rename = "TAXFREESAVINGSACCOUNT")]
    Taxfreesavingsaccount,
    #[serde(rename = "TDA")]
    Tda,
    #[serde(rename = "TERM")]
    Term,
    #[serde(rename = "TRUST")]
    Trust,
    #[serde(rename = "UGMA")]
    Ugma,
    #[serde(rename = "UNIVERSALLIFE")]
    Universallife,
    #[serde(rename = "UTMA")]
    Utma,
    #[serde(rename = "VARIABLEANNUITY")]
    Variableannuity,
    #[serde(rename = "WHOLELIFE")]
    Wholelife,
}
impl validator::Validate for AccountType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for AccountType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AccountType::Variant401A => write!(f, "401A"),
            AccountType::Variant401K => write!(f, "401K"),
            AccountType::Variant403B => write!(f, "403B"),
            AccountType::Variant529 => write!(f, "529"),
            AccountType::Annuity => write!(f, "ANNUITY"),
            AccountType::Autoloan => write!(f, "AUTOLOAN"),
            AccountType::Bnpl => write!(f, "BNPL"),
            AccountType::Brokerageproduct => write!(f, "BROKERAGEPRODUCT"),
            AccountType::Cd => write!(f, "CD"),
            AccountType::Charge => write!(f, "CHARGE"),
            AccountType::Checking => write!(f, "CHECKING"),
            AccountType::Commercialdeposit => write!(f, "COMMERCIALDEPOSIT"),
            AccountType::Commercialinvestment => write!(f, "COMMERCIALINVESTMENT"),
            AccountType::Commerciallineofcredit => write!(f, "COMMERCIALLINEOFCREDIT"),
            AccountType::Commercialloan => write!(f, "COMMERCIALLOAN"),
            AccountType::Coverdell => write!(f, "COVERDELL"),
            AccountType::Creditcard => write!(f, "CREDITCARD"),
            AccountType::Deferredprofitsharingplan => {
                write!(f, "DEFERREDPROFITSHARINGPLAN")
            }
            AccountType::Definedbenefit => write!(f, "DEFINEDBENEFIT"),
            AccountType::Digitalasset => write!(f, "DIGITALASSET"),
            AccountType::Digitalwallet => write!(f, "DIGITALWALLET"),
            AccountType::Escrow => write!(f, "ESCROW"),
            AccountType::Esop => write!(f, "ESOP"),
            AccountType::Firsthomesavingsaccount => write!(f, "FIRSTHOMESAVINGSACCOUNT"),
            AccountType::Fixedannuity => write!(f, "FIXEDANNUITY"),
            AccountType::Guardian => write!(f, "GUARDIAN"),
            AccountType::Highinterestsavingsaccount => {
                write!(f, "HIGHINTERESTSAVINGSACCOUNT")
            }
            AccountType::Homeequityloan => write!(f, "HOMEEQUITYLOAN"),
            AccountType::Homelineofcredit => write!(f, "HOMELINEOFCREDIT"),
            AccountType::Individualpensionplan => write!(f, "INDIVIDUALPENSIONPLAN"),
            AccountType::Installment => write!(f, "INSTALLMENT"),
            AccountType::Institutionaltrust => write!(f, "INSTITUTIONALTRUST"),
            AccountType::Investmentaccount => write!(f, "INVESTMENTACCOUNT"),
            AccountType::Ira => write!(f, "IRA"),
            AccountType::Keogh => write!(f, "KEOGH"),
            AccountType::Lifeincomefund => write!(f, "LIFEINCOMEFUND"),
            AccountType::Lineofcredit => write!(f, "LINEOFCREDIT"),
            AccountType::Loan => write!(f, "LOAN"),
            AccountType::Lockedinretirementaccount => {
                write!(f, "LOCKEDINRETIREMENTACCOUNT")
            }
            AccountType::Lockedinretirementincomefund => {
                write!(f, "LOCKEDINRETIREMENTINCOMEFUND")
            }
            AccountType::Lockedinretirementsavingsplan => {
                write!(f, "LOCKEDINRETIREMENTSAVINGSPLAN")
            }
            AccountType::Longtermdisability => write!(f, "LONGTERMDISABILITY"),
            AccountType::Militaryloan => write!(f, "MILITARYLOAN"),
            AccountType::Moneymarket => write!(f, "MONEYMARKET"),
            AccountType::Mortgage => write!(f, "MORTGAGE"),
            AccountType::Nonqualifiedplan => write!(f, "NONQUALIFIEDPLAN"),
            AccountType::Otherdeposit => write!(f, "OTHERDEPOSIT"),
            AccountType::Otherinvestment => write!(f, "OTHERINVESTMENT"),
            AccountType::Personalloan => write!(f, "PERSONALLOAN"),
            AccountType::Pooledregisteredpensionplan => {
                write!(f, "POOLEDREGISTEREDPENSIONPLAN")
            }
            AccountType::Prepaid => write!(f, "PREPAID"),
            AccountType::Prescribedregisteredretirementincomefund => {
                write!(f, "PRESCRIBEDREGISTEREDRETIREMENTINCOMEFUND")
            }
            AccountType::Registereddisabilitysavingsplan => {
                write!(f, "REGISTEREDDISABILITYSAVINGSPLAN")
            }
            AccountType::Registerededucationsavingsplan => {
                write!(f, "REGISTEREDEDUCATIONSAVINGSPLAN")
            }
            AccountType::Registeredpensionplan => write!(f, "REGISTEREDPENSIONPLAN"),
            AccountType::Registeredretirementincomefund => {
                write!(f, "REGISTEREDRETIREMENTINCOMEFUND")
            }
            AccountType::Registeredretirementsavingsplan => {
                write!(f, "REGISTEREDRETIREMENTSAVINGSPLAN")
            }
            AccountType::Restrictedlifeincomefund => {
                write!(f, "RESTRICTEDLIFEINCOMEFUND")
            }
            AccountType::Restrictedlockedinsavingsplan => {
                write!(f, "RESTRICTEDLOCKEDINSAVINGSPLAN")
            }
            AccountType::Rollover => write!(f, "ROLLOVER"),
            AccountType::Roth => write!(f, "ROTH"),
            AccountType::Sarsep => write!(f, "SARSEP"),
            AccountType::Savings => write!(f, "SAVINGS"),
            AccountType::Shorttermdisability => write!(f, "SHORTTERMDISABILITY"),
            AccountType::Smbloan => write!(f, "SMBLOAN"),
            AccountType::Specifiedpensionplan => write!(f, "SPECIFIEDPENSIONPLAN"),
            AccountType::Studentloan => write!(f, "STUDENTLOAN"),
            AccountType::Taxable => write!(f, "TAXABLE"),
            AccountType::Taxfreesavingsaccount => write!(f, "TAXFREESAVINGSACCOUNT"),
            AccountType::Tda => write!(f, "TDA"),
            AccountType::Term => write!(f, "TERM"),
            AccountType::Trust => write!(f, "TRUST"),
            AccountType::Ugma => write!(f, "UGMA"),
            AccountType::Universallife => write!(f, "UNIVERSALLIFE"),
            AccountType::Utma => write!(f, "UTMA"),
            AccountType::Variableannuity => write!(f, "VARIABLEANNUITY"),
            AccountType::Wholelife => write!(f, "WHOLELIFE"),
        }
    }
}
impl std::str::FromStr for AccountType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "401A" => std::result::Result::Ok(AccountType::Variant401A),
            "401K" => std::result::Result::Ok(AccountType::Variant401K),
            "403B" => std::result::Result::Ok(AccountType::Variant403B),
            "529" => std::result::Result::Ok(AccountType::Variant529),
            "ANNUITY" => std::result::Result::Ok(AccountType::Annuity),
            "AUTOLOAN" => std::result::Result::Ok(AccountType::Autoloan),
            "BNPL" => std::result::Result::Ok(AccountType::Bnpl),
            "BROKERAGEPRODUCT" => std::result::Result::Ok(AccountType::Brokerageproduct),
            "CD" => std::result::Result::Ok(AccountType::Cd),
            "CHARGE" => std::result::Result::Ok(AccountType::Charge),
            "CHECKING" => std::result::Result::Ok(AccountType::Checking),
            "COMMERCIALDEPOSIT" => std::result::Result::Ok(AccountType::Commercialdeposit),
            "COMMERCIALINVESTMENT" => std::result::Result::Ok(AccountType::Commercialinvestment),
            "COMMERCIALLINEOFCREDIT" => {
                std::result::Result::Ok(AccountType::Commerciallineofcredit)
            }
            "COMMERCIALLOAN" => std::result::Result::Ok(AccountType::Commercialloan),
            "COVERDELL" => std::result::Result::Ok(AccountType::Coverdell),
            "CREDITCARD" => std::result::Result::Ok(AccountType::Creditcard),
            "DEFERREDPROFITSHARINGPLAN" => {
                std::result::Result::Ok(AccountType::Deferredprofitsharingplan)
            }
            "DEFINEDBENEFIT" => std::result::Result::Ok(AccountType::Definedbenefit),
            "DIGITALASSET" => std::result::Result::Ok(AccountType::Digitalasset),
            "DIGITALWALLET" => std::result::Result::Ok(AccountType::Digitalwallet),
            "ESCROW" => std::result::Result::Ok(AccountType::Escrow),
            "ESOP" => std::result::Result::Ok(AccountType::Esop),
            "FIRSTHOMESAVINGSACCOUNT" => {
                std::result::Result::Ok(AccountType::Firsthomesavingsaccount)
            }
            "FIXEDANNUITY" => std::result::Result::Ok(AccountType::Fixedannuity),
            "GUARDIAN" => std::result::Result::Ok(AccountType::Guardian),
            "HIGHINTERESTSAVINGSACCOUNT" => {
                std::result::Result::Ok(AccountType::Highinterestsavingsaccount)
            }
            "HOMEEQUITYLOAN" => std::result::Result::Ok(AccountType::Homeequityloan),
            "HOMELINEOFCREDIT" => std::result::Result::Ok(AccountType::Homelineofcredit),
            "INDIVIDUALPENSIONPLAN" => std::result::Result::Ok(AccountType::Individualpensionplan),
            "INSTALLMENT" => std::result::Result::Ok(AccountType::Installment),
            "INSTITUTIONALTRUST" => std::result::Result::Ok(AccountType::Institutionaltrust),
            "INVESTMENTACCOUNT" => std::result::Result::Ok(AccountType::Investmentaccount),
            "IRA" => std::result::Result::Ok(AccountType::Ira),
            "KEOGH" => std::result::Result::Ok(AccountType::Keogh),
            "LIFEINCOMEFUND" => std::result::Result::Ok(AccountType::Lifeincomefund),
            "LINEOFCREDIT" => std::result::Result::Ok(AccountType::Lineofcredit),
            "LOAN" => std::result::Result::Ok(AccountType::Loan),
            "LOCKEDINRETIREMENTACCOUNT" => {
                std::result::Result::Ok(AccountType::Lockedinretirementaccount)
            }
            "LOCKEDINRETIREMENTINCOMEFUND" => {
                std::result::Result::Ok(AccountType::Lockedinretirementincomefund)
            }
            "LOCKEDINRETIREMENTSAVINGSPLAN" => {
                std::result::Result::Ok(AccountType::Lockedinretirementsavingsplan)
            }
            "LONGTERMDISABILITY" => std::result::Result::Ok(AccountType::Longtermdisability),
            "MILITARYLOAN" => std::result::Result::Ok(AccountType::Militaryloan),
            "MONEYMARKET" => std::result::Result::Ok(AccountType::Moneymarket),
            "MORTGAGE" => std::result::Result::Ok(AccountType::Mortgage),
            "NONQUALIFIEDPLAN" => std::result::Result::Ok(AccountType::Nonqualifiedplan),
            "OTHERDEPOSIT" => std::result::Result::Ok(AccountType::Otherdeposit),
            "OTHERINVESTMENT" => std::result::Result::Ok(AccountType::Otherinvestment),
            "PERSONALLOAN" => std::result::Result::Ok(AccountType::Personalloan),
            "POOLEDREGISTEREDPENSIONPLAN" => {
                std::result::Result::Ok(AccountType::Pooledregisteredpensionplan)
            }
            "PREPAID" => std::result::Result::Ok(AccountType::Prepaid),
            "PRESCRIBEDREGISTEREDRETIREMENTINCOMEFUND" => {
                std::result::Result::Ok(AccountType::Prescribedregisteredretirementincomefund)
            }
            "REGISTEREDDISABILITYSAVINGSPLAN" => {
                std::result::Result::Ok(AccountType::Registereddisabilitysavingsplan)
            }
            "REGISTEREDEDUCATIONSAVINGSPLAN" => {
                std::result::Result::Ok(AccountType::Registerededucationsavingsplan)
            }
            "REGISTEREDPENSIONPLAN" => std::result::Result::Ok(AccountType::Registeredpensionplan),
            "REGISTEREDRETIREMENTINCOMEFUND" => {
                std::result::Result::Ok(AccountType::Registeredretirementincomefund)
            }
            "REGISTEREDRETIREMENTSAVINGSPLAN" => {
                std::result::Result::Ok(AccountType::Registeredretirementsavingsplan)
            }
            "RESTRICTEDLIFEINCOMEFUND" => {
                std::result::Result::Ok(AccountType::Restrictedlifeincomefund)
            }
            "RESTRICTEDLOCKEDINSAVINGSPLAN" => {
                std::result::Result::Ok(AccountType::Restrictedlockedinsavingsplan)
            }
            "ROLLOVER" => std::result::Result::Ok(AccountType::Rollover),
            "ROTH" => std::result::Result::Ok(AccountType::Roth),
            "SARSEP" => std::result::Result::Ok(AccountType::Sarsep),
            "SAVINGS" => std::result::Result::Ok(AccountType::Savings),
            "SHORTTERMDISABILITY" => std::result::Result::Ok(AccountType::Shorttermdisability),
            "SMBLOAN" => std::result::Result::Ok(AccountType::Smbloan),
            "SPECIFIEDPENSIONPLAN" => std::result::Result::Ok(AccountType::Specifiedpensionplan),
            "STUDENTLOAN" => std::result::Result::Ok(AccountType::Studentloan),
            "TAXABLE" => std::result::Result::Ok(AccountType::Taxable),
            "TAXFREESAVINGSACCOUNT" => std::result::Result::Ok(AccountType::Taxfreesavingsaccount),
            "TDA" => std::result::Result::Ok(AccountType::Tda),
            "TERM" => std::result::Result::Ok(AccountType::Term),
            "TRUST" => std::result::Result::Ok(AccountType::Trust),
            "UGMA" => std::result::Result::Ok(AccountType::Ugma),
            "UNIVERSALLIFE" => std::result::Result::Ok(AccountType::Universallife),
            "UTMA" => std::result::Result::Ok(AccountType::Utma),
            "VARIABLEANNUITY" => std::result::Result::Ok(AccountType::Variableannuity),
            "WHOLELIFE" => std::result::Result::Ok(AccountType::Wholelife),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// An instance of an account with full details
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[allow(non_camel_case_types, clippy::large_enum_variant)]
pub enum AccountWithDetails {
    AnnuityAccount(models::AnnuityAccount),
    LineOfCreditAccount(models::LineOfCreditAccount),
    LoanAccount(models::LoanAccount),
    DepositAccount(models::DepositAccount),
    DigitalWallet(models::DigitalWallet),
    InsuranceAccount(models::InsuranceAccount),
    InvestmentAccount(models::InvestmentAccount),
    LineOfCreditAccount1(models::LineOfCreditAccount),
    LoanAccount2(models::LoanAccount),
}
impl validator::Validate for AccountWithDetails {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        match self {
            Self::AnnuityAccount(v) => v.validate(),
            Self::LineOfCreditAccount(v) => v.validate(),
            Self::LoanAccount(v) => v.validate(),
            Self::DepositAccount(v) => v.validate(),
            Self::DigitalWallet(v) => v.validate(),
            Self::InsuranceAccount(v) => v.validate(),
            Self::InvestmentAccount(v) => v.validate(),
            Self::LineOfCreditAccount1(v) => v.validate(),
            Self::LoanAccount2(v) => v.validate(),
        }
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a AccountWithDetails value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for AccountWithDetails {
    type Err = serde_json::Error;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        serde_json::from_str(s)
    }
}
impl From<models::AnnuityAccount> for AccountWithDetails {
    fn from(value: models::AnnuityAccount) -> Self {
        Self::AnnuityAccount(value)
    }
}
impl From<models::DepositAccount> for AccountWithDetails {
    fn from(value: models::DepositAccount) -> Self {
        Self::DepositAccount(value)
    }
}
impl From<models::DigitalWallet> for AccountWithDetails {
    fn from(value: models::DigitalWallet) -> Self {
        Self::DigitalWallet(value)
    }
}
impl From<models::InsuranceAccount> for AccountWithDetails {
    fn from(value: models::InsuranceAccount) -> Self {
        Self::InsuranceAccount(value)
    }
}
impl From<models::InvestmentAccount> for AccountWithDetails {
    fn from(value: models::InvestmentAccount) -> Self {
        Self::InvestmentAccount(value)
    }
}
/// An optionally paginated array of accounts
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct Accounts {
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
    /// An array of accounts with entity types dependent on the account type (deposit, investment, loan, line of credit, annuity, insurance, commercial, or digital wallet)
    #[serde(rename = "accounts")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<models::AccountWithDetails>>,
}
impl Accounts {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> Accounts {
        Accounts {
            page: None,
            links: None,
            accounts: None,
        }
    }
}
/// Converts the Accounts value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for Accounts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a Accounts value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for Accounts {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub page: Vec<models::PageMetadata>,
            pub links: Vec<models::PageMetadataLinks>,
            pub accounts: Vec<Vec<models::AccountWithDetails>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing Accounts".to_string(),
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
                    "accounts" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in Accounts"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing Accounts".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(Accounts {
            page: intermediate_rep.page.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
            accounts: intermediate_rep.accounts.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<Accounts>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<Accounts>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for Accounts - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<Accounts> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <Accounts as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into Accounts - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// Indicates whether a customer is present and has requested the operation (USER), or if a batch job has requested the operation (BATCH)
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum ActorType {
    #[serde(rename = "BATCH")]
    Batch,
    #[serde(rename = "USER")]
    User,
}
impl validator::Validate for ActorType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for ActorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            ActorType::Batch => write!(f, "BATCH"),
            ActorType::User => write!(f, "USER"),
        }
    }
}
