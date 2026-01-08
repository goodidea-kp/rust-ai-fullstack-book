### Copy Semantics
```
Stack Memory:
┌─────────────────┐
│   original_n    │ ──► [5] (u32)
└─────────────────┘
         │
         │ fibonacci(original_n)  ← COPY occurs
         ▼
┌─────────────────┐
│ function param  │ ──► [5] (u32)  ← New copy created
└─────────────────┘

Result: Both values exist independently
original_n: [5] ✓ (still accessible)
function param: [5] ✓ (copy in function)
```
### Borrowing with Reference
```
Stack Memory:
┌─────────────────┐
│        n        │ ──► [5] (u32)
└─────────────────┘
         │
         │ fibonacci_borrowed(&n)  ← BORROW occurs
         ▼
┌─────────────────┐
│ function param  │ ──► ┐
└─────────────────┘     │
                        │ &n (reference)
                        ▼
                       [5] (same memory location)

Result: Original value remains owned by caller
n: [5] ✓ (still accessible)
&n: reference to same [5] ✓
```
### Move Semantics with Box
```
Heap Memory:
┌─────────────────┐     ┌─────────┐
│    boxed_n      │ ──► │   [5]   │ (heap allocated)
└─────────────────┘     └─────────┘
         │
         │ fibonacci_boxed(boxed_n)  ← MOVE occurs
         ▼
┌─────────────────┐     ┌─────────┐
│ function param  │ ──► │   [5]   │ (same heap location)
└─────────────────┘     └─────────┘

┌─────────────────┐     
│    boxed_n      │ ──► ❌ (dangling, ownership transferred)
└─────────────────┘

Result: Ownership transferred
boxed_n: ❌ (no longer accessible)
function param: Box([5]) ✓ (now owns the heap data)
```
### Mutable Borrowing with Side Effects

```Stack Memory:
┌─────────────────┐
│   mutable_n     │ ──► [5] (u32)
└─────────────────┘
         │
         │ fibonacci_with_side_effect(&mut mutable_n)
         ▼
┌─────────────────┐
│ function param  │ ──► ┐
└─────────────────┘     │ &mut (mutable reference)
                        ▼
                    [5] → [105] (modified!)

Result: Original value modified through mutable reference
mutable_n: [105] ✓ (modified by function)
&mut mutable_n: mutable reference that changed original
```
### Static Reference
```
Static/Global Memory:
┌─────────────────────────────────────┐
│SMALL_FIBS:[1,1,2,3,5,8,13,21,34,55] │ (lives for entire program)
└─────────────────────────────────────┘
                     ▲
                     │ &SMALL_FIBS[n]
┌─────────────────┐  │
│ static_ref      │ ─┘
└─────────────────┘

Result: Reference to data that lives for entire program
static_ref: &'static u32 ✓ (points to global data)
```
### Multiple References to Owned Data
```
Stack Memory:
┌─────────────────┐
│ owned_result    │ ──► [8] (u32)
└─────────────────┘
       │
       ├─ result_ref  ──► ┐
       │                  │ Both references point
       └─ result_ref2 ──► ┘ to same location

Result: Multiple immutable references allowed
owned_result: [8] ✓
result_ref: &[8] ✓
result_ref2: &[8] ✓
```
### Complete Ownership Flow Diagram
```
┌─────────────────────────────────────────────────────────────┐
│                     RUST OWNERSHIP RULES                    │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  📦 OWNED VALUE           🔗 REFERENCE          ❌ MOVED   │
│  ├─ Can read/write        ├─ Can read only      ├─ Invalid  │
│  ├─ Can create refs       ├─ No ownership       └─ Compile  │
│  └─ Can be moved          └─ Temporary access       error   │
│                                                             │
│  COPY TYPES (u32, i32, bool, char, etc.)                    │
│  Original ──copy──► Function Parameter                      │
│     ✓              ✓                                        │
│   Both values exist independently                           │
│                                                             │
│  NON-COPY TYPES (String, Vec, Box, etc.)                    │
│  Original ──move──► Function Parameter                      │
│     ❌              ✓                                       │
│   Ownership transferred, original invalid                   │
│                                                             │
│  BORROWING (References)                                     │
│  Original ──&──► Function Parameter                         │
│     ✓           ✓                                           │
│   Temporary access, original remains valid                  │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```
### Memory Layout Visualization
```
PROGRAM MEMORY LAYOUT:

┌─────────────────────────────────────────────────────┐
│                    STACK                            │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐                │
│  │   n: 5  │ │ &n: ──┐ │ │&mut n:──┤                │
│  └─────────┘ └───────│─┘ └─────────┼─               │
│                      │             │                │
│                      └─────────────┘                │
├─────────────────────────────────────────────────────┤
│                    HEAP                             │
│              ┌─────────────┐                        │
│              │ Box<u32>: 5 │ ←── boxed_n (moved)    │
│              └─────────────┘                        │
├─────────────────────────────────────────────────────┤
│                   STATIC                            │
│  ┌─────────────────────────────────────────┐        │
│  │ SMALL_FIBS: [1,1,2,3,5,8,13,21,34,55]   │        │
│  └─────────────────────────────────────────┘        │
│           ▲                                         │
│           └── static_ref points here                │
└─────────────────────────────────────────────────────┘
```
###  Timeline of Operation
```
Time ──────────────────────────────────────────►

Copy:     [n:5] ──copy──► [param:5]
           ✓               ✓
           Both exist simultaneously

Borrow:   [n:5] ──&──► [&n] ──return──► [n:5]
          ✓        ✓                   ✓
          Temporary access, then back to owner

Move:     [Box:5] ──move──► [param:Box:5] ──► [result]
         ❌                ✓                  ✓
         Original invalid, ownership transferred

Mut Ref:  [n:5] ──&mut──► [modify] ──► [n:105]
          ✓               ✓           ✓
          Original modified through reference

```

###### Useful links
- https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html
- https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html
- https://doc.rust-lang.org/book/ch04-03-reference-syntax-and-borrowing.html
- https://doc.rust-lang.org/book/ch04-04-dangling-references.html
- https://doc.rust-lang.org/book/ch04-05-slice-patterns.html
- https://doc.rust-lang.org/book/ch04-06-slice-patterns.html
- https://doc.rust-lang.org/book/ch04-07-references-and-borrowing.html
- https://speedsheet.io/s/rust?q=ownership-only
- https://cheats.rs/#references-pointers


add explanation of borrowing and memory deallocation with comparison to Java