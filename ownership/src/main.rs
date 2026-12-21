fn main() {
    let mut s1 = String::from("hello");
    let s2: &str = &s1;
    s1.push_str(", world!");
//    println!("{s1} {s2}");
    println!("{s1}");
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
