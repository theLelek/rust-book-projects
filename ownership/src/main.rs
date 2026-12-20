fn main() {
    let mut s1 = String::from("hello");
    change_string(&mut s1);
    println!("{s1}");
}

fn change_string(s: &mut String) {
    s.push_str(" world");
}



