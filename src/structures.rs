//Structure d'un monde de taille fixe
pub struct World {

    pub taille : u32,
    pub grille : Vec<Vec<u8>>,

}

pub fn init_world(le_array : Vec<Vec<u8>>) -> World {
    let my_world = World{

        taille : (le_array[0].len() - 1) as u32,
        grille : le_array.clone(),

    };

    my_world
}
