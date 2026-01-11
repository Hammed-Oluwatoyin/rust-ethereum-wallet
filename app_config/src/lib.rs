use yew_router::prelude::*;

#[derive(Routable, PartialEq, Clone, Debug)]
pub enum AppRoute {
    #[at("/")]
    Dashboard,
    #[at("/transfer")]
    Transfer,
      #[at("/transactions")]
    Transactions,
}