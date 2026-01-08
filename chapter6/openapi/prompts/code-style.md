# Code Style Guide

Based on Felienne Hermans' research on programmer cognition and Rust best practices.

## Core Principles from "The Programmer's Brain"

### 1. Optimize for Reading, Not Writing
Code is read 10x more than it's written. Every character matters for comprehension.

### 2. Reduce Cognitive Load
The brain's working memory can hold ~7 items. Don't waste slots on cryptic names.

### 3. Make Intent Explicit
Names should reveal purpose without requiring the reader to hold context in their head.

### 4. Minimize Beacon Searching
Readers scan for "beacons" (recognizable patterns). Clear names are better beacons than single letters.

## Naming Conventions

### NEVER Use Single-Letter Variable Names

**This is a hard rule with very limited exceptions.**

Single-letter variables force readers to:
- Keep mental mappings in working memory
- Scroll back to find context
- Guess meaning from usage

**DON'T:**
```rust
let b = get_balance();
let u = fetch_user();
let c = calculate_cost(u, b);
let t = SystemTime::now();
let r = make_request();
let s = "hello";
let i = 0;
let n = items.len();
```

**DO:**
```rust
let balance = get_balance();
let user = fetch_user();
let total_cost = calculate_cost(user, balance);
let timestamp = SystemTime::now();
let response = make_request();
let greeting = "hello";
let index = 0;
let item_count = items.len();
```

### Extremely Limited Exceptions to Single-Letter Rule

Only acceptable in these narrow contexts:

1. **Very short closures (1-2 lines) with obvious context:**
```rust
// Acceptable - x is clearly each number in the iterator
let doubled: Vec<_> = numbers.iter().map(|x| x * 2).collect();

// Better - still prefer descriptive names when not obvious
let doubled: Vec<_> = numbers.iter().map(|num| num * 2).collect();
```

2. **Mathematical formulas where letters match domain notation:**
```rust
// Acceptable for geometric calculations matching standard notation
fn distance(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    (dx * dx + dy * dy).sqrt()
}
```

3. **Generic type parameters (by convention):**
```rust
// Standard Rust conventions
struct Container<T> { value: T }
fn map<T, U>(item: T, f: impl Fn(T) -> U) -> U
```

**When in doubt, use a full name. Always.**

### Generic Variable Naming Guidelines

#### Loop Variables Must Be Descriptive

**DON'T:**
```rust
for i in 0..users.len() {
    process(users[i]);
}

for (i, u) in users.iter().enumerate() {
    println!("{}: {}", i, u.name);
}
```

**DO:**
```rust
for user_index in 0..users.len() {
    process(users[user_index]);
}

for (index, user) in users.iter().enumerate() {
    println!("{}: {}", index, user.name);
}

// Or better, avoid indices when possible
for user in &users {
    process(user);
}
```

#### Iterators and Temporaries Need Names Too

**DON'T:**
```rust
let x = users.iter().filter(|u| u.is_active());
let y = x.map(|u| u.email.clone());
let z: Vec<_> = y.collect();
```

**DO:**
```rust
let active_users = users.iter().filter(|user| user.is_active());
let user_emails = active_users.map(|user| user.email.clone());
let email_list: Vec<_> = user_emails.collect();

// Or chain with clear intermediate meaning
let email_list: Vec<_> = users
    .iter()
    .filter(|user| user.is_active())
    .map(|user| user.email.clone())
    .collect();
```

### Use Full, Descriptive Names

**DON'T:**
```rust
let usr = get_u();
let amt = calc_a(usr);
let cfg = load_cfg();
let db = connect();
let req = parse_req();
let resp = mk_resp();
```

**DO:**
```rust
let user = get_user();
let total_amount = calculate_total_amount(user);
let config = load_config();
let database = connect_to_database();
let request = parse_request();
let response = create_response();
```

### Avoid Abbreviations

Only use widely-known abbreviations (HTML, URL, API, ID, HTTP, JSON, XML, SQL).

**DON'T:**
```rust
proc_req()    // process_request
init_cfg()    // initialize_config
chk_val()     // check_validation
get_usr_prfl() // get_user_profile
calc_tot()    // calculate_total
fn_usr()      // find_user
```

**DO:**
```rust
process_request()
initialize_config()
check_validation()
get_user_profile()
calculate_total()
find_user()
```

### Use Pronounceable Names

If you can't say it in conversation with a teammate, don't use it.

**DON'T:**
```rust
let usrxfdt = ...;    // "user x f d t"?
let genymdhms = ...;  // "gen y m d h m s"?
let prcssr = ...;     // "p r c s s r"?
```

**DO:**
```rust
let user_transfer_data = ...;
let generated_timestamp = ...;
let processor = ...;
```

### Boolean Names Should Form Questions

**DON'T:**
```rust
let authenticated;
let valid;
let active;
let enabled;
let admin;
```

**DO:**
```rust
let is_authenticated;
let is_valid;
let is_active;
let is_enabled;
let is_admin;
// or
let has_permission;
let can_edit;
let should_retry;
```

### Function Names Should Be Verbs

**DON'T:**
```rust
fn user() -> User
fn data() -> Data
fn response() -> Response
fn validation() -> bool
```

**DO:**
```rust
fn get_user() -> User
fn fetch_data() -> Data
fn create_response() -> Response
fn validate_input() -> bool
```

### Use Domain-Specific Language

Names should reflect business domain, not implementation details.

**DON'T:**
```rust
fn insert_db_record()
fn update_cache_entry()
fn serialize_to_json()
```

**DO:**
```rust
fn save_user()
fn update_user_profile()
fn export_user_data()
```

## Function Design

### Keep Functions Short

**Target:** 5-15 lines
**Maximum:** 25 lines

If longer, extract smaller functions with descriptive names.

### Single Responsibility Principle

Each function does one thing well.

**DON'T:**
```rust
fn process_user(id: i32) -> Result<()> {
    let user = db.fetch(id)?;
    if user.email.is_empty() { return Err(Error::Invalid); }
    let perms = calc_perms(&user)?;
    db.update_perms(user.id, perms)?;
    email::send(&user.email, "Welcome")?;
    log::info("User processed: {}", user.id);
    cache.invalidate(user.id);
    Ok(())
}
```

**DO:**
```rust
fn process_user(id: i32) -> Result<()> {
    let user = fetch_and_validate_user(id)?;
    grant_user_permissions(&user)?;
    notify_user_by_email(&user)?;
    log_user_activity(&user)?;
    invalidate_user_cache(&user)?;
    Ok(())
}
```

### Limit Function Parameters

**Maximum:** 3 parameters

If more needed, use a struct/config object.

**DON'T:**
```rust
fn create_user(
    name: String,
    email: String,
    age: i32,
    role: String,
    dept: String,
    manager: String,
    location: String
) -> User
```

**DO:**
```rust
struct CreateUserRequest {
    name: String,
    email: String,
    age: i32,
    role: String,
    department: String,
    manager: String,
    location: String,
}

fn create_user(request: CreateUserRequest) -> User
```

### No Deep Nesting

**Maximum nesting level:** 2

Use early returns and guard clauses.

**DON'T:**
```rust
fn process(data: Option<Data>) -> Result<()> {
    if let Some(d) = data {
        if d.is_valid() {
            if d.has_permission() {
                if d.is_ready() {
                    // deeply nested work
                }
            }
        }
    }
    Ok(())
}
```

**DO:**
```rust
fn process(data: Option<Data>) -> Result<()> {
    let data = data.ok_or(Error::NoData)?;

    if !data.is_valid() {
        return Err(Error::Invalid);
    }
    if !data.has_permission() {
        return Err(Error::Forbidden);
    }
    if !data.is_ready() {
        return Err(Error::NotReady);
    }

    // work at top level
    Ok(())
}
```

## Rust-Specific Guidelines

### Prefer Explicit Types in Signatures

**DON'T:**
```rust
pub fn process(data: impl Serialize) -> impl Future<Output = Result<Response>>
```

**DO:**
```rust
pub fn process(data: RequestData) -> BoxFuture<'static, Result<Response>>
// or
pub async fn process(data: RequestData) -> Result<Response>
```

### Use Type Aliases for Complex Types

**DON'T:**
```rust
fn handler() -> Pin<Box<dyn Future<Output = Result<Response, Error>> + Send>>
```

**DO:**
```rust
type HandlerFuture = Pin<Box<dyn Future<Output = Result<Response, Error>> + Send>>;

fn handler() -> HandlerFuture
```

### Leverage Newtype Pattern

Make invalid states unrepresentable.

**DON'T:**
```rust
fn send_email(email: String) -> Result<()>
// Any string can be passed, even invalid emails
```

**DO:**
```rust
struct ValidatedEmail(String);

impl ValidatedEmail {
    fn new(email: String) -> Result<Self, ValidationError> {
        // validate email format
        Ok(Self(email))
    }
}

fn send_email(email: ValidatedEmail) -> Result<()>
// Only validated emails can be passed
```

### Use Enums for State

**DON'T:**
```rust
struct User {
    status: String,  // "active", "suspended", "deleted"?
    deleted_at: Option<DateTime>,
    suspension_reason: Option<String>,
}
```

**DO:**
```rust
enum UserStatus {
    Active,
    Suspended { reason: String, until: DateTime },
    Deleted { deleted_at: DateTime },
}

struct User {
    status: UserStatus,
}
```

### Avoid unwrap() and expect() in Production Code

**DON'T:**
```rust
let user = db.get_user(id).unwrap();
let config = load_config().expect("config must exist");
```

**DO:**
```rust
let user = db.get_user(id)?;
let config = load_config()
    .map_err(|e| Error::Config(format!("Failed to load config: {}", e)))?;
```

### Use Descriptive Error Context

**DON'T:**
```rust
db.fetch_user(id).map_err(|e| Error::Database(e))?
```

**DO:**
```rust
db.fetch_user(id)
    .map_err(|e| Error::Database(format!("Failed to fetch user {}: {}", id, e)))?
```

### Pattern Matching Should Be Exhaustive

**DON'T:**
```rust
match status {
    Status::Active => process(),
    _ => {}  // Silent failure for all other cases
}
```

**DO:**
```rust
match status {
    Status::Active => process(),
    Status::Suspended => handle_suspended(),
    Status::Deleted => Err(Error::UserDeleted),
}
```

### Use `#[must_use]` for Important Results

```rust
#[must_use = "transaction must be committed or rolled back"]
pub struct Transaction { ... }

#[must_use = "iterator is lazy and does nothing unless consumed"]
pub fn process_items(&self) -> impl Iterator<Item = ProcessedItem>
```

### Prefer Iterators Over Index Loops

**DON'T:**
```rust
for i in 0..items.len() {
    process(&items[i]);
}
```

**DO:**
```rust
for item in &items {
    process(item);
}
```

### Use `?` Instead of Manual Match

**DON'T:**
```rust
let user = match db.get_user(id) {
    Ok(u) => u,
    Err(e) => return Err(e.into()),
};
```

**DO:**
```rust
let user = db.get_user(id)?;
```

## Code Organization

### Module Structure

```rust
// Consistent ordering:
// 1. Module-level documentation
// 2. Imports (grouped: std, external crates, internal crates, current crate)
// 3. Constants
// 4. Type definitions (structs, enums)
// 5. Trait implementations
// 6. Public functions
// 7. Private functions
// 8. Tests module

use std::collections::HashMap;

use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};

use crate::database::Database;
use crate::error::Error;

const MAX_RETRIES: u32 = 3;

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: i32,
    pub name: String,
}

// ... rest of module
```

### File Size Limits

**Target:** 200-300 lines
**Maximum:** 500 lines

Split larger files by responsibility into separate modules.

### Group Related Code Together

Keep related functions, types, and constants close to each other.

## Comments and Documentation

### Comment Why, Not What

**DON'T:**
```rust
// Increment counter
counter += 1;

// Loop through users
for user in users { ... }
```

**DO:**
```rust
// Account for zero-indexed array in user-facing display
counter += 1;

// Process only active users to avoid triggering suspended account emails
for user in users.iter().filter(|u| u.is_active()) { ... }
```

### Document All Public APIs

```rust
/// Fetches a user by their unique identifier.
///
/// # Arguments
/// * `user_id` - The unique user identifier
///
/// # Returns
/// * `Ok(User)` - The user if found
/// * `Err(Error::NotFound)` - If no user exists with that ID
/// * `Err(Error::Database)` - If database connection fails
///
/// # Example
/// ```
/// let user = get_user(42)?;
/// println!("Found user: {}", user.name);
/// ```
pub async fn get_user(user_id: i32) -> Result<User, Error> {
    // implementation
}
```

### Remove Dead Code

Don't comment out code. Delete it. Version control remembers.

## Error Handling

### Make Errors Explicit and Specific

**DON'T:**
```rust
fn get_user(id: i32) -> Option<User>  // Why None? Not found? DB error?

enum Error {
    Failed,  // What failed?
}
```

**DO:**
```rust
fn get_user(user_id: i32) -> Result<User, Error>

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("User {0} not found")]
    UserNotFound(i32),

    #[error("Database connection failed: {0}")]
    DatabaseConnection(String),

    #[error("Invalid user data: {0}")]
    InvalidData(String),
}
```

### Provide Context in Error Messages

```rust
database
    .fetch_user(user_id)
    .await
    .map_err(|error| Error::Database(
        format!("Failed to fetch user {} from database: {}", user_id, error)
    ))?
```

## Testing

### Test Names Should Be Descriptive Sentences

**DON'T:**
```rust
#[test]
fn test1() { ... }

#[test]
fn test_user() { ... }

#[test]
fn auth() { ... }
```

**DO:**
```rust
#[test]
fn authenticated_user_can_access_protected_endpoint() { ... }

#[test]
fn unauthenticated_request_returns_401() { ... }

#[test]
fn deleted_user_cannot_login() { ... }
```

### One Logical Assert Per Test

Focus each test on a single behavior.

**DON'T:**
```rust
#[test]
fn test_user() {
    let user = create_user();
    assert!(user.is_valid());
    assert_eq!(user.email, "test@example.com");
    assert!(user.can_login());
    assert_eq!(user.role, Role::User);
}
```

**DO:**
```rust
#[test]
fn newly_created_user_is_valid() {
    let user = create_user();
    assert!(user.is_valid());
}

#[test]
fn newly_created_user_has_correct_email() {
    let user = create_user();
    assert_eq!(user.email, "test@example.com");
}
```

### Use Descriptive Test Data

**DON'T:**
```rust
let user = User { name: "a", age: 1, email: "b" };
```

**DO:**
```rust
let admin_user = User {
    name: "Admin Smith",
    age: 35,
    email: "admin@example.com",
};
```

## Cognitive Load Reduction

### Chunk Related Information

Group related variables, functions, and logic together. The brain processes chunks, not individual items.

### Use Whitespace Strategically

Separate logical blocks with blank lines to create visual chunks.

```rust
// Group 1: Fetch and validate
let user = get_user(user_id)?;
validate_user(&user)?;

// Group 2: Calculate and update
let new_balance = calculate_balance(&user)?;
update_balance(user_id, new_balance)?;

// Group 3: Notify and log
send_notification(&user)?;
log_balance_update(user_id, new_balance);
```

### Maintain Consistent Patterns

If you solve a problem one way, solve similar problems the same way throughout the codebase.

### Avoid Surprising Behavior

Functions should do exactly what their names suggest, nothing more, nothing less.

## Anti-Patterns to Avoid

### God Objects/Functions
No single function/struct should do everything.

### Magic Numbers
```rust
// DON'T
if retries > 3 { ... }

// DO
const MAX_RETRIES: u32 = 3;
if retries > MAX_RETRIES { ... }
```

### Premature Optimization
Make it work, make it right, then make it fast.

### Copy-Paste Programming
Extract common logic into reusable functions.

### Clever Code
If it makes you feel smart, it's probably too clever. Simplify.

**DON'T:**
```rust
let result = items.iter().fold(HashMap::new(), |mut acc, x| {
    *acc.entry(x.category).or_insert(vec![]).push(x); acc
});
```

**DO:**
```rust
let mut items_by_category = HashMap::new();
for item in items {
    items_by_category
        .entry(item.category)
        .or_insert_with(Vec::new)
        .push(item);
}
```

## Code Review Checklist

- [ ] No single-letter variable names (except limited exceptions)
- [ ] All names are clear and descriptive
- [ ] Functions are short and focused (<25 lines)
- [ ] Nesting depth is minimal (≤2 levels)
- [ ] Error handling is explicit with context
- [ ] Public APIs have documentation
- [ ] Tests are comprehensive with descriptive names
- [ ] No commented-out code
- [ ] No magic numbers - all constants are named
- [ ] Code follows existing patterns in codebase
- [ ] No `unwrap()` or `expect()` in production code
- [ ] Rust idioms are used (iterators, `?` operator, pattern matching)
- [ ] Types make invalid states unrepresentable where possible

## Summary

The most important rule: **Write code for the human brain, not the computer.**

Every decision should reduce cognitive load:
- Full names over abbreviations
- Explicit over implicit
- Simple over clever
- Readable over writeable

Remember: You write code once, but it's read hundreds of times. Optimize for the reader.
