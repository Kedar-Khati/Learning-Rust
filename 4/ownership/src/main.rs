/*
    Rules of ownership 
    1. Each value in rust has a owner -> variable
    2. Only one owner at a time
    3. if owner goes out of scope it will be dropped
 */
fn main() {
    // no s 
    {
        // s declared
        // let s = "hello"; -> fixed size
        let s = String::from("hello"); // allocated on heap
        // do stuff with s 
    }
    // no s -> dropped -> no longer allocated in heap

    let x = 5;
    let y = x; // Copy value to y (int,boolean,char,float) ->simple are copied

    let s1 = String::from("hello");
    let s2 = s1; // moved (not shallow copy)
    // shallow copy -> point same address 
    // s1 ->deallocated , s2 points to string now
    //println!("{}",s1); // -> error
    println!("{}",s2);
    let s3 = s2.clone(); // copy of value at s2
    println!("{}",s2); 

    let s = String::from("hello world");
    takes_ownership(s);
    //println!("{}",s); // error -> function has the ownership 

    let x = 5;
    makes_copy(x); // no error

    let owner = gives_ownership();
    println!("To be owned : {}",owner);
    let owner2 = takes_and_gives_back(owner);
    println!("Next owner -> {}",owner2);
}

fn takes_ownership(str : String){
    // address to str -> ownership
    println!("{}",str);
} // str dropped

fn makes_copy(x : i32){
    // passed as copy not address
    println!("Number is {}",x);
}

fn gives_ownership() -> String{
    let s = String::from("String given");
    s
}

fn takes_and_gives_back(x : String) -> String{
    x
}
