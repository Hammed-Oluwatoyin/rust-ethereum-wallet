use yew::prelude::*;
use yew_router::prelude::*;

use app_config::AppRoute; 


#[derive(Properties, PartialEq, Clone)]
pub struct AppLayoutProps {
    pub children: Children
}

#[function_component(AppLayout)]
pub fn app_layout(props: &AppLayoutProps) -> Html {

     let is_open = use_state(|| true);
    
    let toggle_sidebar = {
        let is_open = is_open.clone();
        Callback::from(move |_| {
            is_open.set(!*is_open);
        })
    };

    html! {
       <div class="flex h-screen bg-gray-100">   
            // Sidebar
            <div class={classes!(
                "bg-gray-800",
                "text-white",
                "transition-all",
                "duration-300",
                "ease-in-out",
                "h-full",
                if *is_open { "w-64" } else { "w-20" }
            )}>
                <div class="h-full flex flex-col">
                    // Toggle button in sidebar
                    <div class="p-4 border-b border-gray-700">
                        <button
                            onclick={toggle_sidebar}
                            class="w-full p-2 rounded-lg hover:bg-gray-700 transition flex"
                        >
                            <svg
                                class="w-6 h-6"
                                fill="none"
                                stroke="currentColor"
                                viewBox="0 0 24 24"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    stroke-width="2"
                                    d="M4 6h16M4 12h16M4 18h16"
                                />
                            </svg>
                            {
                                if *is_open {
                                    html! {
                                        <span class="ml-3 whitespace-nowrap">{"Main Menu"}</span>
                                    }
                                } else {
                                    html! {}
                                }
                            }
                        </button>
                    </div>

                    // Navigation items
                    <nav class="flex-1 p-4 space-y-2">
                        // Dashboard (fixed typo from DashBaord)
                        <Link<AppRoute> to={AppRoute::Dashboard} classes="flex items-center py-3 px-3 rounded-lg hover:bg-gray-700 transition">
                            <svg class="w-6 h-6 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
                            </svg>
                            {if *is_open {
                                html! { <span class="ml-3 whitespace-nowrap">{"Dashboard"}</span> }
                            } else {
                                html! {}
                            }}
                        </Link<AppRoute>>

                        // Transfer
                        <Link<AppRoute> to={AppRoute::Transfer} classes="flex items-center py-3 px-3 rounded-lg hover:bg-gray-700 transition">
                            <svg class="w-6 h-6 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7.5 21L3 16.5m0 0L7.5 12M3 16.5h13.5m0-13.5L21 7.5m0 0L16.5 12M21 7.5H7.5" />
                            </svg>
                            {if *is_open {
                                html! { <span class="ml-3 whitespace-nowrap">{"Transfer"}</span> }
                            } else {
                                html! {}
                            }}
                        </Link<AppRoute>>

                        // Transactions
                        <Link<AppRoute> to={AppRoute::Transactions} classes="flex items-center py-3 px-3 rounded-lg hover:bg-gray-700 transition">
                            <svg class="w-6 h-6 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h3.75M9 15h3.75M9 18h3.75m3 .75H18a2.25 2.25 0 002.25-2.25V6.108c0-1.135-.845-2.098-1.976-2.192a48.424 48.424 0 00-1.123-.08m-5.801 0c-.065.21-.1.433-.1.664 0 .414.336.75.75.75h4.5a.75.75 0 00.75-.75 2.25 2.25 0 00-.1-.664m-5.8 0A2.251 2.251 0 0113.5 2.25H15c1.012 0 1.867.668 2.15 1.586m-5.8 0c-.376.023-.75.05-1.124.08C9.095 4.01 8.25 4.973 8.25 6.108V8.25m0 0H4.875c-.621 0-1.125.504-1.125 1.125v11.25c0 .621.504 1.125 1.125 1.125h9.75c.621 0 1.125-.504 1.125-1.125V9.375c0-.621-.504-1.125-1.125-1.125H8.25zM6.75 12h.008v.008H6.75V12zm0 3h.008v.008H6.75V15zm0 3h.008v.008H6.75V18z" />
                            </svg>
                            {if *is_open {
                                html! { <span class="ml-3 whitespace-nowrap">{"Transactions"}</span> }
                            } else {
                                html! {}
                            }}
                        </Link<AppRoute>>
                    </nav>
                </div>
            </div>

            // Main content area
            <div class="flex-1 p-8">
                {for props.children.iter()}
            </div>
        </div>
    }
}