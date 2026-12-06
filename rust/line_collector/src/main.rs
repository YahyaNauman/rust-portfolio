use std::io;

fn print_collected(summary: &String) {
    println!("{summary}");
}

fn main() {
    let stdin = io::stdin();
    let mut collected = String::new();

    loop {
        let mut line = String::new();
        println!("enter word (END to stop)");
        stdin.read_line(&mut line).expect("Failed to read line");

        let trimmed = line.trim();
        if trimmed == "END" {
            break;
        }

        if !trimmed.is_empty() {
            if !collected.is_empty() {
                collected.push_str(", ");
            }
            collected.push_str(trimmed);
        }
    }

    print_collected(&collected);
}
