fn main() {
    let x = 5;
    // immutable by default 
    //can be mut and type is resolved by compiler
    println!("The value is {}",x);// 5
    //x = 6; -> error
    let x = "six"; // no error as redeclared shadow the prev
    // let mut y = 6;
    // y = 7; 
    // No error as mutable
    println!("The value is {}",x); // six

    const COUNT_N : u32 = 10_000; // for readability 
    // type must be given and can't be mutable    
}