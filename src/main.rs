use std::io;
fn main() {
    println!("==========================================");
    println!("                 ATLAS                    ");
    println!("==========================================");
    println!("Hello, Aravind!");
    println!("Enter your tasks for today.");
    println!("Type 'done' when you are finished.");
    let mut task: Vec<String> = Vec::new();

    loop {
        let mut tasks = String::new();
        io::stdin()
            .read_line(&mut tasks)
            .expect("Failed to read input");
        let tasks = tasks.trim();
        if tasks.eq_ignore_ascii_case("done") {
            break;
        }
        if tasks.eq_ignore_ascii_case("") {
            continue;
        }
        if task.contains(&tasks.to_string()) {
            println!("Task already exists. Please enter a different task.");
            continue;
        }
        task.push(tasks.to_string());
    }
    println!("================================");
    println!("         TODAY'S TASKS          ");
    println!("================================");
    for (index, task) in task.iter().enumerate() {
        println!("{}. {}", index + 1, task);
    }
    println!("Total tasks: {}", task.len());
}
