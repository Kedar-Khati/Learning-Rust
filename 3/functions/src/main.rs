fn main() {
    my_function();
    add(3,2);
    let prod = mul(2,3);
    let rem = div(3,2);
    println!("Mul is {}",prod);
    println!("Remainder is {}",rem);
    control_statments(prod);

    let b = if prod > 5 {1} else {2};
    println!("B is {}",b);
    let mut counter = 0;
    let counter_val = loop{
        counter += 1;
        if counter == 10 {
            break counter ;
            //returns counter value
        }
        //execute until break;
    };
    println!("Counter is {}",counter_val);

    let mut n = 0; 
    while n < 10{
        n += 1;
        println!("N is {}",n);
    }

    let arr = [10,20,30];   
    for el in arr.iter(){
        println!("Element in arr is {}",el);
    }
    for el in 1..4{ // 1..=4 if want to include 4
        println!("one to three {}",el);
    }
}

fn my_function(){
    println!("Hii");
}

fn add(x : i32,y : i32){
    println!("Sum is {}",(x+y));
}

fn mul(x : i32,y : i32) -> i32{
    let ans = x * y;
    return ans; // or only "ans"
}
fn div(x : i32,y : i32) -> i32{
    x % y // directly returns -> no semicolon
}

fn control_statments(x : i32){
    if x < 10 {
        println!("Less");
    }
    else if x == 10 {
        println!("Equal");
    }
    else {
        println!("Greater");
    }
}