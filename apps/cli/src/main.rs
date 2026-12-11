fn main() -> std::process::ExitCode {
    let code = projecta_cli::run();
    std::process::ExitCode::from(u8::try_from(code).unwrap_or(8))
}
