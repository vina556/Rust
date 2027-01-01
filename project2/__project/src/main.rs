/**fn main() {
    let mut str: String = String::new();
    update_str(&mut str);
    println!("{}", str);


}
fn update_str(str: &mut String){
    str.push_str(String:: "Hello world");
}
    */
    /*
    struct User {
        name: String,
        age: u32,
        active: bool,
    }
    fn main(){
      let name: String = String::from("Alice");
      let User: User = User {
        name: name,
        age: 30,
        active: true
      };
      println!("{} is "{}" years old.", User.name, User.age);
    }
    */
    struct User {
        name: String,
        age: u32,
        active: bool,
    }
    fn main(){
      let name: String = String::from("Alice");
      let User: User = User {
        name: name,
        age: 30,
        active: true
      };
      println!("{} is "{}" years old.", User.name, User.age);
    }