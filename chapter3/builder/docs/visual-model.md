# Visual Model: Person and PersonBuilder

This document provides a visual, high-level understanding of the Person data model and its Builder, focusing on chaining, helper methods, repeatable builds, and error handling.

## 1) Components

- Person: Immutable data object owning its fields.
- PersonBuilder: Mutable staging object with optional fields and chainable setters.
- BuildError: Enumerates missing required data at build time.

```text
┌──────────────────┐        builds        ┌──────────────────────────────┐
│  PersonBuilder   │ ───────────────────▶ │           Person             │
│------------------│                      │------------------------------│
│ first_name: Opt  │                      │ first_name: String           │
│ last_name:  Opt  │                      │ last_name:  String           │
│ phone:      Opt  │                      │ phone:      Option<String>   │
│ date_of_birth:Opt│                      │ date_of_birth: time::Date    │
│ last_login_ts:Opt│                      │ last_login_ts: Option<DateTime>│
└──────────────────┘                      └──────────────────────────────┘
         │
         │ on invalid required fields
         ▼
┌──────────────────┐
│   BuildError     │
│ MissingFirstName │
│ MissingLastName  │
│ MissingDateOfBirth │
└──────────────────┘
```

## 2) Data Model

- Person
  - first_name: String
  - last_name: String
  - phone: Option<String>
  - date_of_birth: time::Date
  - last_login_timestamp: Option<time::OffsetDateTime>

- PersonBuilder
  - first_name: Option<String>
  - last_name: Option<String>
  - phone: Option<String>
  - date_of_birth: Option<time::Date>
  - last_login_timestamp: Option<time::OffsetDateTime>

## 3) Typical Usage (chained and conditional)

```rust
use time::{Date, Month};

let mut builder = Person::builder()
    .first_name("Jane")
    .last_name("Smith")
    .date_of_birth(Date::from_calendar_date(1990, Month::January, 1).unwrap());

// conditional population
if let Some(phone) = get_phone_number() {
    builder.phone(phone);
}

// repeatable builds from the same builder state
let clones = vec![builder.build().unwrap(), builder.build().unwrap(), builder.build().unwrap()];
```

## 4) Sequence Diagram (build flow)

```mermaid
sequenceDiagram
    participant C as Caller
    participant B as PersonBuilder
    participant P as Person

    C->>B: new()
    C->>B: first_name("Jane")
    C->>B: last_name("Smith")
    C->>B: date_of_birth(Date)
    alt optional fields present
        C->>B: phone("123-456")
        C->>B: last_login_timestamp(ts)
    end
    C->>B: build()
    B-->>C: Result<Person, BuildError> (Ok)
    C->>B: build()
    B-->>C: Result<Person, BuildError> (Ok)
```

- Note: build() is non-consuming and can be called multiple times. Owned Strings are cloned at build time; value types move/copy cheaply.

## 5) Builder State and Transitions

```mermaid
stateDiagram-v2
    [*] --> Empty
    Empty --> PartiallyPopulated: setters called
    PartiallyPopulated --> Ready: required fields present
    Ready --> Built: build()
    Built --> Ready: builder remains usable (non-consuming build)
    PartiallyPopulated --> Error: build() without required fields
```

Required fields: first_name, last_name, date_of_birth.

## 6) Error Handling Matrix

- MissingFirstName → first_name not set
- MissingLastName → last_name not set
- MissingDateOfBirth → date_of_birth not set

On error, build() returns Err(BuildError::…); no Person is created.

## 7) Memory and Ownership (at a glance)

- Builder holds Option<T> for each field to allow partial population without lifetimes.
- Person owns final data; no references to builder, ensuring independent lifetime.
- Strings are cloned only at build; time types are small values and cheap to move/copy.
- See docs/memory_management.md for detailed rationale.

## 8) API Surface Summary

- Person::builder() -> PersonBuilder
- PersonBuilder::new() -> Self
- Chainable setters (return &mut Self):
  - first_name<S: Into<String>>(S)
  - last_name<S: Into<String>>(S)
  - phone<S: Into<String>>(S)
  - phone_none(), phone_option(Option<String>)
  - date_of_birth(time::Date)
  - date_of_birth_from_ymd(i32, time::Month, u8)
  - last_login_timestamp(time::OffsetDateTime)
  - last_login_timestamp_none(), last_login_timestamp_option(Option<time::OffsetDateTime>)
- PersonBuilder::build(&self) -> Result<Person, BuildError>
