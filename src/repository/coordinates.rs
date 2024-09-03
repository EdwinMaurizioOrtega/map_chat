use std::collections::{HashMap, VecDeque};
use tokio::sync::RwLock;
use crate::database::db::establish_connection;

#[derive(serde::Serialize, Clone, Debug)]
pub struct Coordinates {
    pub latitud: String,
    pub longitud: String,
    pub user_name: String,
    pub company: String,
    pub user_id: i32,
    pub date: chrono::DateTime<chrono::Local>,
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
        // if let Some(index) = coordinates.iter().position(|m| m.user_id == coordinated.user_id) {
        //     // Si se encuentra una coordenada con el mismo user_id, eliminarlo
        //     coordinates.remove(index);
        // }

        // Agregar el nuevo mensaje al frente de la lista
        coordinates.push_front(coordinated);

        // Limitar la cantidad de mensajes en la sala a 5000
        coordinates.truncate(5000);

        println!("Lista Coordenadas: {:?}", coordinates);

        // // Establecer la conexión a la base de datos
        // let connection = establish_connection().await;
        //
        // // Convertir las coordenadas a la estructura utilizada por Diesel para la inserción
        // let db_coordinates = DbCoordinates {
        //     latitud: coordinated.latitud,
        //     longitud: coordinated.longitud,
        //     user_name: coordinated.user_name,
        //     user_id: coordinated.user_id,
        //     date: coordinated.date,
        // };
        //
        // // Insertar las coordenadas en la base de datos utilizando Diesel
        // diesel::insert_into(coordinates::table)
        //     .values(&NewCoordinate {
        //         latitud: coordinated.latitud.clone(),
        //         longitud: coordinated.longitud.clone(),
        //         user_name: coordinated.user_name.clone(),
        //         user_id: coordinated.user_id,
        //         date: coordinated.date,
        //     })
        //     .execute(&mut connection)
        //     .expect("Error al insertar coordenadas en la base de datos");

    }

    pub async fn get(&self, room_map: &String) -> Vec<Coordinates> {
        let coordinates = self.coordinates_data.read().await.get(room_map).cloned();
        coordinates.unwrap_or_default().into_iter().rev().collect()
    }
}
