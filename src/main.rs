// src/main.rs
use axum::{routing::get, Router, Extension};
use maud::{html, Markup};
use conexion::establecer_conexion;
use sqlx::PgPool;

#[derive(Debug, sqlx::FromRow)]
struct Paises {
    id: i32,
    nombre: String,
}

#[tokio::main]
async fn main() {
    let pool = establecer_conexion().await.expect("No se pudo conectar a la DB");

    let app = Router::new()
        .route("/paises", get(listar_paises))
        .layer(Extension(pool));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("🚀 Servidor corriendo en http://localhost:3000/paises");
    axum::serve(listener, app).await.unwrap();
}

async fn listar_paises(Extension(pool): Extension<PgPool>) -> Markup {
    
    let lista_paises = sqlx::query_as::<_, Paises>(
        "SELECT id, nombre FROM paises"
    )
        .fetch_all(&pool)
        .await
        .unwrap_or_else(|_| vec![]);

    let num_paises = lista_paises.len();

    html! {
        (maud::DOCTYPE)
        html {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title { "Lista de Países" }
            }
            body {
                div id="menu" { "Menú de Navegación" }

                div id="tablaExt" {
                    div id="titulo" {
                        h1 {
                            "Lista de países ("
                            // 2. CORREGIDO: Usamos num_paises
                            span id="contador" { (num_paises) }
                            ")"
                        }
                    }

                    @for p in &lista_paises {
                        @let id_str = format!("pais_{}", p.id);

                        div class="pais" id=(id_str) {
                            div class="casilla col-id" { (p.id) }
                            div class="casilla col-nombre" { (p.nombre) }
                        }
                    } 
                }
            }
        }
    }
}