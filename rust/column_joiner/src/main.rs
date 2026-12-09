use std::io;

fn join_columns(rows: &[&str], col_index: usize) -> String {
    let mut result = String::new();

    for row in rows {
        let mut current_col = 0;

        for ch in row.chars() {
            if ch == ',' {
                current_col = current_col + 1;
            } else {
                if current_col == col_index {
                    let s = ch.to_string();
                    result.push_str(&s);
                }
            }
        }
    }

    result
}

fn main() {
    let mut input = String::new();
    println!("Enter rows separated by spaces (example: a,b,c 1,2,3):");
    io::stdin().read_line(&mut input).unwrap();

    let mut col_input = String::new();
    println!("Enter column index:");
    io::stdin().read_line(&mut col_input).unwrap();
    let col_index: usize = col_input.trim().parse().unwrap();

    let mut rows = Vec::new();
    for part in input.trim().split(' ') {
        if part.len() > 0 {
            rows.push(part);
        }
    }

    let joined = join_columns(&rows, col_index);
    println!("{}", joined);
}
