mod balance_card;

pub use balance_card::BalanceCard;


pub use yew::prelude::*;

#[function_component(Dashboard)]
pub fn dashboard() -> Html {
    html! {
        <div class="flex-1">
            <div class="grid grid-cols-3 gap-4">
                <BalanceCard/>
                <p>{"Qr Code"}</p>
            </div>
        </div>
    }
}