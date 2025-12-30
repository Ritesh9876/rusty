use std::io;
use rand::Rng;
// https://doc.rust-lang.org/std/prelude/index.html

fn main() {
    println!("GAME: GUESS THE NUMBER!");
    
    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("The secret number is: {secret_number}");

    println!("Please enter your guess");

    let mut guess= String::new();
    /*
        1. variables in rust are immutable by default, 
        to make it mutable need to add mut before variable name.
        
        2. 
            a. 'new' function creates a new, empty string.
            b. The :: syntax in the ::new line indicates that 'new'
                is associated function of the String type.
            c. An associated function  is a function is that's implemented on a type
            d. 'String' is a string type provided by the standard library that is a 
                growable, UTF-8 encoded bit of text.
    */

    io::stdin() // calls stdin() function from io module
        .read_line(&mut guess)
        /* 1. references are immutable by default, thats why need to add mut like &mut guess , not &guess.
        
           2. read_line takes whatever user types into standard input and append that into the string (without overwriting its contents)
        
           3. read_line also returns a 'Result' value. Result is an enum. Its variants are 'Ok' and  'Err'.
            
           4. Values of the 'Result' type, like values of any type, have methods defined on them like expect method etc...
                a. if 'Result' is 'Err' value, then program crasshes adn displays msg
                b. if 'Result' is  'Ok' value, then expect will return value that 'Ok' is holding, in this case
                    number of bytes in teh user's input.
                
        */ 
        .expect("Failed to read line!");

    println!("Your guessed: {guess}");
}
