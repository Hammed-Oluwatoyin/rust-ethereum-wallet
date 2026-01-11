use app_config::AppRoute;
use wonopui::*;
use yew::prelude::*;

#[function_component(AppMenu)]
pub fn app_menu() -> Html {
    html! {
        <SidebarColumn>
            <SidebarHeading>
                {"Main Menu"}
            </SidebarHeading>
        </SidebarColumn>
    }
}

