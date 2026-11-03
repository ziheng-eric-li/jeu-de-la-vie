//use std::char::Upper;

fn main() {
    
    let my_world = vec![
                    vec!["#", "#", "#", "#", "#"],
                    vec!["#", "o", "o", "o", "#"],
                    vec!["#", "o", "#", "o", "#"],
                    vec!["#", "o", "#", "o", "#"],
                    vec!["#", "#", "#", "#", "#"],
                    ];
    

    //Mise à jour du visuel : affichage de la grille
    affiche(my_world.clone());

    let n:i32 = (my_world[0].len() - 1) as i32;

    //Crée une copie de l'instant t, à modifier pour devenir l'instant t+dt
    let mut my_world_next = my_world.clone();

    //Parcoure les cellules à l'instant t
    for i in 1..n {
        for j in 1..n {

            //Liste des cases intéressantes
            let voisins = [
                (i-1, j-1), (i, j-1), (i+1, j-1),
                (i-1, j), (i+1, j),
                (i-1, j+1), (i, j+1), (i+1, j+1),
            ];

            //Comptage des voisins
            let mut compte_voisins_ij = 0;

            for voisin in voisins {
                if my_world[voisin.0 as usize][voisin.1 as usize] == "o" {
                    compte_voisins_ij = compte_voisins_ij + 1
                }
            }
            //compte_voisin_ij est le nombre de voisins de la cellule (i, j)
            //println!("{}", compte_voisins_ij) //TEST

            //Cellule (i, j)
            let cellule_ij = my_world[i as usize][j as usize];

            if cellule_ij == "#" {//Si la cellule est morte
                if compte_voisins_ij == 3 { //Et qu'elle a 3 voisins : elle vit
                    my_world_next[i as usize][j as usize] = "o";
                }
            } else if cellule_ij == "o" {//Si la cellule est vivante
                if !(compte_voisins_ij == 2 || compte_voisins_ij == 3) { //et qu'elle n'a pas 2 ou 3 voisins, elle meurt
                    my_world_next[i as usize][j as usize] = "#";
                }
            //En cas d'anomalie : la cellule est morte par défaut.
            } else {my_world_next[i as usize][j as usize] = "#";}

        }
    }


}

fn affiche(grille: Vec<Vec<&str>>) {
    for ligne in grille {
        for case in ligne {
            print!(" {case} ")
        }
        println!("")
    }
}
