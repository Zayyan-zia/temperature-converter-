use std::io;
fn main(){
   println!("CONVERT YOUR TEMPERATURE INTO FERANHITE AND CELCIUS");
  

    loop {
println!(" convert my temperature into 
a) celcius
b) feranhite");
    let mut ans = String::new();
    io::stdin().read_line(&mut ans ).expect("sorry, we can not convert now ,try lettar");
    let ans = ans.trim();
    println!("enter temperature");
    let mut temp = String::new();
    io::stdin().read_line(&mut temp).expect("sorry, we can not convert now ,try lettar");
    let temp:i32 = match temp.trim().parse(){
        Ok(num)=> num,
        Err(_)=>{
            println!("please enter valid number");
            continue;
        }
   }; 
    if ans == "celcius" || ans == "feranhite"{
    if ans == "celcius"{
        let to_c=convert_c(temp);
      println!("your converted temperature is {to_c}C");
      break;
     }
     else {
         let to_f=convert_f(temp);
        println!("your converted temperature is {to_f}F");  
        break;
     }
  }
  else{
    println!("Write exactly as written in options");
    continue;
  }
    }
}

fn convert_c(temp:i32)->i32{
let res: i32 =  (temp * 9 / 5) + 32;
return res;
}

fn convert_f(temp:i32)->i32{
    let res: i32 = (temp - 32) * 5 / 9;
    return res;
}