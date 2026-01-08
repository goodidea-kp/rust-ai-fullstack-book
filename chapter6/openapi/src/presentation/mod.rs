/*!
Presentation layer (adapters)

- Purpose: HTTP/transport adapters and controllers.
- This module re-exports the generated Axum server adapter under `presentation::http`.
*/

#[cfg(feature = "server")]
pub use crate::server as http;
