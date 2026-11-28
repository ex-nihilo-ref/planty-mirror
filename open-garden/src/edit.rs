use planty_protocol::PlantId;

use crate::beet::Beet;
use crate::plant::Plant;

#[derive(Debug)]
pub enum Edit {
    Insert(PlantId, Plant),
    Remove(PlantId),
    Batch(Vec<Edit>),
    Replace(Box<Beet>),
}
