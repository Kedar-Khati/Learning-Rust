use std::io;
use rand::Rng;
use std::cmp::Ordering;
use colored::*;

fn main() {
    loop{
        println!("Enter your number:");  
        let mut guess = String::new(); 
        
        /*  by default variables are immutable 
        to make them mutable - mut keyword is used*/
        io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");
    
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        let secret = rand::thread_rng().gen_range(1,11);

        println!("Your number was {}",guess);
        println!("Secret number is {}",secret);

        match guess.cmp(&secret){
            Ordering::Less => println!("{}","Smaller".red()),
            Ordering::Equal => {
                println!("{}","Equal".green());
                break;
            },
            Ordering::Greater => println!("{}","Big".red()),

        }
    }
}
