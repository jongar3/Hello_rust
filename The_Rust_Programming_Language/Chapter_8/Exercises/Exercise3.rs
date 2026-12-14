/*
Using a hash map and vectors, create a text interface to allow a user to 
add employee names to a department in a company; for example, “Add Sally to Engineering” 
or “Add Amir to Sales.” Then, let the user retrieve a list of all people in a department 
or all people in the company by department, sorted alphabetically.
*/
use std::collections::HashMap;
fn get_user_input() -> String {
        let mut text = String::new();
        use std::io;
        io::stdin().read_line(&mut text)
            .expect("Failed to read line");
        text
}

fn insert_name(department: String, employees : &mut HashMap<String, Vec<String>>) {
    //inserts the name that the user includes
        println!("Insert name: ");
        let v_employees = employees.get_mut(&department).unwrap();
        v_employees.push(get_user_input());
}

fn print_by_department(department: String, employees : &mut HashMap<String, Vec<String>>) {
    //prints the names of the employees in a department 
    //if department is "all" all the emmployees are printed
   
   println!("\n\n");

    if department == "all"{
        let mut all_employees: Vec<String> = Vec::new();
        for v_employees in employees.values() {
            all_employees.extend(v_employees.iter().cloned()); //more efficiente than v_employees.clone().iter()
        }
        all_employees.sort();
        for employee in all_employees {
            print!("{employee }");
        }
        return;
    }
    
    match employees.get_mut(&department) {
        Some(v_employees) => {
            v_employees.sort();
            for employee in v_employees.iter() {
                print!("{employee} ");
            }
            println!("");
        }
        None => println!("Department '{department}' not found."),
        
    }
}


fn main() {
    let mut employees: HashMap<String, Vec<String>> = HashMap::new(); 
    employees.insert(String::from("Engineer"), Vec::new());
    employees.insert(String::from("Sales"), Vec::new());
    loop {
        println!("
1- add to Engineering
2- add to Sales
3- see Engineering
4- see Sales
5- see all
Select option (1-5): ");

        let option: u32 = match get_user_input().trim().parse() {
            Ok(num) => num, 
            _ => {println!("Please, enter avalid number"); continue;},
        };

        match option {
            1 => insert_name("Engineer".to_string(), &mut employees),
            2 => insert_name("Sales".to_string(), &mut employees),
            3 => print_by_department("Engineer".to_string(), &mut employees),
            4 => print_by_department("Sales".to_string(), &mut employees),
            5 => print_by_department("all".to_string(), &mut employees),
            _ => {println!("Please, enter avalid number"); continue;},

        }
    
    }

}