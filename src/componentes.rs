// src/componentes.rs
use maud::{html, Markup};

pub fn componente_fila(id_str: &str, contenido: Markup) -> Markup {
    html! {
        div id=(id_str) class="flex items-center gap-[10px] bg-[#FbFbFb] p-[10px] rounded-[15px] mb-[8px] w-full" {
            (contenido)
        }
    }
}

pub fn componente_id(id: i32) -> Markup {
    html! {
        div class="w-[30px] h-[30px] flex justify-center items-center rounded-full flex-[0_0_30px] bg-[#D2D7DF] font-bold text-[1em]" {
            (id)
        }
    }
}

pub fn componente_casilla(texto: &str) -> Markup {
    html! {
        div class="flex-1 min-w-0 p-[10px] bg-white rounded-[20px] text-center text-[0.9em] overflow-hidden whitespace-nowrap text-ellipsis shadow-[0_2px_5px_rgba(0,0,0,0.3)]" {
            (texto)
        }
    }
}

pub fn componente_boton(href: &str, texto: &str) -> Markup {
    html! {
        div class="w-[120px] flex-0" {
            a href=(href) class="inline-flex items-center justify-center no-underline text-black w-full h-[35px] rounded-[18px] border-none bg-[#e9e9e9] cursor-pointer font-bold text-[0.8em] transition-colors duration-200 shadow-[0_2px_5px_rgba(0,0,0,0.3)] hover:bg-[#aeb5c097] hover:shadow-[0_10px_15px_rgba(255,255,255,0.936)]" {
                (texto)
            }
        }
    }
}