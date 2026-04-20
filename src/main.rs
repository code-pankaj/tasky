use std::io;
use std::io::Write;

fn main() {
    let mut tasks : Vec<String> = Vec::new();
    let mut task : String = String::new();
    let mut exit : bool = true;
    while exit {
        println!("1. New task");
        println!("2. Delete task");
        println!("3. View tasks");
        println!("4. Exit");
        print!("Please choose an option from above : ");

        io::stdout().flush().unwrap();

        let mut option : String = String::new();

        io::stdin()
            .read_line(&mut option)
            .expect("Failed to read option!");

        let option : u32 = option.trim().parse().expect("Please type a number!");
        
        if option == 1 {
            print!("Task : ");

            io::stdout().flush().unwrap();

            io::stdin()
                .read_line(&mut task)
                .expect("Failed to read task!");

            tasks.push(task.clone());
            task = String::new();
        }
        else if option == 2{
            print!("Which task do you want to delete : ");
            io::stdout().flush().unwrap();
            let mut index: String = String::new();
            
            io::stdin()
                .read_line(&mut index)
                .expect("Failed to read index!");

            let mut index: usize = index.trim().parse().expect("Please type a number.");
            index -= 1;
            if index <= tasks.len() {
                tasks.remove(index);
                println!("Task deleted successfully.");
            }else {
                println!("Please enter a valid number.");
            }
        }
        else if option == 3 {
            println!();
            let mut index: u32 = 1;
            for i in &tasks{
                print!("{index}. {i}");
                io::stdout().flush().unwrap();
                index += 1;
            }
        }
        else if option == 4 {
            exit = false;
        }
        else {
            println!("No valid option choosen!");
        }
        println!();
    }
}
