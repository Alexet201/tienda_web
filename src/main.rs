// src/main.rs
use axum::{routing::get, Router, Extension};
use maud::{html, Markup};
use conexion::establecer_conexion;
use sqlx::PgPool;
use tower_http::services::ServeDir;
mod componentes;
mod layout;

#[derive(Debug, sqlx::FromRow)]
struct Paises {
    id: i32,
    nombre: String,
}

#[tokio::main]
async fn main() {
    let pool = establecer_conexion().await.expect("❌ No se pudo conectar a la DB");

    let app = Router::new()
        .route("/paises", get(listar_paises))
        .nest_service("/assets", ServeDir::new("assets"))
        .layer(Extension(pool));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("🚀 Servidor corriendo en http://localhost:3000/paises");
    axum::serve(listener, app).await.unwrap();
}

async fn listar_paises(Extension(pool): Extension<PgPool>) -> Markup {
    let lista_paises = sqlx::query_as::<_, Paises>("SELECT id, nombre FROM paises")
        .fetch_all(&pool)
        .await
        .unwrap_or_else(|_| vec![]);

    let num_paises = lista_paises.len();
    let titulo_pagina = "Módulo Países";

    let cuerpo_paises = html! {
        // --- TÍTULO ---
        div class="text-center rounded-[80px] bg-[#FbFbFb] py-[7px] text-[0.8em] mb-[20px]" {
            h1 class="text-[#1D1D1F] text-2xl font-bold" {
                "Lista de países (" span id="contador" { (num_paises) } ")"
            }
        }

        // --- BUCLE TOTALMENTE GENÉRICO Y PROTEGIDO ---
        @for p in &lista_paises {
            @let id_str = format!("pais_{}", p.id);

            // Invocamos el componente contenedor de la fila
            (componentes::componente_fila(&id_str, html! {
                // Le inyectamos los componentes internos ordenados
                (componentes::componente_id(p.id))
                (componentes::componente_casilla(&p.nombre))
            }))
        }
    };

    layout::lista_layout(titulo_pagina, cuerpo_paises)
}