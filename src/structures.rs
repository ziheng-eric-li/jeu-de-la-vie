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

//Structure d'un monde de taille variable


#[derive(Clone)]
pub struct Point {
    pub x : i32,
    pub y : i32,
}

impl Point {
    pub fn new(le_x:i32, le_y:i32)-> Point {
        Point{
            x: le_x,
            y: le_y,
        }
    }
}

impl PartialEq for Point {

    fn eq(&self, other: &Self) -> bool {
        (self.x == other.x) & (self.y == other.y)
    }

}


pub struct Super_World {

    pub les_vivants : Vec<Point>, //Un array de coordonnées des cases vivantes, les autres sont considérées mortes.

}

impl Super_World {

    pub fn super_taille(&self) -> u32 {
        
        let mut max_xy:u32 = 5;

        for point in &self.les_vivants {
            if point.x.abs() as u32 >= max_xy {max_xy = point.x.abs() as u32 + 1};
            if point.y.abs() as u32 >= max_xy {max_xy = point.y.abs() as u32 + 1};
        };

        max_xy
    }

    pub fn super_plus(self, le_point : Point) -> Super_World {

        let mut les_points = self.les_vivants;
        les_points.push(le_point);
        let le_super_plus = refresh_super_world(les_points);

        le_super_plus

    }

}

pub fn init_super_world()-> Super_World {

    let aucun_point:Vec<Point> = vec![];
    let my_super_world = Super_World{

        les_vivants : aucun_point,

    };

    my_super_world
}

pub fn makefrom_super_world(le_les_vivants:Vec<Point>)-> Super_World {

    let my_super_world = Super_World{

        les_vivants : le_les_vivants,

    };

    my_super_world
}

pub fn refresh_super_world(les_points: Vec<Point>)-> Super_World {

    let my_super_world = Super_World{

        les_vivants : les_points,

    };

    my_super_world
}
