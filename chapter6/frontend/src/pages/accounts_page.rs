use gloo_timers::callback::Timeout;
use yew::events::InputEvent;
use yew::prelude::*;
use yew_router::prelude::use_navigator;

#[allow(dead_code)]
fn calendar_control(id: String, date_value: String, on_change: Callback<String>) -> Html {
    // Runtime feature-detect bulma-calendar. If unavailable (e.g., wasm-bindgen-test headless),
    // render a native input[type=date] to avoid JS errors from ybc's inline snippet.
    let has_bulma_calendar = js_sys::eval(
        "typeof window !== 'undefined' && window.bulmaCalendar && typeof window.bulmaCalendar.attach === 'function'"
    )
    .ok()
    .and_then(|v| v.as_bool())
    .unwrap_or(false);

    if has_bulma_calendar {
        html! {
            <ybc::Calendar
                id={id}
                date_format={"yyyy-MM-dd".to_string()}
                class={vec!["is-small".to_string()]}
                date={if date_value.is_empty() { None } else { Some(date_value) }}
                on_date_changed={on_change}
            />
        }
    } else {
        let oninput = {
            let on_change = on_change.clone();
            Callback::from(move |e: InputEvent| {
                let input: web_sys::HtmlInputElement = e.target_unchecked_into();
                on_change.emit(input.value());
            })
        };
        html! {
            <input id={id} class="input is-small" type="date" value={date_value} {oninput} />
        }
    }
}

fn status_icon_class(status: &str) -> &'static str {
    let s = status.trim();
    if s.eq_ignore_ascii_case("OPEN") {
        "fa-unlock"
    } else if s.eq_ignore_ascii_case("CLOSED") {
        "fa-lock"
    } else if s.eq_ignore_ascii_case("PENDINGOPEN") {
        "fa-hourglass-start"
    } else if s.eq_ignore_ascii_case("PENDINGCLOSE") {
        "fa-hourglass-end"
    } else if s.eq_ignore_ascii_case("PAID") {
        "fa-circle-check"
    } else if s.eq_ignore_ascii_case("DELINQUENT") {
        "fa-triangle-exclamation"
    } else {
        "fa-circle-info"
    }
}

// Small UI helpers for clarity and consistency.
fn render_validation_help(msg_opt: &Option<String>) -> Html {
    if let Some(msg) = msg_opt {
        html! { <p class="help is-danger">{ msg.clone() }</p> }
    } else {
        html! {}
    }
}

fn render_counts(has_query: bool, shown: usize, total: usize) -> Html {
    let text = if has_query {
        format!("Showing {} of {} accounts", shown, total)
    } else {
        format!("Showing {} accounts", total)
    };
    html! { <p class="has-text-grey">{ text }</p> }
}

#[cfg(test)]
mod status_icon_tests {
    use super::status_icon_class;

    #[test]
    fn maps_known_statuses_case_insensitively() {
        assert_eq!(status_icon_class("OPEN"), "fa-unlock");
        assert_eq!(status_icon_class("open"), "fa-unlock");
        assert_eq!(status_icon_class("CLOSED"), "fa-lock");
        assert_eq!(status_icon_class("closed"), "fa-lock");
        assert_eq!(status_icon_class("pendingopen"), "fa-hourglass-start");
        assert_eq!(status_icon_class("PENDINGCLOSE"), "fa-hourglass-end");
        assert_eq!(status_icon_class("PAID"), "fa-circle-check");
        assert_eq!(status_icon_class("delinquent"), "fa-triangle-exclamation");
    }

    #[test]
    fn defaults_to_info_for_unknown_status() {
        assert_eq!(status_icon_class("UNKNOWN"), "fa-circle-info");
        assert_eq!(status_icon_class(""), "fa-circle-info");
        assert_eq!(status_icon_class("  "), "fa-circle-info");
    }
}

use crate::Route;
use crate::services::api::{
    AccountCategoryFilter, AccountListItem, filter_accounts_by_nickname, get_accounts_list_rows,
};

#[component(AccountsPage)]
pub fn accounts_page() -> Html {
    let nav = use_navigator().unwrap();

    let loading = use_state(|| true);
    let error = use_state(|| None as Option<String>);
    let accounts = use_state(|| Vec::<AccountListItem>::new());

    // Filters
    let category = use_state(|| AccountCategoryFilter::All);
    let start_date = use_state(|| String::default());
    let end_date = use_state(|| String::default());
    let validation_err = use_state(|| None as Option<String>);

    // Search
    let search_query = use_state(|| String::default());
    let debounced_query = use_state(|| String::default());

    // Handlers
    let on_category_change = {
        let category = category.clone();
        Callback::from(move |value: String| {
            let next = match value.as_str() {
                "LOAN" => AccountCategoryFilter::LOAN,
                "LOC" => AccountCategoryFilter::LOC,
                "ANNUITY" => AccountCategoryFilter::ANNUITY,
                _ => AccountCategoryFilter::All,
            };
            category.set(next);
        })
    };

    let on_start_date_changed = {
        let start_date = start_date.clone();
        Callback::from(move |value: String| {
            start_date.set(value);
        })
    };

    let on_end_date_changed = {
        let end_date = end_date.clone();
        Callback::from(move |value: String| {
            end_date.set(value);
        })
    };

    let on_search_update = {
        let search_query = search_query.clone();
        Callback::from(move |value: String| {
            search_query.set(value);
        })
    };

    let on_clear_search = {
        let search_query = search_query.clone();
        let debounced_query = debounced_query.clone();
        Callback::from(move |_| {
            search_query.set(String::default());
            debounced_query.set(String::default());
        })
    };

    {
        let loading = loading.clone();
        let error = error.clone();
        let accounts = accounts.clone();
        let category = category.clone();
        let start_date = start_date.clone();
        let end_date = end_date.clone();
        let validation_err = validation_err.clone();

        use_effect_with(
            (*category, (*start_date).clone(), (*end_date).clone()),
            move |(cat_val, sd_val, ed_val)| {
                let loading = loading.clone();
                let error = error.clone();
                let accounts = accounts.clone();
                let validation_err = validation_err.clone();

                // Take owned copies to satisfy 'static bound of spawn_local
                let cat_owned: AccountCategoryFilter = *cat_val;
                let sd_owned: String = sd_val.clone();
                let ed_owned: String = ed_val.clone();

                wasm_bindgen_futures::spawn_local(async move {
                    loading.set(true);

                    // Validate date filters:
                    if sd_owned.is_empty() ^ ed_owned.is_empty() {
                        validation_err.set(Some(
                            "Please set both start and end dates or clear both.".to_string(),
                        ));
                        loading.set(false);
                        return;
                    }
                    // Compare ISO 8601 dates lexicographically (YYYY-MM-DD)
                    if !sd_owned.is_empty() && !ed_owned.is_empty() && sd_owned > ed_owned {
                        validation_err.set(Some(
                            "Start date must be before or equal to End date.".to_string(),
                        ));
                        loading.set(false);
                        return;
                    }

                    validation_err.set(None);

                    let cat_opt: Option<AccountCategoryFilter> =
                        if cat_owned == AccountCategoryFilter::All {
                            None
                        } else {
                            Some(cat_owned)
                        };
                    let sd_opt: Option<String> = if sd_owned.is_empty() {
                        None
                    } else {
                        Some(sd_owned.clone())
                    };
                    let ed_opt: Option<String> = if ed_owned.is_empty() {
                        None
                    } else {
                        Some(ed_owned.clone())
                    };

                    match get_accounts_list_rows(cat_opt, sd_opt, ed_opt).await {
                        Ok(list) => {
                            accounts.set(list);
                            error.set(None);
                        }
                        Err(e) => {
                            error.set(Some(format!(
                                "Failed to load accounts: {} {}",
                                e.status, e.message
                            )));
                        }
                    }
                    loading.set(false);
                });

                || ()
            },
        );
    }

    // Debounce search input by 300ms
    {
        let search_query = search_query.clone();
        let debounced_query = debounced_query.clone();
        use_effect_with((*search_query).clone(), move |q| {
            let q = q.clone();
            let debounced_query = debounced_query.clone();
            let handle = Timeout::new(300, move || {
                debounced_query.set(q);
            });
            move || {
                drop(handle);
            }
        });
    }

    let on_row_click = {
        let nav = nav.clone();
        Callback::from(move |account_id: String| {
            nav.push(&Route::AccountDetail { id: account_id });
        })
    };

    // Apply client-side search (case-insensitive) by nickname
    let filtered_accounts: Vec<AccountListItem> =
        filter_accounts_by_nickname((*accounts).clone(), (*debounced_query).clone());
    let total_count = (*accounts).len();
    let shown_count = filtered_accounts.len();
    let has_query = !(*debounced_query).is_empty();

    html! {
        <ybc::Section>
            <ybc::Container>
                <h1 class="title">
                    <span class="icon-text">
                        <ybc::Icon><i class="fa-solid fa-wallet" aria-hidden="true"></i></ybc::Icon>
                        <span>{ "Accounts" }</span>
                    </span>
                </h1>

                <div class="field is-grouped is-grouped-multiline">
                    <div class="control">
                        <ybc::Select classes={classes!("is-small")} name="account-filter" update={on_category_change} value={format!("{:?}", *category)}>
                            <option value="All" selected={ matches!(*category, AccountCategoryFilter::All) }>{ "All" }</option>
                            <option value="LOAN" selected={ matches!(*category, AccountCategoryFilter::LOAN) }>{ "LOAN" }</option>
                            <option value="LOC" selected={ matches!(*category, AccountCategoryFilter::LOC) }>{ "LOC" }</option>
                            <option value="ANNUITY" selected={ matches!(*category, AccountCategoryFilter::ANNUITY) }>{ "ANNUITY" }</option>
                        </ybc::Select>
                    </div>
                    <div class="control">
                        { calendar_control("start-date".to_string(), (*start_date).clone(), on_start_date_changed.clone()) }
                    </div>
                    <div class="control">
                        { calendar_control("end-date".to_string(), (*end_date).clone(), on_end_date_changed.clone()) }
                    </div>
                </div>
                <div class="field is-grouped is-grouped-multiline">
                    <div class="control is-expanded">
                        <ybc::Input
                            classes={classes!("is-small")}
                            name="account-search"
                            r#type={ybc::InputType::Text}
                            placeholder="Search by nickname"
                            value={(*search_query).clone()}
                            update={on_search_update}
                        />
                    </div>
                    <div class="control">
                        <ybc::Button
                            classes={classes!("is-light", "is-small")}
                            onclick={on_clear_search.clone()}
                            disabled={ (*search_query).is_empty() }
                        >
                            <ybc::Icon><i class="fa-solid fa-xmark"></i></ybc::Icon>
                            <span>{ "Clear" }</span>
                        </ybc::Button>
                    </div>
                </div>

                { render_validation_help(&*validation_err) }

                { render_counts(has_query, shown_count, total_count) }

                if *loading {
                    <ybc::Message classes={classes!("is-info")}>
                        <ybc::MessageHeader>{ "Loading..." }</ybc::MessageHeader>
                        <ybc::MessageBody>{ "Fetching your accounts from the server." }</ybc::MessageBody>
                    </ybc::Message>
                } else if let Some(err) = &*error {
                    <ybc::Message classes={classes!("is-danger")}>
                        <ybc::MessageHeader>{ "Error" }</ybc::MessageHeader>
                        <ybc::MessageBody>{ html! { err.clone() } }</ybc::MessageBody>
                    </ybc::Message>
                } else if filtered_accounts.is_empty() && has_query {
                    <ybc::Message classes={classes!("is-warning")}>
                        <ybc::MessageHeader>{ "No matching accounts" }</ybc::MessageHeader>
                        <ybc::MessageBody>{ html! { format!("No matching accounts for '{}'", (*debounced_query).clone()) } }</ybc::MessageBody>
                    </ybc::Message>
                } else if accounts.is_empty() {
                    <ybc::Message classes={classes!("is-warning")}>
                        <ybc::MessageHeader>{ "No accounts found" }</ybc::MessageHeader>
                        <ybc::MessageBody>{ "You don't have any accounts yet." }</ybc::MessageBody>
                    </ybc::Message>
                } else {
                    <div class="table-container">
                        <ybc::Table classes={classes!("is-striped", "is-hoverable", "is-fullwidth")}>
                            <thead>
                                <tr>
                                    <th>{ "Account ID" }</th>
                                    <th>{ "Nickname" }</th>
                                    <th>{ "Status" }</th>
                                    <th>{ "Balance" }</th>
                                    <th>{ "Actions" }</th>
                                </tr>
                            </thead>
                            <tbody>
                                { for filtered_accounts.iter().map(|a| {
                                    let id = a.account_id.clone();
                                    let id_for_click = id.clone();
                                    let onclick = {
                                        let on_row_click = on_row_click.clone();
                                        Callback::from(move |_| {
                                            if !id_for_click.is_empty() {
                                                on_row_click.emit(id_for_click.clone());
                                            }
                                        })
                                    };
                                    html! {
                                        <tr key={id.clone()} class="is-clickable" {onclick}>
                                            <td>{ id.clone() }</td>
                                            <td>{ a.nickname.clone() }</td>
                                            <td>
                                                <ybc::Icon>
                                                    <i class={format!("fa-solid {}", status_icon_class(&a.status))}></i>
                                                </ybc::Icon>
                                                { " " }{ a.status.clone() }
                                            </td>
                                            <td>{ a.balance.clone() }</td>
                                            <td>
                                                {
                                                    {
                                                        let view_id = id.clone();
                                                        let on_row_click = on_row_click.clone();
                                                        let on_view_click = Callback::from(move |e: yew::events::MouseEvent| {
                                                            e.stop_propagation();
                                                            if !view_id.is_empty() {
                                                                on_row_click.emit(view_id.clone());
                                                            }
                                                        });
                                                        html! {
                                                            <ybc::Button classes={classes!("is-small")} onclick={on_view_click}>
                                                                <ybc::Icon><i class="fa-solid fa-eye"></i></ybc::Icon>
                                                                <span>{ "View details" }</span>
                                                            </ybc::Button>
                                                        }
                                                    }
                                                }
                                            </td>
                                        </tr>
                                    }
                                }) }
                            </tbody>
                        </ybc::Table>
                    </div>
                }
            </ybc::Container>
        </ybc::Section>
    }
}
