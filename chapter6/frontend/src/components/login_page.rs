use crate::services::auth::start_login;
use yew::prelude::*;

#[component(LoginPage)]
pub fn login_page() -> Html {
    let redirecting = use_state(|| false);

    let onclick = {
        let redirecting = redirecting.clone();
        Callback::from(move |_| {
            if *redirecting {
                return;
            }
            redirecting.set(true);
            let kc_url = option_env!("KEYCLOAK_URL").unwrap_or("http://keycloak.local:8081");
            let realm = option_env!("KEYCLOAK_REALM").unwrap_or("fdx-realm");
            let client_id = option_env!("KEYCLOAK_CLIENT_ID").unwrap_or("fdx-client");
            let redirect_uri =
                option_env!("KEYCLOAK_REDIRECT_URI").unwrap_or("http://localhost:8080/callback");
            // Fire and forget; start_login will navigate away
            wasm_bindgen_futures::spawn_local(start_login(
                kc_url.into(),
                realm.into(),
                client_id.into(),
                redirect_uri.into(),
            ));
        })
    };

    html! {
        <ybc::Section>
            <ybc::Container>
                <h1 class="title">{ "RUST Bank Account Manager" }</h1>
                <ybc::Card>
                    <ybc::CardHeader>
                        <p class={classes!("card-header-title")}>{ "Login" }</p>
                    </ybc::CardHeader>
                    <ybc::CardContent>
                        <div class="content">
                            { "Authenticate with Keycloak to continue." }
                        </div>
                    </ybc::CardContent>
                    <ybc::CardFooter>
                        <div class="card-footer-item">
                            <ybc::Button
                                classes={classes!("is-primary")}
                                loading={*redirecting}
                                disabled={*redirecting}
                                onclick={onclick.clone()}
                            >
                                { "Login with Keycloak" }
                            </ybc::Button>
                        </div>
                    </ybc::CardFooter>
                </ybc::Card>
            </ybc::Container>
        </ybc::Section>
    }
}
