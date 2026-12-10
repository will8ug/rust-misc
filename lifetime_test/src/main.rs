#[allow(dead_code)]
#[derive(Debug)]
struct A<'a> {
    name: &'a str,
    address: &'a str,
}

impl<'a> A<'a> {
    fn say_hi(&self) -> &str {
        "hey there"
    }

    fn concat_msg(&self) -> String {
        "Hi, I'm ".to_owned() + &self.name
    }

    fn my_address(&self) -> &str {
        self.address
    }
}

fn main() {
    let a = A{name: "Alice", address: "Happy street 1"};
    println!("{:?}", a);

    println!("{}", a.say_hi());
    println!("{}", a.concat_msg());
    println!("{}", a.my_address());
}
