use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // A report that cannot be written is a failed run, never a pass.
    let code = lab_check::cli::run(&args, &mut std::io::stdout()).unwrap_or(2);
    ExitCode::from(u8::try_from(code).unwrap_or(2))
}
