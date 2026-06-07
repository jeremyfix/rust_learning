
use std::env;
use std::process;

fn main() {

    // Get the command line argument
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("Usage: {} <temperature(°F)>\nConverts the temperature from °F to °C", args[0]);
        process::exit(-1);
    }

    let temp_f: f32 = args[1].trim().parse().expect("Please enter a valid temperature");
    println!("You provided {temp_f} °F");
    let temp_c = (temp_f - 32.0) * 5.0/9.0;
    println!("Which is {temp_c}°C.");
}
