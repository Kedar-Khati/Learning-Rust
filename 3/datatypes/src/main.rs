fn main() {
    // Scalar data types -> single values
    //Integer, Float,Boolean, Character
    // Integer default i32 -> 32 bit signed
    // u32 -> unsigned
    // Floating default -> f64
    
    let t : bool = true; // or false
    let c = 'a';

    // Compound types -> Group of values
    let tup = ("ABCD",100_000); //tuples
    let (st,count) = tup; // destucturing
    let count = tup.1; // dot notation

    let codes = [100,200,400];  //arrays -> fixed size
    let not_found = codes[2];
    let byte = [0;8]; // size 8 all 0
}
