//--- Module d'affichage ---

pub fn affiche(grille: &Vec<Vec<u8>>) {
    
    for ligne in grille {
        for case in ligne {
            print!(" {case} ")
        }
        println!("")
    }

    println!("");
}

//--- Module de MàJ ---

pub fn refresh(my_world: &Vec<Vec<u8>>, n:i32) -> Vec<Vec<u8>> {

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
                if my_world[voisin.0 as usize][voisin.1 as usize] == 0 {
                    compte_voisins_ij = compte_voisins_ij + 1
                }
            }
            //compte_voisin_ij est le nombre de voisins de la cellule (i, j)

            //Cellule (i, j)
            let cellule_ij = my_world[i as usize][j as usize];

            if cellule_ij == 1 {//Si la cellule est morte
                if compte_voisins_ij == 3 { //Et qu'elle a 3 voisins : elle vit
                    my_world_next[i as usize][j as usize] = 0;
                }
            } else if cellule_ij == 0 {//Si la cellule est vivante
                if !(compte_voisins_ij == 2 || compte_voisins_ij == 3) { //et qu'elle n'a pas 2 ou 3 voisins, elle meurt
                    my_world_next[i as usize][j as usize] = 1;
                }
            //En cas d'anomalie : la cellule est morte par défaut.
            } else {my_world_next[i as usize][j as usize] = 1;}

        }
    }

    return my_world_next
}

//--- Banque des structures usuelles ---

pub fn _banque_structure(nom:&str)-> Vec<Vec<u8>> {
    let blank = vec![
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    ];

    let blinker = vec![
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 0, 0, 0, 1, 1],
                    vec![1, 1, 0, 0, 0, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    vec![1, 1, 1, 1, 1, 1, 1, 1],
                    ];
    if nom == "blinker" {
        return blinker
    } else {
        return blank
    }
}