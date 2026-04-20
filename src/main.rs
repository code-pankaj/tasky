use std::io;
use std::io::Write;

fn main() {
    let mut tasks : Vec<String> = Vec::new();
    let mut task : String = String::new();
    let mut exit : bool = true;
    while exit {
        println!("1. New task");
        println!("2. View tasks");
        println!("3. Exit");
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
        else if option == 2 {
            println!();
            let mut index: u32 = 1;
            for i in &tasks{
                print!("{index}. {i}");
                io::stdout().flush().unwrap();
                index += 1;
            }
        }
        else if option == 3 {
            exit = false;
        }
        else {
            println!("No valid option choosen!");
        }
        println!();
    }
}
