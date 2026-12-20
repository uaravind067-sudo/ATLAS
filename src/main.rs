use std::io;
fn main(){
    println!("==========================================");
    println!("                 ATLAS                    ");
    println!("==========================================");
    println!("Hello, Aravind!");
    println!("What would you like to accomplish today?");
    let mut task= String::new();
    io::stdin()
        .read_line(&mut task)
        .expect("Failed to read input");
    
    println!("Your task for today is: {}",task.trim());
}