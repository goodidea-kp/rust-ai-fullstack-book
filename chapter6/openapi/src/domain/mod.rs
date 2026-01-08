/*!
Domain layer

- Purpose: Enterprise business objects (entities, value objects, aggregates).
- Notes: Keep this layer free of framework dependencies. No DB, HTTP, or async runtimes.
- In S1.1+ we will introduce Account domain modeling and builders as appropriate.
*/

pub mod account;
pub mod repository;
pub mod service;
