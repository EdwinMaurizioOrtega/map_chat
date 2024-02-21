use std::collections::{HashMap, VecDeque};
use serde::Serialize;
use tokio::sync::RwLock;

#[derive(serde::Serialize, Clone, Debug)]
pub struct Coordinates {
    pub latitud: String,
    pub longitud: String,
    pub user_name: String,
    pub date: chrono::DateTime<chrono::Utc>,
}

pub type RoomStore = HashMap<String, VecDeque<Coordinates>>;

#[derive(Default)]
pub struct CoordinatesStore {
    pub coordinates_data: RwLock<RoomStore>,
}

impl CoordinatesStore {
    pub async fn insert(&self, room_map: &String, message: Coordinates) {
        let mut binding = self.coordinates_data.write().await;
        let messages = binding.entry(room_map.clone()).or_default();
        messages.push_front(message);
        messages.truncate(20);
    }

    pub async fn get(&self, room_map: &String) -> Vec<Coordinates> {
        let messages = self.coordinates_data.read().await.get(room_map).cloned();
        messages.unwrap_or_default().into_iter().rev().collect()
    }
}
