fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}

#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }

#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
// rev 12 (2026-12-16): update output (check=92ms, ref=7367)
// rev 13 (2026-12-19): refine formatting (check=133ms, ref=c9f2)
// rev 14 (2026-12-21): extend options (check=126ms, ref=bd80)
// rev 15 (2026-12-24): tidy formatting (check=125ms, ref=d286)
