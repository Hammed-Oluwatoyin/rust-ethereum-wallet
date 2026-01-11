use yew::prelude::*;

#[function_component(BalanceCard)]
pub fn balance_card() -> Html {
html!{
    <div class="col-span-2 bg-gradient-to-r from-pink-500 to-orange-400 rounded-xl p-6 relative overflow-hidden text-white">
            <div class="flex justify-between mb-8">
                <p>{"svg left is worikijng"}</p>
                <p>{"svg right is also working"}</p>
            </div>
            <div class="text-2xl mb-4">
                {"My Ethereum Wallet"}
            </div>
            {"placeholder for balance"}
            <div>{"absolute svg"}</div>  
            <a href="/transfer" class="">{"Send"}</a>  
    </div>   
 }
}
