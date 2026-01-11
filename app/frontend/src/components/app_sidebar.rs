use wonopui::*;
use yew::prelude::*;



#[derive(Properties, PartialEq)]
pub struct AppSidebarProps {
    #[prop_or_default]
    pub children: Children  
}

#[function_component(AppSidebar)]  // Changed to function name
pub fn app_sidebar(props: &AppSidebarProps) -> Html {  // Added return type
    let layout_context = use_context::<LayoutContext>()
        .expect("LayoutContext not found");  // Handle missing context
    
    let mobile_menu_open = layout_context.mobile_menu_open;

    let open_mobile_menu_handler = {
        let layout_context = layout_context.clone();
        Callback::from(move |_| {
            layout_context.dispatch(LayoutAction::SetMobileMenuOpen(!mobile_menu_open))
        })
    };  // Added semicolon

    html! {
        <MultiColumnSidebar curtain_content={html!{
            <div class="absolute top-2 left-2 cursor-pointer dark:text-white"
                onclick={open_mobile_menu_handler}
            >
               <svg xmlns="http://www.w3.org/2000/svg" width="40" height="40" viewBox="0 0 24 24" role="img" aria-labelledby="hamburgerTitle" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <line x1="3" y1="6" x2="21" y2="6"></line>
                <line x1="3" y1="12" x2="21" y2="12"></line>
                <line x1="3" y1="18" x2="21" y2="18"></line>
                </svg>

            </div>
        }}>
            {props.children.clone()}
        </MultiColumnSidebar>
    }
}