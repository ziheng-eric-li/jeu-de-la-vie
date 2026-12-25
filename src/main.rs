//use std::char::Upper;

//Importe la bibliothèque pour 
use std::thread;
use std::time::Duration;

//use minifb::Window;
//use minifb::WindowOptions;

mod mod_maj;
use mod_maj::{*};

mod mod_affiche;
use mod_affiche::{affiche};

mod structures;
use structures::*;

use crate::mod_affiche::super_affiche;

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
    

    //--- ---------------------------- ---
    //    Jeu de la vie - taille finie
    //--- ---------------------------- ---

    /*
    let mut my_world = init_world(_banque_structure("blinker"));

    let temps:u32 = 10;
    let mut compteur:u32 = 0;

    //Mise à jour du visuel : affichage et animation de la grille

    while compteur <= temps {

        println!("t = {compteur}"); //Affiche l'instant t
        affiche(&my_world); //Affiche la grille
        
        my_world = refresh(&my_world); //Met à jour la grille
        compteur += 1; //------------------ Met à jour l'instant
        
        thread::sleep(Duration::from_millis(400)); //Attendre 400ms, cf. Github
        print!("\x1B[2J"); //Effacer la page, cf. Github

    }
     */

    //--- ------------------------------ ---
    //    Jeu de la vie - taille infinie
    //--- ------------------------------ ---

    //--- TEMPORAIRE : structures stables à tester ---
    let le_blinker = vec![(0, 0), (1, 0), (2, 0), (1, 1), (2, 1), (3, 1)];
    let le_glider:Vec<(i32, i32)> = vec![(0, 0), (1, -1), (1, -2), (0, -2), (-1, -2)];

    let mut les_vivants_initiaux = vec![];
    for coordonnée in le_glider {
        les_vivants_initiaux.push(Point::new(coordonnée.0, coordonnée.1))
    }
    //--- ----------------------------------------- ---

    let mut my_super_world = makefrom_super_world(les_vivants_initiaux);

    let temps:u32 = 100;
    let mut compteur:u32 = 0;

    //Mise à jour du visuel : affichage et animation de la grille

    while compteur <= temps {

        println!("t = {compteur}"); //Affiche l'instant t
        super_affiche(&my_super_world);

        my_super_world = super_refresh(&my_super_world); //Met à jour la grille
        compteur += 1; //------------------ Met à jour l'instant
        
        thread::sleep(Duration::from_millis(400)); //Attendre 400ms, cf. Github
        print!("\x1B[2J"); //Effacer la page, cf. Github

    }

}


