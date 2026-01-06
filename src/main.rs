use std::io;
use std::cmp::Ordering;
use rand::Rng;
use colored::*;

fn main() {
    println!("Guess The Number!");

    let secret_number = rand::thread_rng().gen_range(1,101);

    // println!("the Secret Number is :{}",secret_number );

    let mut attempts = 0;

    loop {
        println!("Input Your Guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        attempts += 1;

        println!("You Guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("{}", "Too Small".red()),
            Ordering::Greater => println!("{}", "Too Big".red()),
            Ordering::Equal => {
                println!("{}", "You Win!".green());
                break;
            }
        }

        if attempts == 3 {
            let first_digit = secret_number.to_string().chars().next().unwrap();
            println!(
                "{} {}",
                "Hint: The first digit of the number is".yellow(),
                first_digit.to_string().green()
            );
        }
    }
}

