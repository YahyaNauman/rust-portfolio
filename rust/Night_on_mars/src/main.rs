use std::io;

fn heater_cost(t: i32) -> i32 {
    if t < -80 { 8 } else if t < -60 { 5 } else { 2 }
}

fn is_sleeping(b: i32) -> bool {
    b < 20
}

fn run_night(mut b: i32, temps: &[i32]) {
    let mut slept = 0;

    for (i, &t) in temps.iter().enumerate() {
        let sleep = is_sleeping(b);
        let cost = if sleep { slept += 1; 1 } else { heater_cost(t) };
        b -= cost;
        if b < 0 { b = 0; }

        println!("Hour {}: battery={b}, sleeping={sleep}", i + 1);
        if b == 0 {
            println!("failed, battery 0, {slept} hours asleep");
            return;
        }
    }

    println!("survived, battery {b}, {slept} hours asleep");
}

fn main() {
    println!("Enter temperatures:");
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();

    let mut temps = Vec::new();
    for word in line.split_whitespace() {
        temps.push(word.trim_matches(',').parse::<i32>().unwrap());
    }

    run_night(40, &temps);

    let mut drain = 0;
    for &t in &temps {
        drain += heater_cost(t);
    }
    println!("Min battery (no sleep): {}", 20 + drain);
}