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


// ===============================
// ====== unit ======
// ===============================
fn unit() {
    println!("Tuple kosong")
}

#[test]
fn test_unit() {
    let result: () = unit();
    println!("{:?}", result);

    let unit: () = ();
    println!("{:?}", unit);
}

// ===============================
// ====== Array ======
// ===============================
#[test]
fn array() {
    let array: [i32; 5] = [1, 2, 3, 4, 5];
    println!("{:?}", array);

    let a = array[0];
    let b = array[1];

    println!("{} {}", a, b);

    let mut array2: [i32; 5] = [1, 2, 3, 4, 5];
    
    array2[0] = 10;
    array2[1] = 20; 

    println!("{:?}", array2);

    let length = array2.len();
    println!("{}", length);
}

#[test]
fn two_dimensional_array() {
    let matrix: [[i32; 3]; 2] = [
        [1, 2, 3],
        [4, 5, 6]
    ];

    println!("{:?}", matrix);

    println!("{:?}", matrix[0][0]);
    println!("{:?}", matrix[0][1]);
    println!("{:?}", matrix[0][2]);

    println!("{:?}", matrix[1][0]);
    println!("{:?}", matrix[1][1]);
    println!("{:?}", matrix[1][2]);
}

// ===============================
// ====== Variabel scope ======
// ===============================
#[test]
fn variable_scope() {
    let eko = 1;

    {
        println!("{}", eko);

        let setiawan = 2;
        println!("{}", setiawan);
    }

    println!("{}", eko);
    // println!("{}", setiawan); //error
}

// ===============================
// ====== STACK & HEAP ======
// ===============================
#[test]
fn stack_heap() {
    function_a();
}

#[test]
fn function_a() {
    let a = 10; // disimpan di stack karena fix (integer itu fix)
    let b = String::from("Rizky"); // akan disimpan di heap (String itu tidak fix/bisa berubah)

    println!("{} {}", a, b);
}

// ===============================
// ====== &str (string slice) =>disimpan di stack ======
// ===============================
#[test]
fn string() {
    let name: &str = "  Rizky Cahyono Putra";
    let trim: &str = name.trim();

    println!("{}", name);
    println!("{}", trim);

    let mut username: &str = "Rizky";
    username = "Cahyono";

    // sebenarnnya username yang pertama datanya tidak diganti, tapi dibikin baru sama yang kedua (karena fix)
    // jadi seolah olah ada 2 data username 
    println!("{}", username); 
}

// ===============================
// ====== String =>disimpan di heap =====
// ===============================
#[test]
fn string_type() {
    let mut name: String = String::from("Rizky Cahyono");
    println!("{}", name);

    name.push_str(" Putra"); //push_str menambahkan string tanpa menambah heap
    println!("{}", name);

    let replace = name.replace("Rizky", "Budi"); // harus dimasukan variabel karena replare itu membuat heap baru
    println!("{}", replace);
}

// ===============================
// ====== Ownership =====
// ===============================
#[test]
fn data_copy() {
    let a = 10;
    let mut b = a; // seolah-olah b copy dari a, jadi ada 2 data (hanya terjadi di stack)

    b = 20;

    println!("{} {}", a, b)
}

#[test]
fn ownership_movement() {
    let name1: String = String::from("Rizky");
    println!("{}", name1);

    // ownership dipindah dari name1 ke name2, jadi name1 sudah tidak bisa diakses (hanya di heap)
    let name2: String = name1;
    println!("{}", name2);
    // println!("{}", name1); // tidak bisa diakses
}

#[test]
fn clone() {
    let name1: String = String::from("Rizky");
    let name2: String = name1.clone();  // konsepnya sama seperti copy di stack, tetapi ini di heap

    println!("{} {}", name1, name2);
}

// ===============================
// ====== Ownership =====
// ===============================
#[test]
fn if_expression() {
    let value = 4;
    let result: &str = if value < 5 {
        "Bad"
    } else if value >= 10 {
        "Standard"
    } else {
        "Good"
    };

    println!("{}", result);
}

// ===============================
// ====== Looping =====
// ===============================

#[test]
fn loop_label() {
    let mut number = 1;

    'outer: loop {
        let mut i = 1;

        loop {
            if number > 10 {
                break 'outer;
            }

            println!("{} X {} = {}", number, i, number *  i);

            i += 1;
            if i > 10 {
                break;
            }
        }

        number += 1;
    }
}

#[test]
fn while_loop() {
    let mut counter = 0;

    while counter <= 10 {
        if counter % 2 == 0 {
            println!("Counter: {}", counter);
        }

        counter += 1;
    }
}

#[test]
fn array_iteration() {
    let mut index = 0;
    let array: [&str; 5] = ["A", "B", "C", "D", "E"];

    while index < array.len() {
        println!("Value: {}", array[index]);

        index += 1;
    }
}

#[test] 
fn array_iteration_for_loop() {
    let array: [&str; 5] = ["A", "B", "C", "D", "E"];

    for value in array {
        println!("Value: {}", value)
    }
}

#[test]
fn range_exclusive() {
    let range = 0..5; // dari 0 sampai 4 menghitungnnya
    println!("Start {}", range.start);
    println!("End {}", range.end);

    let array: [&str; 5] = ["A", "B", "C", "D", "E"];

    for i in range {
        println!("{}", array[i]);
    }

    //bisa juga
    for i in 0..5 {
        println!("{}", array[i]);
    }
}

#[test]
fn range_inclusif() {
    let range = 0..=4; // dari 0 sampai 4 menghitungnnya
    println!("Start {}", range.start());
    println!("End {}", range.end());

    let array: [&str; 5] = ["A", "B", "C", "D", "E"];

    for i in range {
        println!("{}", array[i]);
    }

    //bisa juga
    for i in 0..=4 {
        println!("{}", array[i]);
    }
}