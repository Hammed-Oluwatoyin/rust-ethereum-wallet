mod components;

use app_config::AppRoute;
use components::layout::AppLayout;

use wallet_screens::components::{
    dashboard::Dashboard
};



use yew::prelude::*;
use yew_router::{BrowserRouter, Switch};

#[function_component(App)]
fn app() -> Html {
    let render = move |route: AppRoute| {
        #[allow(unreachable_patterns)]
        match route {
            AppRoute::Dashboard => html! {
                <AppLayout> 
                    <Dashboard />
                </AppLayout>    
               
            },
            AppRoute::Transfer => html! {
                <AppLayout>
                    {"Transfer"}
                </AppLayout>               
            },
            AppRoute::Transactions => html! {
                <AppLayout>
                    {"Transactions"}
                </AppLayout>               
            },

            // Add handlers for the rest of your routes here:
            _ => html! { <h1>{"Not Found"}</h1> },
        }
    };

    html! {
        <BrowserRouter>
            <Switch<AppRoute> render={render} />
          </BrowserRouter>   
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
