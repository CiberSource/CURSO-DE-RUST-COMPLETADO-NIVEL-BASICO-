// Hola Mundo 🙈🦅🐥

use std::collections::{HashMap, HashSet};

 fn main() {
    println!("Hello, world!");

// Variables 🌭🍥🍷

let mut my_string: &str = "Esto es una cadena de texto";
println!("{my_string}");

my_string = "Aqui cambio el valor de la cadena de texto";
println!("{my_string}");

let my_string2: String = String::from("Esto es otra cadena de texto");
print!("{my_string2}");

let mut my_int: i32 = 7;
my_int = my_int + 4;
println!("{my_int}");
println!("{}", my_int -1);
println!("{my_int}");

println!("Esto es el valor de la variable my_int: {}", my_int);

let my_int64: i64 = 7;
println!("{my_int64}");

let my_float: f64 = 6.5;
println!("{my_float}");

let my_float2: f32 = 6.5;
println!("{my_float2}");

let mut my_bool: bool = false;
my_bool = true;
println!("{my_bool}");

// Constantes 🌼❄💘

const MY_CONST: &str = "Mi propiedad constante";
println!("{MY_CONST}");

// Control de flujo 🏈🎯🏆

if my_int == 10 && my_string == "Hola" {
    println!("El valor es 10")
} else if my_int == 11 || my_string == "Hola" {
    println!("El valor es 11")
} else {
    println!("El valor no es 10 ni 11")
}

// Lista 🎮🧸🔔

let mut my_list: Vec<&str> = vec!["Brais", "Moure", "@mouredev"];
my_list.push("Brais");
println!("{:?}", my_list);
println!("{}", my_list[1]);

// Set 💣🥟🍤

let mut my_set: HashSet<&str> = vec!["Brais", "Moure", "@mouredev"].into_iter().collect();
my_set.insert("Brais");
println!("{:?}", my_set);

// Mapas 🍸🥝🌲

let mut my_map: HashMap<&str, i32> = vec![("Brais", 36), ("Mabeliquily", 45), ("Demegorash", 96),]
    .into_iter() 
    .collect();
println!("{:?}", my_map);

// Bucles 🛕🗽🏹

for value in &my_list {
    println!("{}", value);
}

for value in &my_set {
    println!("{}", value);
}

for (key, value) in &my_map {
    println!("{} {}", key, value);
}

let mut my_counter: usize = 0;
while my_counter < my_list.len() {
    println!("{}", my_list[my_counter]);
    my_counter += 1;   
}

 // Funciones 🍖🌈💙
    my_function();

    // Estructuras 🍬🍭🍫
    let my_struct = MyStruct::new("Brais", 36);
    println!("{} {}", my_struct.name, my_struct.age);
}

fn my_function() {
    println!("Esto es una función");
}

struct MyStruct {
    name: String,
    age: i32,
}

impl MyStruct {
    fn new(name: &str, age: i32) -> MyStruct {
        MyStruct {
            name: String::from(name),
            age,
        }
    }
}