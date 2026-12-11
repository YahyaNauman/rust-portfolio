use std::io::{self, BufRead};

fn append_if_command(buffer: &mut String, line: &str) {
    if line.starts_with("CMD:") {
        buffer.push_str(&line["CMD:".len()..]);
        buffer.push('\n');
    }
}

fn main() -> io::Result<()> {
    let mut buffer = String::new();

    for line in io::stdin().lock().lines() {
        append_if_command(&mut buffer, &line?);
    }

    print!("{buffer}");
    Ok(())
}
