// src/layout.rs
use maud::{html, Markup, DOCTYPE};

pub fn lista_layout(titulo_pagina: &str, contenido: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title { (titulo_pagina) }
                link rel="stylesheet" href="/assets/styles.css";
            }
            body class="overscroll-none min-h-screen flex justify-center items-start pt-[80px] pb-[80px] bg-[#F5F5F7] font-sans m-0" {

                div class="flex flex-col bg-[#FbFbFb] p-[30px] rounded-[35px] shadow-[0_10px_15px_rgba(0,0,0,0.3)] w-[90%] max-w-[1100px] h-auto" {
                    (contenido)
                }

                script src="/assets/main.js" {}
            }
        }
    }
}