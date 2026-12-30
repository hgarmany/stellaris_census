use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc
};

use serde::{
    Serialize,
    Deserialize
};

use crate::{
    date::Date,
    country::Country,
    species::Species,
    star::Star,
    world::World
};

pub type Shared<T> = Rc<RefCell<T>>;
pub type SharedMap<T> = HashMap<u32, Shared<T>>;

#[derive(PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub country_id: u32
}

pub struct Census {
    pub date: Date,
    pub players: Vec<Player>,
    pub worlds: SharedMap<World>,
    pub stars: SharedMap<Star>,
    pub species: SharedMap<Species>,
    pub countries: SharedMap<Country>
}