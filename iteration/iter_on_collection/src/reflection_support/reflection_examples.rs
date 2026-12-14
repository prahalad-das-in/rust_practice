use std::any::Any;

use crate::reflection_support::reflection::*;

#[derive(Debug)]
enum ReflectObjectBack {
    Dept(Box<Department>),
    Emp(Box<Employee>),
}

// 2. Implement the conversion on your enum
impl ReflectionEnum for ReflectObjectBack {
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}

#[derive(Debug, Clone)]
struct Department {
    id: i32,
    department_name: String,
}
#[derive(Debug)]
struct Employee {
    id: i32,
    salary: f64,
    dept: Department,
}
impl Reflection for Employee {
    fn set(&mut self, name: &str, value: &String) -> Result<(), String> {
        if name == "id" {
            self.id = parse_into_int(value, name)?;
            return Ok(());
        }
        if name == "salary" {
            self.salary = parse_into_f64(value, name)?;
            return Ok(());
        } else {
            unsupported(name)
        }
    }
    fn get_i32(&self, name: &str) -> Result<Option<i32>, String> {
        if name == "id" {
            return Ok(Some(self.id));
        }
        return Err(format!("unsupported reflection {name}"));
    }
    fn get_struct(&self, name: &str) -> Result<Box<dyn ReflectionEnum>, String> {
        if name == "dept" {
            return Ok(Box::new(ReflectObjectBack::Dept(Box::new(
                self.dept.clone(),
            ))));
        }
        return Err(format!("unsupported reflection {name}"));
    }
}

pub fn example() {
    let mut sourav: Employee = Employee {
        id: 21,
        salary: 12_000.50,
        dept: Department {
            id: 1,
            department_name: "Coding".to_string(),
        },
    };
    sourav.set("salary", &("13000.50".to_string())).unwrap();
    assert_eq!(sourav.salary, 13000.50);
    //let y = ;
    assert_eq!(sourav.id, sourav.get_i32("id").unwrap().unwrap());
    println!("found data {}", sourav.get_i32("id").unwrap().unwrap());
    println!("Salary found");
    let x = sourav.get_struct("dept").unwrap();
    if let Ok(reflect_enum) = x.into_any().downcast::<ReflectObjectBack>() {
        // `reflect_enum` is now Box<ReflectObjectBack>
        match *reflect_enum {
            ReflectObjectBack::Dept(dept) => println!("Dept: {:?}", dept),
            _ => (),
        }
    }
}
