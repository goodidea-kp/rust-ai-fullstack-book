/*!
Service (Use Case) layer

- Purpose: Orchestrate application use cases decoupled from infrastructure.
- Depends on domain repository traits; returns domain entities.
*/

pub mod account_service;

pub use account_service::{
    AccountService, DefaultAccountService, DynAccountService, NoopAccountService,
};
