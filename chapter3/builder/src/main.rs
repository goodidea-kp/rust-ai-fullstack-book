#[derive(Debug)]
pub struct Person{
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub date_of_birth: time::Date,
    pub last_login_timestamp: Option<time::OffsetDateTime>,
}

// Builder pattern for Person
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    MissingFirstName,
    MissingLastName,
    MissingDateOfBirth,
}

#[derive(Debug, Default, Clone)]
pub struct PersonBuilder {
    // Owned data stored as Options to allow partial population.
    // Ownership is moved into Person during build via clone,
    // enabling repeatable calls to build() without consuming the builder.
    first_name: Option<String>,
    last_name: Option<String>,
    phone: Option<String>,
    date_of_birth: Option<time::Date>,
    last_login_timestamp: Option<time::OffsetDateTime>,
}

impl PersonBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    // Chained setters (take &mut self and return &mut Self)

    pub fn first_name<S: Into<String>>(&mut self, first_name: S) -> &mut Self {
        self.first_name = Some(first_name.into());
        self
    }

    pub fn last_name<S: Into<String>>(&mut self, last_name: S) -> &mut Self {
        self.last_name = Some(last_name.into());
        self
    }

    pub fn phone<S: Into<String>>(&mut self, phone: S) -> &mut Self {
        self.phone = Some(phone.into());
        self
    }

    // Item-like convenience for Option fields
    pub fn phone_none(&mut self) -> &mut Self {
        self.phone = None;
        self
    }

    pub fn phone_option(&mut self, phone: Option<String>) -> &mut Self {
        self.phone = phone;
        self
    }

    pub fn date_of_birth(&mut self, dob: time::Date) -> &mut Self {
        self.date_of_birth = Some(dob);
        self
    }

    // Helper method: construct date from components
    pub fn date_of_birth_from_ymd(&mut self, year: i32, month: time::Month, day: u8) -> &mut Self {
        let dob = time::Date::from_calendar_date(year, month, day)
            .expect("invalid date supplied to date_of_birth_from_ymd");
        self.date_of_birth = Some(dob);
        self
    }

    pub fn last_login_timestamp(&mut self, ts: time::OffsetDateTime) -> &mut Self {
        self.last_login_timestamp = Some(ts);
        self
    }

    pub fn last_login_timestamp_none(&mut self) -> &mut Self {
        self.last_login_timestamp = None;
        self
    }

    pub fn last_login_timestamp_option(&mut self, ts: Option<time::OffsetDateTime>) -> &mut Self {
        self.last_login_timestamp = ts;
        self
    }

    // Repeatable build that does not consume the builder
    pub fn build(&self) -> Result<Person, BuildError> {
        // Owned Strings are cloned here to allow repeatable builds
        let first_name = self.first_name.clone().ok_or(BuildError::MissingFirstName)?;
        let last_name = self.last_name.clone().ok_or(BuildError::MissingLastName)?;
        // time::Date is a small value type; copy is cheap
        let date_of_birth = match self.date_of_birth {
            Some(d) => d,
            None => return Err(BuildError::MissingDateOfBirth),
        };

        Ok(Person{
            first_name,
            last_name,
            phone: self.phone.clone(),
            date_of_birth,
            last_login_timestamp: self.last_login_timestamp.clone(),
        })
    }
}

impl Person {
    // Convenience constructor for the builder
    pub fn builder() -> PersonBuilder {
        PersonBuilder::new()
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::{Date, Month, OffsetDateTime};

    fn sample_dob() -> Date {
        Date::from_calendar_date(1990, Month::January, 1).unwrap()
    }

    #[test]
    fn build_success_minimal_required_fields() {
        let mut builder = Person::builder();
        builder
            .first_name("John")
            .last_name("Doe")
            .date_of_birth(sample_dob());
        let person = builder.build().expect("should build successfully");
        assert_eq!(person.first_name, "John");
        assert_eq!(person.last_name, "Doe");
        assert!(person.phone.is_none());
        assert_eq!(person.date_of_birth, sample_dob());
        assert!(person.last_login_timestamp.is_none());
    }

    #[test]
    fn helper_and_option_methods_work() {
        let ts = OffsetDateTime::from_unix_timestamp(0).unwrap();
        let mut builder = Person::builder();
        builder
            .first_name("Alice")
            .last_name("Smith")
            .date_of_birth_from_ymd(1985, Month::May, 23)
            .phone("123-456")
            .last_login_timestamp(ts)
            .phone_none()
            .phone_option(Some("999-999".to_string()));
        let person = builder.build().expect("should build successfully");
        assert_eq!(person.phone.as_deref(), Some("999-999"));
        assert_eq!(person.last_login_timestamp, Some(ts));
        let expected_dob = Date::from_calendar_date(1985, Month::May, 23).unwrap();
        assert_eq!(person.date_of_birth, expected_dob);
    }

    #[test]
    fn repeatable_build_produces_equivalent_people() {
        let mut builder = Person::builder();
        builder
            .first_name("Jane")
            .last_name("Doe")
            .date_of_birth(sample_dob())
            .phone("555-0000");
        let p1 = builder.build().expect("first build ok");
        let p2 = builder.build().expect("second build ok");
        let p3 = builder.build().expect("third build ok");

        assert_eq!(p1.first_name, p2.first_name);
        assert_eq!(p1.last_name, p2.last_name);
        assert_eq!(p1.phone, p2.phone);
        assert_eq!(p1.date_of_birth, p2.date_of_birth);
        assert_eq!(p1.last_login_timestamp, p2.last_login_timestamp);

        assert_eq!(p2.first_name, p3.first_name);
        assert_eq!(p2.last_name, p3.last_name);
        assert_eq!(p2.phone, p3.phone);
        assert_eq!(p2.date_of_birth, p3.date_of_birth);
        assert_eq!(p2.last_login_timestamp, p3.last_login_timestamp);
    }

    #[test]
    fn error_when_missing_first_name() {
        let mut builder = Person::builder();
        builder
            .last_name("Doe")
            .date_of_birth(sample_dob());
        let err = builder.build().unwrap_err();
        assert_eq!(err, BuildError::MissingFirstName);
    }

    #[test]
    fn error_when_missing_last_name() {
        let mut builder = Person::builder();
        builder
            .first_name("John")
            .date_of_birth(sample_dob());
        let err = builder.build().unwrap_err();
        assert_eq!(err, BuildError::MissingLastName);
    }

    #[test]
    fn error_when_missing_date_of_birth() {
        let mut builder = Person::builder();
        builder
            .first_name("John")
            .last_name("Doe");
        let err = builder.build().unwrap_err();
        assert_eq!(err, BuildError::MissingDateOfBirth);
    }
}
