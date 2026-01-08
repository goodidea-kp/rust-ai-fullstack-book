# Memory Management Strategy for Person and PersonBuilder

This document explains why the chosen ownership and memory management strategy for `Person` and `PersonBuilder` is well-suited for this project and the Example 2 usage pattern.

## Summary of the Approach

- Person owns its data:
  - first_name, last_name: String (heap-allocated, owned)
  - phone: Option<String>
  - date_of_birth: time::Date (small value type)
  - last_login_timestamp: Option<time::OffsetDateTime> (value type)
- PersonBuilder stores partially populated, owned values as Option<T>.
- Setters take &mut self and return &mut Self for chained, ergonomic building.
- build(&self) returns Result<Person, BuildError> and does not consume the builder, allowing repeatable builds.
- Cloning is deferred to build time and minimized to only what’s necessary.

## Ownership Model

- The builder is a staging object holding owned Options:
  - This avoids lifetimes/borrowing across API boundaries and keeps the builder easy to pass around and mutate.
  - Callers can set fields in any order and conditionally, then materialize a Person.
- Person fully owns its final data:
  - Simplifies reasoning about lifetimes—Person outlives the builder without references to it.

## Why &mut self Setters and Non-Consuming build()

- &mut self + &mut Self setters are idiomatic for builders in Rust and support chained calls:
  - Example: builder.first_name("John").last_name("Doe").date_of_birth(dob)
- The builder is not consumed by build(&self):
  - Allows repeatable builds and sharing a partially populated builder across multiple outputs.
  - Only at build time do we clone owned Strings (and copy/clone value types) to construct each Person.
  - This is exactly what Example 2 requires: cloning multiple Persons from the same builder state.

## Strings: Owned and Cloned at Build vs Borrowing &'a str

- Using owned String in Person:
  - Person should be self-contained and not depend on external lifetimes.
  - Avoids forcing the caller to manage lifetimes for &'a str references.
- Cloning at build time:
  - first_name/last_name are cloned from the builder’s Options only when creating a Person.
  - This keeps the common path ergonomic and allows repeatable build calls.
- Alternative (borrowing):
  - Exposing &'a str would require lifetimes on Person/PersonBuilder and tie Person’s lifetime to the builder or original data source—undesirable for this use case.

## time::Date and time::OffsetDateTime Efficiency

- time::Date and time::OffsetDateTime are value types designed to be efficiently moved/copied/cloned.
- For date_of_birth (Date):
  - Small value; move/copy is cheap, no heap allocation.
- For last_login_timestamp (Option<OffsetDateTime>):
  - Also a value type; cloning/moving is cheap relative to heap-allocated strings.

## Alternatives and Trade-offs

- Borrowing with lifetimes:
  - Pros: avoid String clones.
  - Cons: complicates API with lifetimes, couples Person’s lifetime to inputs; conflicts with repeatable builds and general ergonomics.
- Rc/Arc:
  - Pros: share data without cloning content.
  - Cons: unnecessary overhead and shared-ownership complexity for simple, short-lived data; no need for thread-safe sharing or aliasing guarantees here.
- Interior mutability (Cell/RefCell):
  - Pros: mutate through shared references.
  - Cons: runtime checks and semantic complexity without benefit; builder mutation already uses &mut self which is safe and clear.
- Consuming builder on build:
  - Pros: avoid cloning in some designs.
  - Cons: breaks Example 2 (repeatable build), reduces flexibility for reproducing multiple Persons from a template.

## Example (aligned with Example 2)

```rust
let mut builder = Person::builder()
    .first_name("Jane")
    .last_name("Smith");

// Conditionally populate:
if let Some(phone) = maybe_phone_number() {
    builder.phone(phone);
}

// Repeatable builds from the same builder state
let people = vec![
    builder.build().expect("valid person"),
    builder.build().expect("valid person"),
    builder.build().expect("valid person"),
];
```

- The builder remains usable after each build.
- Strings are cloned only at build; value types move/copy cheaply.
- The builder variable is explicitly exposed and can be conditionally populated.

## Conclusion

This strategy maximizes ergonomics and correctness:
- Clear ownership: Person owns its data; the builder is a temporary, mutable staging area.
- Minimal cloning: only at build and only for Strings.
- Performance-friendly: time’s value types are cheap to move/copy/clone.
- API simplicity: no lifetimes, no shared-ownership complexity, supports repeatable builds and conditional population as required.
