//use minifb::Window;

//use crate::structures::{Super_World, World};
use crate::structures::*;

//--- Module d'affichage via terminal ---
//------ Version finie ------------------

pub fn affiche(my_world: &World) {
    for ligne in &my_world.grille {
        for case in ligne {
            if *case == 0 {
                print!("▓▓")
            } else {
                print!("░░")
            };
        }
        print!("\n")
    }

    println!("");
}

//--- Module d'affichage via terminal ---
//------ Version infinie ----------------

pub fn super_affiche(my_super_world: &Super_World) {
    let le_super_taille = my_super_world.super_taille();
    let taille_du_monde = 2 * my_super_world.super_taille() + 1;

    for i_y in 0..taille_du_monde {
        for i_x in 0..taille_du_monde {
            let le_curseur = Point::new(
                (i_x as i32) - (le_super_taille as i32),
                -(i_y as i32) + (le_super_taille as i32),
            );

            if my_super_world.les_vivants.contains(&le_curseur) {
                print!("▓▓")
            } else {
                print!("░░")
            }
        }
        print!("\n")
    }
}

/*fn super_buffer(taille: u32)-> World { //Crée un World rempli de 1 de taille 2*taille x 2*taille

    const taille_constante:u32 = taille;

    let v = vec![[1; 2*taille]; 2*taille];

    init_world(v)
}
*/

//--- Module d'affichage graphique ---
