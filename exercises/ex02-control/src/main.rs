fn main() {
    let n = 3;
    if n < 5 {
        println!("{n} is less than five.");
    } else {
        println!("{n} is greater than or equal to five.");
    }

    // if n {
    //     println!("int to bool casting does not work in Rust!");
    // }

    let modifier = if n < 5 { "" } else { "not " };
    println!("{n} is {modifier}less than five");

    let mut count = 5;
    'label_one: loop {
        let mut remaining = count;
        loop {
            print!("{remaining}");
            if remaining == 0 {
                break;
            }
            if count == 3 && remaining == 2 {
                println!();
                break 'label_one;
            }
            remaining -= 1;
        }
        println!();
        count -= 1;
    }

    let mut i = 0;
    while i <= 10 {
        print!("{} ", i * i);
        i += 1;
    }
    println!();

    let a: [i32; 5] = [1, 2, 3, 4, 5];
    for item in a {
        print!("{} ", item);
    }
    println!();

    for i in 0..5 {
        print!("{} ", a[i]);
    }
    println!();
}
