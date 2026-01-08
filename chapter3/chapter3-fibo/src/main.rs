#![allow(
    clippy::all,      // Silence all Clippy lints for this educational/demo binary
    clippy::pedantic, // Silence pedantic lints that are often noisy for demos
    clippy::nursery   // Silence nursery lints which are experimental/noisy
)]

use std::io;

// Original fibonacci - takes ownership of u32 (Copy type)
fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 1,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

// Fibonacci that takes a reference (demonstration purposes)
fn fibonacci_borrowed(n: &u32) -> u32 {
    println!("fibonacci_borrowed: received reference to {}", n);
    match *n {  // Dereference the reference
        0 => 1,
        1 => 1,
        _ => fibonacci_borrowed(&(*n - 1)) + fibonacci_borrowed(&(*n - 2)),
    }
}

// Fibonacci that works with a Box (heap-allocated) to show real ownership transfer
fn fibonacci_boxed(n: Box<u32>) -> Box<u32> {
    println!("fibonacci_boxed: consumed Box containing {}", n);
    let value = *n; // Unbox the value (consumes the Box)
    let result = match value {
        0 => 1,
        1 => 1,
        _ => {
            let left = fibonacci_boxed(Box::new(value - 1));
            let right = fibonacci_boxed(Box::new(value - 2));
            *left + *right
        }
    };
    Box::new(result) // Return new Box
}

// Fibonacci that takes a mutable reference and modifies it
fn fibonacci_with_side_effect(n: &mut u32) -> u32 {
    println!("fibonacci_with_side_effect: received mutable reference, original value: {}", n);
    let original = *n;
    *n += 100; // Modify the original value as a side effect

    match original {
        0 => 1,
        1 => 1,
        _ => fibonacci(original - 1) + fibonacci(original - 2),
    }
}

// Fibonacci that returns a reference to a static value (limited use case)
fn fibonacci_static_ref(n: u32) -> &'static u32 {
    static SMALL_FIBS: [u32; 10] = [1, 1, 2, 3, 5, 8, 13, 21, 34, 55];

    if n < 10 {
        &SMALL_FIBS[n as usize]
    } else {
        &0 // Default for larger values
    }
}

const MAX_VALUE: u32 = 23;

#[allow(unused_variables, unused_mut, unused_assignments)]
fn main() {
    println!("Fibonacci with ownership demonstrations");
    println!("Type \"quit\" to end the program");
    let mut my_var: i32 = 10;
    let my_ref = &mut my_var;
    *my_ref = 20;
    loop {
        let mut input = String::new();
        println!("\nEnter a positive integer:");
        io::stdin().read_line(&mut input).expect("Failed to read line");

        let trimmed = input.trim();
        if trimmed == "quit" {
            break;
        }

        let n: u32 = match trimmed.parse::<u32>() {
            Ok(num) => num,
            Err(_) => continue,
        };

        // Limit maximum value to 23 to keep computation reasonable
        if n > MAX_VALUE {
            println!(
                "Value too large ({}). Please enter a lower value up to 23.",
                n
            );
            continue;
        }

        println!("\n--- Fibonacci Ownership Demonstrations ---");

        // 1. Original fibonacci - u32 is Copy, so no move occurs
        println!("1. Copy semantics with u32:");
        let original_n = n;
        let result1 = fibonacci(original_n);
        println!("   After calling fibonacci({}): original_n = {}, result = {}",
                 original_n, original_n, result1);
        // original_n is still usable because u32 implements Copy

        // 2. Fibonacci with borrowed reference
        println!("\n2. Borrowing with reference:");
        let borrowed_result = fibonacci_borrowed(&n);
        println!("   After fibonacci_borrowed(&{}): n = {}, result = {}",
                 n, n, borrowed_result);
        // n is still usable because we only borrowed it

        // 3. Fibonacci with Box (heap allocation) - shows real move
        println!("\n3. Move semantics with Box:");
        let boxed_n = Box::new(n);
        println!("   Before move: boxed_n contains {}", boxed_n);
        let boxed_result = fibonacci_boxed(boxed_n);
        // boxed_n is no longer accessible here - it was moved!
        // println!("This would error: {}", boxed_n); // Uncomment to see error
        println!("   After move: result = {}", boxed_result);

        // 4. Fibonacci with mutable reference (side effects)
        println!("\n4. Mutable borrowing with side effects:");
        let mut mutable_n = n;
        println!("   Before: mutable_n = {}", mutable_n);
        let side_effect_result = fibonacci_with_side_effect(&mut mutable_n);
        println!("   After: mutable_n = {} (modified!), result = {}",
                 mutable_n, side_effect_result);

        // 5. Fibonacci returning static reference
        println!("\n5. Returning static reference:");
        if n < 10 {
            let static_ref = fibonacci_static_ref(n);
            println!("   Static reference to fibonacci({}): {}", n, static_ref);
            println!("   Reference points to address: {:p}", static_ref);
        } else {
            println!("   Input too large for static array demonstration");
        }

        // 6. Demonstrate reference creation from owned values
        println!("\n6. Reference creation from owned values:");
        let owned_result = fibonacci(n);
        let result_ref = &owned_result;
        let result_ref2 = &owned_result; // Multiple immutable references OK

        println!("   Owned value: {}", owned_result);
        println!("   Reference 1: {}", result_ref);
        println!("   Reference 2: {}", result_ref2);
        println!("   All three are usable simultaneously!");

        println!("--- End Demonstrations ---\n");
    }

    println!("Program ended!");
}