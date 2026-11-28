#[path = "core/modules/math.rs"]
mod math;

use std::env;
use std::io;
use std::io::Write;

use owo_colors::OwoColorize;

fn main()
{
    // Variables //
    let app_version: &str = "v1.1.0 2026.11.30 19:00(UTC)";

    let arguments: Vec<String> = env::args().collect();
    let arguments_length: usize = arguments.len();

    enum Actions
    {
        Addition = 0,
        Substract = 1,
        Divide = 2,
        Multiply = 3,
        Power = 4
    }
    // End //

    // Arguments check //
    if arguments_length <= 1 || arguments_length > 3 
    {
        println!("{0}", "Usage: \n- cargo run -- -fac <number>\n- cargo run -- <number> <number>\n".yellow().bold());
        return;
    }
    if arguments[1].parse::<f32>().is_err()
    {
        match arguments[1].as_str()
        {
            "-help" | "-h" => 
            {   println!("{0}", "Actions:\n Add - x + y,\n Sub - x - y,\n Div - x / y,\n Mul - x * y,\n Pow - x ^ y,\n\n -fac <n> - n factorial, like 'n!',\n -sqrt <n> - square of n".yellow().bold()); 
                return; 
            },
            "-version" | "-v" => { println!("{0}", app_version.bright_white().bold()); return; },
            "-fac" => 
            {
                let number = match arguments[2].parse()
                {
                    Ok(value) => value,
                    Err(_) => {
                        println!("{}", "ERROR!! Second number is a something different, but not a number, isn't it?\n".red().bold());
                        return;
                    }
                };
                let result: u128 = math::math_factorial(number);
                println!("{0}{1}", "Result is: ".white().bold(), result.green().bold());

                return;
            },
            "-sqrt" =>
            {
                let number: f32 = match arguments[2].parse()
                {
                    Ok(value) => value,
                    Err(_) => {
                        println!("{}", "ERROR!! Second number is a something different, but not a number, isn't it?\n".red().bold());
                        return;
                    }
                };
                let result: f32 = math::math_sqrt(number);
                println!("{0}{1}", "Result is: ".white().bold(), result.green().bold());

                return;
            },
            _ => { println!("{0}", "Unknown Flag!\n".red().bold()); return; }
        }
    }
    // End //
    let first_number: f32 = match arguments[1].parse()
    {
        Ok(value) => value,
        Err(_) => {
            println!("{}", "ERROR!! First number is a something different, but not a number, isn't it?\n".red().bold());
            return;
        }
    };
    let second_number: f32 = match arguments[2].parse()
    {
        Ok(value) => value,
        Err(_) => {
            println!("{}", "ERROR!! Second number is a something different, but not a number, isn't it?\n".red().bold());
            return;
        }
    };

    // Main Block //
    /* Input */
    let mut buff = String::new();

    print!("{0}", ">> ".white());
    io::stdout().flush()
        .expect("Couldn't flush!");
    io::stdin()
        .read_line(&mut buff)
        .expect("Couldn't read a line!");
    /* END */
    let action_trimmed = buff.trim().to_lowercase();

    let action_choice = match action_trimmed.as_str()
    {
        "add" => Actions::Addition,
        "sub" => Actions::Substract,
        "div" => Actions::Divide,
        "mul" => Actions::Multiply,
        "pow" => Actions::Power,
        "fac" | "-fac" => { println!("{0}", "Usage: \n- cargo run -- -fac <number>\n".yellow().bold()); return; },
        "sqrt" | "-sqrt" => { println!("{0}", "Usage: \n- cargo run -- -sqrt <number>\n".yellow().bold()); return; },
        _ => { println!("{0}", "Unknown Action!\n".red().bold()); return; }
    };

    let result: f32 = match action_choice
    {
        Actions::Addition => math::math_addition(first_number, second_number),
        Actions::Substract => math::math_substract(first_number, second_number),
        Actions::Divide => math::math_divide(first_number, second_number),
        Actions::Multiply => math::math_multiply(first_number, second_number),
        Actions::Power => math::math_power(first_number, second_number)
    };

    println!("{0}{1}", "Result is: ".white().bold(), result.green().bold());
}