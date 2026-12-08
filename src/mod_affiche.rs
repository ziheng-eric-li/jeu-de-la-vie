//use minifb::Window;
use crate::structures::World;

//--- Module d'affichage via terminal ---

pub fn affiche(my_world: &World) {
    
    for ligne in &my_world.grille {
        for case in ligne {
            print!(" {case} ")
        }
        println!("")
    }

    println!("");
}


//--- Module d'affichage graphique ---




