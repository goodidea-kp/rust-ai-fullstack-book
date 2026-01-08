use std::fs::OpenOptions;
use std::io::Write;

fn main() -> std::io::Result<()> { //Ignore () for now, we will cover it later
    for i in 0..100_000 {
        {
            let mut file = OpenOptions::new().create(true).append(true).open("output.log")?;//Ignore ? for now. We will cover it later
            writeln!(file, "line {}", i)?;//Ignore ? for now. We will cover it later
            // `file` goes out of scope here; Drop runs immediately and deterministically.
        }
        // The OS handle is closed at the end of this block on every iteration.
    }
    Ok(())//Ignore () for now, we will cover it later. Also ignore Ok() - we will cover return types later.
}