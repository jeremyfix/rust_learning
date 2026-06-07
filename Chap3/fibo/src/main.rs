
use std::env;
use std::process;

fn fibo(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    else if n==1 {
        return 1;
    }
    else {
        fibo(n-1) + fibo(n-2)
    }
}

fn main() {

    // This computes the fibonacci n-th number from the sequence :
    // u(n+2) = u(n+1) + u(n)
    // u(0) = 0
    // u(1) = 1
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("Usage: {} <n>", args[0]);
        process::exit(-1);
    }

    let n: u32 = args[1].trim().parse().expect("Please enter a natural number.");
    let result = fibo(n);
    println!("The Fibonacci number {n} is {result}.");
     
}
