use std::{env, fs, io::{self, Read}};
fn main() {
    let args: Vec<String> = env::args().collect();
    let source = if let Some(path) = args.get(1) {
        fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("webscript: {e}"); std::process::exit(1) })
    } else {
        let mut source = String::new();
        io::stdin().read_to_string(&mut source).unwrap_or_else(|e| { eprintln!("webscript: {e}"); std::process::exit(1) });
        source
    };
    match webscript::run(&source) {
        Ok(value) => println!("{value}"),
        Err(error) => { eprintln!("webscript: {error}"); std::process::exit(1); }
    }
}
