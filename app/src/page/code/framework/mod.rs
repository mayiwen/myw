use crate::{
    myw::{self, button::Button},
    util::open_url,
};
use leptos::prelude::*;
/// Renders the home page of your application.
#[component]
pub fn I() -> impl IntoView {
    view! {
        <div style="text-align: center">
            <myw::Gap/>
            <h1>
                框架
            </h1>
            <myw::Gap h=30/>
            <myw::Gap h=30/>
            <Button style="transform: scale(1.4); transform-origin: center" on_click=move |_| {
                open_url("https://github.com/mayiwen/nuoruo_network_programming_framework");
            }>了解更多</Button>
            <myw::Gap h=30/>
        </div>
    }
}
