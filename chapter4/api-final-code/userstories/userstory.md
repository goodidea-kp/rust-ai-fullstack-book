# REST API for FDX standard 

S1.0 - Scuffle project structure according to Clean Code Architecture principles. Consider the existing folder structure as a starting point.
       I used openapi-generator to generate the server code with axum-server.

S1.1 - Start implementation of the model for Account entity and dependent entities. Use the builder pattern if it makes sense. Consider 
       Rust memory management as 'Move semantics' and internal mutability using '&mut self'. As an initial source of data, use existing data from models.rs
       All entities are not going to be persisted in the database, instead of it will store in Postgres. 
S1.2 - create a DB schema for the model. Add 'refinery' v.0.8.16 crate to Cargo.toml. Generate migrations files.

S1.3 - create a docker-compose.yml file to run Postgres.

S1.4 - add test in containers for Postgres using 'testcontainers' crate v.0.26.0

S1.5 - Add tests for the model and cover use cases from REST API.

S2.0 - Add a repository layer based on exposed endpoints from accounts_information.rs.
       Keep naming conventions per Clean Code Architecture principles.
       Use sqlx crate to connect to Postgres.
       Add required dependencies to Cargo.toml.
S2.1 - Add Postgres support as DB to store data. 

S2.2 - Add tests for the repository. 

S3.0 - Add a service layer based on the repository.
       Keep naming conventions per Clean Code Architecture principles. Consider existing code from accounts_information.rs.
       Add required dependencies to Cargo.toml. As navigation to implementation point use comments '// TODO: Implement your logic here'
S3.1 - Add tests for the service. 

S3.2 - Propose improvements layer by layer and ask for my permission to implement.