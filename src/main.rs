//use std::char::Upper;

//Importe la bibliothèque pour 
use std::thread;
use std::time::Duration;

mod affichage;

use affichage::{affiche, refresh, _banque_structure};

fn main() {
    
    //let mut my_world:Vec<Vec<u8>> = vec![
    //                vec![1, 1, 1, 1, 1, 1, 1, 1],
    //                vec![1, 1, 1, 1, 1, 1, 1, 1],
    //                vec![1, 1, 1, 1, 1, 1, 1, 1],
    //                vec![1, 1, 1, 0, 0, 0, 1, 1],
    //                vec![1, 1, 0, 0, 0, 1, 1, 1],
    //                vec![1, 1, 1, 1, 1, 1, 1, 1],
    //                vec![1, 1, 1, 1, 1, 1, 1, 1],
    //                vec![1, 1, 1, 1, 1, 1, 1, 1],
    //                ];
    
    let mut my_world = _banque_structure("blinker");

    let n:i32 = (my_world[0].len() - 1) as i32;
    let temps:u32 = 10;
    let mut compteur:u32 = 0;

    //Mise à jour du visuel : affichage de la grille

    while compteur <= temps {

        println!("t = {compteur}"); //Affiche l'instant t
        affiche(&my_world); //Affiche la grille
        
        my_world = refresh(&my_world, n); //Met à jour la grille
        compteur += 1; //------------------ Met à jour l'instant
        
        thread::sleep(Duration::from_millis(400)); //Attendre 400ms, cf. Github
        print!("\x1B[2J"); //Effacer la page, cf. Github

    }
    
}


