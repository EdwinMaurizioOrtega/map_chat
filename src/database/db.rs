use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};

pub async fn establish_connection() -> Result<PgPool, sqlx::Error> {
    // Configura las opciones de conexión
    let options = PgConnectOptions::new()
        .host("localhost")
        .port(5432) // Puerto predeterminado de PostgreSQL
        .database("postgres")
        .username("postgres")
        .password("hththt");

    // Crea un pool de conexiones PostgreSQL y devuelve el resultado
    PgPoolOptions::new()
        .max_connections(5) // Número máximo de conexiones en el pool
        .connect_with(options)
        .await
}
