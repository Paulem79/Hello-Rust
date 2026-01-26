use std::cmp::Ordering;
use rand::RngExt;
use std::io;

fn main() {
    println!("Devinez le nombre !");

    let nombre_secret = rand::rng().random_range(1..101);

    println!("Le nombre secret est : {}", nombre_secret);

    println!("Veuillez entrer un nombre.");

    loop {
        let mut supposition = String::new();

        io::stdin()
            .read_line(&mut supposition)
            .expect("Échec de la lecture de l'entrée utilisateur");

        let supposition: i64 = supposition.trim().parse().expect("Veuillez entrer un nombre entier.");

        println!("Votre nombre : {}", supposition);

        match supposition.cmp(&nombre_secret) {
            Ordering::Less => println!("Le nombre est plus grand !"),
            Ordering::Equal => {
                println!("Bravo !");
                break;
            },
            Ordering::Greater => println!("Le nombre est plus petit !"),
        }
    }
}