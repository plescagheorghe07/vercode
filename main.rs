use std::env;

fn main() {
    // windows -> USERNAME, linux, macos -> USER
    match env::var("USERNAME").or_else(|_| env::var("USER")) {
        Ok(user) => println!("Utilizator: {user}"),
        Err(_) => {
            eprintln!("Cannot determine execution user.");
            std::process::exit(1);
        }
    }
}
