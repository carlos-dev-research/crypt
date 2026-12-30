use std::io::{self, IsTerminal};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match crypt::run(&args, read_password) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

/// Asks for the password without showing it. When stdin is not a terminal, reads
/// one line from it instead, so scripts can pipe the password in.
fn read_password(confirm: bool) -> Result<String, String> {
    let failed = |e: io::Error| format!("cannot read the password: {e}");
    if !io::stdin().is_terminal() {
        let mut line = String::new();
        io::stdin().read_line(&mut line).map_err(failed)?;
        return Ok(line.trim_end_matches(['\r', '\n']).to_string());
    }
    let password = rpassword::prompt_password("Enter the password: ").map_err(failed)?;
    if confirm {
        let again = rpassword::prompt_password("Repeat the password: ").map_err(failed)?;
        if again != password {
            return Err("the passwords do not match".into());
        }
    }
    Ok(password)
}
