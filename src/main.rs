use std::process::ExitCode;

fn usage() -> ExitCode {
    eprintln!("usage:");
    eprintln!("  base58-codec-rust encode <text>     encode UTF-8 text to base58");
    eprintln!("  base58-codec-rust decode <base58>   decode base58 (prints text, or hex if not UTF-8)");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, value] if cmd == "encode" => {
            println!("{}", base58_codec_rust::encode(value.as_bytes()));
        }
        [cmd, value] if cmd == "decode" => match base58_codec_rust::decode(value) {
            Ok(bytes) => match String::from_utf8(bytes.clone()) {
                Ok(text) if text.chars().all(|c| !c.is_control()) => println!("{text}"),
                _ => {
                    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                    println!("0x{hex}");
                }
            },
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
        },
        _ => return usage(),
    }
    ExitCode::SUCCESS
}
