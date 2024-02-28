use std::collections::{HashMap, VecDeque};
use tokio::sync::RwLock;

#[derive(serde::Serialize, Clone, Debug)]
pub struct Coordinates {
    pub latitud: String,
    pub longitud: String,
    pub user_name: String,
    pub user_id: i32,
    pub date: chrono::DateTime<chrono::Utc>,
}

pub type RoomStore = HashMap<String, VecDeque<Coordinates>>;

#[derive(Default)]
pub struct CoordinatesStore {
    pub coordinates_data: RwLock<RoomStore>,
}

impl CoordinatesStore {
    pub async fn insert(&self, room_map: &String, coordinated: Coordinates) {
        let mut binding = self.coordinates_data.write().await;
        let coordinates = binding.entry(room_map.clone()).or_default();
        if let Some(index) = coordinates.iter().position(|m| m.user_id == coordinated.user_id) {
            // Si se encuentra una coordenada con el mismo user_id, eliminarlo
            coordinates.remove(index);
        }

        // Agregar el nuevo mensaje al frente de la lista
        coordinates.push_front(coordinated);

        // Limitar la cantidad de mensajes en la sala a 100
        coordinates.truncate(100);

        println!("Lista Coordenadas: {:?}", coordinates);

    }

    pub async fn get(&self, room_map: &String) -> Vec<Coordinates> {
        let coordinates = self.coordinates_data.read().await.get(room_map).cloned();
        coordinates.unwrap_or_default().into_iter().rev().collect()
    }
}
