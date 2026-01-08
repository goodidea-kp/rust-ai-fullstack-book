# Builder Pattern

S1.0 - Add required dependency to Cargo.toml like 'time'. Create a struct based on Example 1. 

## Example 1:
pub struct Person{
       pub first_name: String,
       pub last_name: String,
       pub phone: Option<String>,
       pub date_of_birth: time::Date,
       pub last_login_timestamp: Option<time::OffsetDateTime>
}

S1.1 - Create a builder for the Person struct with the following requirements: the builder must be 'chained', 
       equipped with helper methods and item-like methods, allow repetitions on the 'build' method, and expose the 'builder' variable for conditional population. 
       Consider using a clean memory management. Use Example2 as a reference.
## Example 2:
      let person = PersonBuilder::new()
          .first_name("John")
          .last_name("Doe")
          .phone("123-456-7890")
          .date_of_birth(time::Date::from_calendar_date(1990, time::Month::January, 1).unwrap())
          .build();

      let builder = PersonBuilder::new()
          .first_name("Jane")
          .last_name("Smith");
      if let Some(phone) = get_phone_number() {
          builder.phone(phone);
      }
      let my_clones = vec![builder.build(),builder.build(),builder.build()];


S1.2 - explain why a chosen memory management strategy is best suited for this implementation.