use crate::structures::*;

//--- Module de MàJ ---

pub fn refresh(my_world: &World) -> World {
    //Crée une copie de l'instant t, à modifier pour devenir l'instant t+dt
    let mut my_world_next = my_world.grille.clone();

    //Parcoure les cellules à l'instant t
    for i in 1..my_world.taille {
        for j in 1..my_world.taille {
            //Liste des cases intéressantes
            let voisins = [
                (i - 1, j + 1),
                (i, j + 1),
                (i + 1, j + 1),
                (i - 1, j),
                /* (i, j), */ (i + 1, j),
                (i - 1, j - 1),
                (i, j - 1),
                (i + 1, j - 1),
            ];

            //Comptage des voisins
            let mut compte_voisins_ij = 0;

            for voisin in voisins {
                if my_world.grille[voisin.0 as usize][voisin.1 as usize] == 0 {
                    compte_voisins_ij = compte_voisins_ij + 1
                }
            }
            //compte_voisin_ij est le nombre de voisins de la cellule (i, j)

            //Cellule (i, j)
            let cellule_ij = my_world.grille[i as usize][j as usize];

            if cellule_ij == 1 {
                //Si la cellule est morte
                if compte_voisins_ij == 3 {
                    //Et qu'elle a 3 voisins : elle vit
                    my_world_next[i as usize][j as usize] = 0;
                }
            } else if cellule_ij == 0 {
                //Si la cellule est vivante
                if !(compte_voisins_ij == 2 || compte_voisins_ij == 3) {
                    //et qu'elle n'a pas 2 ou 3 voisins, elle meurt
                    my_world_next[i as usize][j as usize] = 1;
                }
            //En cas d'anomalie : la cellule est morte par défaut.
            } else {
                my_world_next[i as usize][j as usize] = 1;
            }
        }
    }

    let le_return: World = init_world(my_world_next);
    return le_return;
}

//--- Module de MàJ taille infinie ---

pub fn super_refresh(le_super_world: &Super_World) -> Super_World {
    //Crée une copie de l'instant t, à modifier pour devenir l'instant t+dt
    let le_super_world_previous = le_super_world.les_vivants.clone();
    let mut le_super_world_next = vec![];
    let taille_du_monde = (2 * le_super_world.super_taille() + 1) as i32;

    for i in 1..taille_du_monde {
        for j in 1..taille_du_monde {
            //Bugfix : problème issu du travail sur des i32 et des u32 simultanément
            let i_x = (le_super_world.super_taille() as i32) - i;
            let j_y = (le_super_world.super_taille() as i32) - j;

            //Liste des cases intéressantes
            let voisins = [
                (i_x - 1, j_y + 1),
                (i_x, j_y + 1),
                (i_x + 1, j_y + 1),
                (i_x - 1, j_y),
                /* (i_x, j_y), */ (i_x + 1, j_y),
                (i_x - 1, j_y - 1),
                (i_x, j_y - 1),
                (i_x + 1, j_y - 1),
            ];

            let mut point_voisins: Vec<Point> = vec![];

            for coordonnée in voisins {
                point_voisins.push(Point::new(coordonnée.0, coordonnée.1));
            }

            //Comptage des voisins
            let mut compte_voisins_ij = 0;

            for voisin in point_voisins {
                if le_super_world_previous.contains(&voisin) {
                    //Si cette case voisine est vivante
                    compte_voisins_ij += 1 //On compte un voisin en plus
                }
            }

            let cellule_ij = Point::new(i_x, j_y);

            //Si la cellule est morte
            if !(le_super_world_previous.contains(&cellule_ij)) {
                //Si la cellule n'est pas parmi les cellules vivantes
                if compte_voisins_ij == 3 {
                    //Si elle a trois voisins, elle devient vivante
                    le_super_world_next.push(cellule_ij)
                }
            } else {
                //Si la cellule est vivante
                if !(compte_voisins_ij == 2 || compte_voisins_ij == 3) { //Si n'a pas deux ou trois voisins
                    //alors elle meurt
                } else {
                    le_super_world_next.push(cellule_ij) //Sinon elle meurt
                }
            }
        }
    }

    let le_return: Super_World = makefrom_super_world(le_super_world_next);
    return le_return;
}

//--- Banque des structures usuelles ---

pub fn _banque_structure(nom: &str) -> Vec<Vec<u8>> {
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
        return blinker;
    } else {
        return blank;
    }
}
