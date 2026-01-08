// This file was auto-split by scripts/split_models.
// The actual definitions live under src/models/ as Rust modules.

#![allow(unused_qualifications)]
lazy_static::lazy_static! {
    static ref RE_ACCOUNT_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_ACCOUNT_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_ACCOUNTPAYMENTNETWORK_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_ACCOUNTPAYMENTNETWORK_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_ANNUITYACCOUNT_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_ANNUITYACCOUNT_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_BUYNOWPAYLATERACCOUNT_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_BUYNOWPAYLATERACCOUNT_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_COMMERCIALACCOUNT_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_COMMERCIALACCOUNT_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_DEPOSITACCOUNT_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_DEPOSITACCOUNT_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_DIGITALWALLET_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_DIGITALWALLET_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_INSURANCEACCOUNT_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_INSURANCEACCOUNT_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_INVESTMENTACCOUNT_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_INVESTMENTACCOUNT_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_LINEOFCREDITACCOUNT_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_LINEOFCREDITACCOUNT_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_LOANACCOUNT_BANK_INSTITUTION_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{3}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_LOANACCOUNT_BANK_TRANSIT_ID : regex::Regex =
    regex::Regex::new(r"^[0-9]{5}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_TELEPHONENUMBER_COUNTRY : regex::Regex =
    regex::Regex::new(r"^\\+?[1-9][0-9]{0,2}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_TELEPHONENUMBER_NUMBER : regex::Regex = regex::Regex::new(r"\\d+")
    .unwrap();
}
lazy_static::lazy_static! {
    static ref RE_TELEPHONENUMBERPLUSEXTENSION_COUNTRY : regex::Regex =
    regex::Regex::new(r"^\\+?[1-9][0-9]{0,2}$").unwrap();
}
lazy_static::lazy_static! {
    static ref RE_TELEPHONENUMBERPLUSEXTENSION_NUMBER : regex::Regex =
    regex::Regex::new(r"\\d+").unwrap();
}
#[cfg(feature = "server")]
use crate::header;
use crate::{models, types::*};
use http::HeaderValue;
use validator::Validate;

mod part_001;
mod part_002;
mod part_003;
mod part_004;
mod part_005;
mod part_006;
mod part_007;
mod part_008;
mod part_009;
mod part_010;
mod part_011;
mod part_012;
mod part_013;
mod part_014;
mod part_015;
mod part_016;
mod part_017;
mod part_018;
mod part_019;
mod part_020;
mod part_021;
mod part_022;
mod part_023;
mod part_024;
mod part_025;
mod part_026;
mod part_027;
mod part_028;
mod part_029;
mod part_030;
mod part_031;
mod part_032;
mod part_033;
pub use part_001::*;
pub use part_002::*;
pub use part_003::*;
pub use part_004::*;
pub use part_005::*;
pub use part_006::*;
pub use part_007::*;
pub use part_008::*;
pub use part_009::*;
pub use part_010::*;
pub use part_011::*;
pub use part_012::*;
pub use part_013::*;
pub use part_014::*;
pub use part_015::*;
pub use part_016::*;
pub use part_017::*;
pub use part_018::*;
pub use part_019::*;
pub use part_020::*;
pub use part_021::*;
pub use part_022::*;
pub use part_023::*;
pub use part_024::*;
pub use part_025::*;
pub use part_026::*;
pub use part_027::*;
pub use part_028::*;
pub use part_029::*;
pub use part_030::*;
pub use part_031::*;
pub use part_032::*;
pub use part_033::*;
