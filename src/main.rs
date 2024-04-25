mod database;
mod models;
mod repository;

use std::env;
use axum::routing::get;
use chrono::Local;
use dotenv::dotenv;
use serde::Serialize;
use socketioxide::{
    extract::{Data, SocketRef, State},
    SocketIo,
};
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;
use tracing::info;
use tracing_subscriber::FmtSubscriber;
use crate::database::db::establish_connection;
use crate::repository::{coordinates, messages};

#[derive(Debug, serde::Deserialize)]
struct MessageIn {
    room: String,
    text: String,
    user_name: String,
}

#[derive(serde::Serialize)]
struct Messages {
    messages: Vec<messages::Message>,
}


#[derive(Debug, serde::Deserialize, Serialize)]
struct CoordinatesIn {
    latitud: String,
    longitud: String,
    user_name: String,
    user_id: i32,
    room_map: String,
    company: String
}

#[derive(serde::Serialize)]
struct Coordinates {
    coordinates: Vec<coordinates::Coordinates>,
}

async fn on_connect(socket: SocketRef) {
    info!("socket connected: {}", socket.id);

    socket.on(
        "get_coordinates",
        |socket: SocketRef, Data::<String>(user_id), store: State<coordinates::CoordinatesStore>| async move {
            info!("Received join: {:?}", user_id);
            let _ = socket.leave_all();
            let _ = socket.join(user_id.clone());
            let coordinates = store.get(&user_id).await;
            let _ = socket.emit("list_coordinates", Coordinates { coordinates });
        },
    );

    socket.on(
        "coordinates",
        |socket: SocketRef, Data::<CoordinatesIn>(data), store: State<coordinates::CoordinatesStore>| async move {
            info!("Received Coordinates: {:?}", data);

            let response = coordinates::Coordinates {
                latitud: data.latitud,
                longitud: data.longitud,
                user_name: data.user_name,
                user_id: data.user_id,
                company: data.company,
                date: Local::now(),
            };

            store.insert(&data.room_map, response.clone()).await;

            let socket_within = socket.within(data.room_map);
            //println!("socket_within: {:?}", socket_within);

            let emit_result = socket_within.emit("coordinates", response.clone());

            match emit_result {
                Ok(_) => {
                    // El mensaje se envió correctamente
                    println!("Mensaje de coordenadas enviado correctamente: {:?}", response);
                }
                Err(err) => {
                    // Ocurrió un error al enviar el mensaje
                    println!("Error al enviar el mensaje de coordenadas: {}", err);
                    // Aquí puedes agregar cualquier lógica de manejo de errores adicional
                }
            }

            //Insertamos en la base de datos

            // Establece la conexión
            let pool = match establish_connection().await {
                Ok(pool) => pool,
                Err(err) => {
                    eprintln!("Error al establecer la conexión: {}", err);
                    // Continuar con la ejecución
                    return;
                }
            };

            // Define los valores para la inserción
            let user_id: &str = &response.user_id.to_string();
            let company: &str = &response.company;
            let user_name: &str = &response.user_name;
            let date: &str = &response.date.to_string();
            let latitud: &str = &response.latitud;
            let longitud: &str = &response.longitud;

            // Ejecuta la inserción
            if let Err(err) = sqlx::query!("INSERT INTO public.user_geolocation (user_id, user_name, date, latitud, longitud, company ) VALUES ($1, $2, $3, $4, $5, $6)",
                user_id, user_name, date, latitud, longitud, company)
                .execute(&pool)
                .await
            {
                eprintln!("Error al ejecutar la inserción: {}", err);
                // Continuar con la ejecución
            } else {
                println!("Inserción exitosa.");
            }
        },
    );

    // socket.on(
    //     "join",
    //     |socket: SocketRef, Data::<String>(room), store: State<state::MessageStore>| async move {
    //         info!("Received join: {:?}", room);
    //         let _ = socket.leave_all();
    //         let _ = socket.join(room.clone());
    //         let messages = store.get(&room).await;
    //         let _ = socket.emit("messages", Messages { messages });
    //     },
    // );
    //
    // socket.on(
    //     "message",
    //     |socket: SocketRef, Data::<MessageIn>(data), store: State<state::MessageStore>| async move {
    //         info!("Received message: {:?}", data);
    //
    //         let response = state::Message {
    //             text: data.text,
    //             user: format!("anon-{}", socket.id),
    //             user_name: data.user_name,
    //             date: chrono::Local::now(),
    //         };
    //
    //         store.insert(&data.room, response.clone()).await;
    //
    //         let _ = socket.within(data.room).emit("message", response);
    //     },
    // );
}

async fn handler(axum::extract::State(io): axum::extract::State<SocketIo>) {
    info!("handler called");
    let _ = io.emit("hello", "world");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing::subscriber::set_global_default(FmtSubscriber::default())?;

    let messages = messages::MessageStore::default();
    let coordinates = coordinates::CoordinatesStore::default();

    let (layer, io) = SocketIo::builder()
        .with_state(messages)
        .with_state(coordinates)
        .build_layer();

    io.ns("/", on_connect);

    let app = axum::Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/hello", get(handler))
        .with_state(io)
        .layer(
            ServiceBuilder::new()
                .layer(CorsLayer::permissive())
                .layer(layer),
        );

    info!("Starting server");

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:80").await.unwrap();
    axum::serve(listener, app).await.unwrap();

    Ok(())
}