fn main() {
    println!("Hello, world!");

    print!("test");

}

#[test]
fn hello_test() {
    println!("Hello Test 2")
}


// ===============================
// ====== VARIABLE ===============
// ===============================
#[test]
fn test_variable() {
    let name = "Rizky Cahyono Putra";
    println!("Hello {}", name);
}

#[test]
fn test_mutable() {
    let mut name = "Rizky Cahyono Putra";
    println!("Hello {}", name);

    name = "Budi Nugraha";
    println!("Hello {}", name);
}

#[test]
fn static_typing() {
    let mut name = "Rizky Cahyono Putra";
    println!("Hello {}", name);

    // name = 18;
    println!("Hello {}", name);
}

#[test]
fn shadowing() {
    let  name = "Rizky Cahyono Putra";
    println!("Hello {}", name);

    let  name = "Budi Nugraha";
    println!("Hello {}", name);
}

// ===============================
// ====== Data Type ==============
// ===============================
#[test]
fn explicit() {
    let  age: i32 = 20;
    println!("{}", age);
}

#[test]
fn number() {
    let  a: i8 = 10;
    println!("{}", a);

    let  b: f32 = 10.8;
    println!("{}", b);
}

#[test]
fn number_conversion() {
    let  a: i8 = 10;
    println!("{}", a);

    let  b: i32 = a as i32;
    println!("{}", b);

    let  c: i64 = b as i64;
    println!("{}", c);

    let d: i64 = 1000000000;
    let e: i8 = d as i8; 
    println!("{}", e)
}

// ===============================
// ====== comparison Operation ======
// ===============================
#[test]
fn comparison() {
    let x = 10;
    let y = 8;

    let a: bool = x > y;

    println!("{}", a)
}


// ===============================
// ====== character ======
// ===============================
#[test]
fn char() {
    let x = 'a';  //petik 1 cuma bisa 1 character 
    let y = 'b';

    println!("{} {}", x, y)
}

// ===============================
// ====== coumpund  data type ======
// ===============================
#[test]
fn tuple() {
    let data: (i32, f32, bool) = (10, 10.3, true);

    println!("{:?}", data);

    let a = data.0;
    println!("{}", a)
}

#[test]
fn destructuring_tuple() {
    let data: (i32, f32, bool) = (10, 10.3, true);

    let (a, b, _) = data;
    println!("{} {} ", a, b)
}

#[test]
fn mutable_tuple() {
    let mut data: (i32, f32, bool) = (10, 10.3, true);

    let (a, b, c) = data;
    println!("{} {} {}", a, b, c);

    data.0 = 100;
    data.1 = 11.3;
    data.2 = false;
    println!("{:?} ", data)
}


