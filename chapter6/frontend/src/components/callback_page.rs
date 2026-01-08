use crate::Route;
use crate::services::auth::handle_callback;
use yew::prelude::*;
use yew_router::prelude::{Link, use_navigator};

#[component(CallBackContent)]
fn content() -> Html {
    html! {
        <ybc::Section>
            <ybc::Container>
                <h1 class="title">{ "Completing sign-in..." }</h1>
                <p>{ "Please wait while we process your login." }</p>
            </ybc::Container>
        </ybc::Section>
    }
}

#[component(CallbackPage)]
pub fn callback_page() -> Html {
    let nav = use_navigator().unwrap();
    let status = use_state(|| String::from("processing"));

    {
        let nav = nav.clone();
        let status = status.clone();
        use_effect_with((), move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                match handle_callback().await {
                    Ok(_) => {
                        status.set("ok".into());
                        nav.push(&Route::Accounts);
                    }
                    Err(e) => {
                        status.set(format!("error: {e}"));
                    }
                }
            });
            || ()
        });
    }

    if status.starts_with("error:") {
        let err = (*status).clone();
        html! {
            <ybc::Section>
                <ybc::Container>
                    <div role="alert" aria-live="assertive">
                        <ybc::Message classes={classes!("is-danger")}>
                            <ybc::MessageHeader>{ "Login failed" }</ybc::MessageHeader>
                            <ybc::MessageBody>
                                { html! { format!("Authentication error: {}", err.strip_prefix("error:").unwrap_or(&err)) } }
                            </ybc::MessageBody>
                        </ybc::Message>
                    </div>
                    <Link<Route> classes={classes!("button", "is-primary")} to={Route::Login}>{ "Back to Login" }</Link<Route>>
                </ybc::Container>
            </ybc::Section>
        }
    } else {
        html! { <CallBackContent /> }
    }
}
