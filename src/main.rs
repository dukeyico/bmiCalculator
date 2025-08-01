//import the standard input output library
use std::io::{self, Read};
fn main(){
    //Getting input for weight & height
    let mut weight = String::new();
    println!("Enter your weight: ");
    io::stdin().read_line(&mut weight).unwrap();
    let mut height = String::new();
    println!("Enter your height: ");
    io::stdin().read_line(&mut height).unwrap();

    //converting the input from string to float
    let weight: f32 = weight.trim().parse().unwrap();
    let height: f32 = height.trim().parse().unwrap();

    //BMI Calculation
    let bmi = weight/(height * height);

    //output in 2 dp
    println!("Your BMI is {:.2}", bmi);

    //Boolean logic
    if bmi < 18.5 {
        println!("You are undwerweight");
    }

    else if bmi < 25.0 {
        println!("Your weight is normal");
    }
    else {
        println!("Your weight is excess");
    }
}