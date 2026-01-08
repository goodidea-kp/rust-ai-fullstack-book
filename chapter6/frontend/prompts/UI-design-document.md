# UI Design Document (Mermaid)


---

## 1. High-level Composition

```mermaid
flowchart TB
    subgraph WASM[WASM App]
        App[function_component App]
        BrowserRouter[BrowserRouter]
        UCP[UserContextProvider]
        AppShell[AppShell]
        Switch[<Switch<Route> render={switch} />]
    end

    App --> BrowserRouter --> UCP --> AppShell --> Switch

    subgraph Pages
        LoginPage[LoginPage]
        CallbackPage[CallbackPage]
        AccountsPage[AccountsPage]
        AccountDetailPage[AccountDetailPage]
        NotFound[404 NotFound]
    end

    Switch -->|Route::Home / ::Login| LoginPage
    Switch -->|Route::Callback| CallbackPage
    Switch -->|Route::Accounts (protected)| AccountsPage
    Switch -->|Route::AccountDetail {id} (protected)| AccountDetailPage
    Switch -->|Route::NotFound| NotFound

    classDef protected fill:#ffe9e9,stroke:#c00,stroke-width:1px
    class AccountsPage,AccountDetailPage protected
```

Key notes:
- `App` sets up `BrowserRouter` and `UserContextProvider`, then renders `AppShell` with a router `Switch` inside.
- In debug builds, `App` injects a small "Dev Info" banner showing env variables.
- Protected routes are wrapped by `ProtectedRoute` inside the `switch` function.

---

## 2. Routing Map

Defined in `frontend/src/router.rs`.

```mermaid
flowchart LR
    A["/"] -->|Home| L[Login]
    A2["/login"] --> L
    C["/callback"] --> CB[Callback]
    ACC["/accounts"] --> AP[Accounts]
    AD["/accounts/:id"] --> DP[Account Detail]
    NF[not_found "/404"] --> X[NotFound]

    classDef protected fill:#fff3cd,stroke:#d39e00,stroke-width:1px
    class ACC,AD protected
```

Route enum:
- `Home`, `Login`, `Callback`, `Accounts`, `AccountDetail { id }`, `NotFound`.

---

## 3. AppShell Layout & Modal

`frontend/src/components/app_shell.rs` defines the shell (navigation, layout, and a profile modal provided through `ybc::ModalCloserProvider`).

```mermaid
flowchart TB
    subgraph AppShell
        Nav[Navbar]
        Content[Content area]
        DevBanner[Dev Info (debug only)]
        ModalProvider[ybc::ModalCloserProvider]
        ProfileModal[ProfileModal]
    end

    Nav -->|brand, actions, profile trigger| ModalProvider
    ModalProvider --> ProfileModal
    Content -->|hosts| RouterSwitch[Switch<Route>]
    DevBanner -. optional .-> Content
```

Notes:
- `ProfileModal` is rendered within `ybc::ModalCloserProvider` to enable closing via context.
- The content area renders whatever the router `Switch` returns.

---

## 4. Authentication Flow (Login & Callback)

`LoginPage` triggers Keycloak login via `services::auth::start_login`. After redirect back, `CallbackPage` finalizes auth via `services::auth::handle_callback`, stores tokens in LocalStorage, and navigates to Accounts.

```mermaid
sequenceDiagram
    autonumber
    participant U as User
    participant LP as LoginPage
    participant AUTH as services::auth.start_login
    participant KC as Keycloak
    participant CB as CallbackPage
    participant H as services::auth.handle_callback
    participant LS as LocalStorage
    participant PR as ProtectedRoute
    participant AP as AccountsPage

    U->>LP: Click "Login with Keycloak"
    LP->>AUTH: start_login(url, realm, client_id, redirect_uri)
    AUTH-->>KC: Redirect to auth server
    KC-->>U: Authenticate & redirect (code) to /callback

    U->>CB: Load /callback
    CB->>H: handle_callback()
    H->>LS: Save access_token, expires_at_ms
    H-->>CB: Ok
    CB->>Router: nav.push(Route::Accounts)

    U->>PR: Access protected route
    PR->>LS: read access_token & expires_at_ms
    PR-->>AP: Allow children if valid
    PR-->>LP: Redirect to /login if invalid
```

`ProtectedRoute` logic:
- If token present and not expired (compare `Date::now()` to `expires_at_ms`) → render children.
- Otherwise push to `Route::Login` and show a short redirect message.

---

## 5. Accounts Page: UI Composition & Interactions

Main list view built in `frontend/src/pages/accounts_page.rs`.

```mermaid
flowchart TB
    subgraph AccountsPage
        Controls[Top Controls]
        Filter[AccountFilter]
        Search[AccountSearch]
        Table[Accounts Table]
        Pagination[Pagination]
        Export[Export (CSV/Copy)]
        Icons[Category/Status Icons]
    end

    Controls --> Filter
    Controls --> Search
    Filter --> Table
    Search --> Table
    Table --> Pagination
    Controls --> Export
    Table --> Export
    Icons -. used in .- Table

    subgraph API
        AccountsAPI[/GET /accounts (with filters, query, sort)/]
    end

    AccountsPage -->|fetch & populate| AccountsAPI
```

```mermaid
flowchart LR
    Controls[Top Controls] --> Profile[Profile Button]
    Profile -->|opens via ybc::ModalCloserProvider| ProfileModal[ProfileModal]
```
Notes:
- Sorting keys include Nickname, Category, OpenDate, Status.
- Helpers format category/status, add icons/titles, and highlight search matches.
- Export supports CSV building and copy-to-clipboard.
- Scope checks exist via JWT parsing; certain UI actions are gated by scopes.

---

## 6. Account Detail Page: Layout & Aids

`frontend/src/pages/account_detail_page.rs` renders detailed information for a single account id.

```mermaid
flowchart TB
    subgraph AccountDetailPage
        Header[Header: name, category, status]
        Meta[Meta fields]
        Actions[Actions: Copy to clipboard]
        Icons2[Icons: category/status]
        Body[Detailed attributes]
    end

    Header --> Meta
    Header --> Icons2
    Meta --> Body
    Actions -. utility .- Body

    subgraph API
        AccountAPI[/GET /accounts/{id}/]
    end

    AccountDetailPage --> AccountAPI
```

Notes:
- Similar icon helpers and display functions to Accounts list.
- Contains `copy_to_clipboard` utility for quick copying of identifiers/fields.
- Recognizes specific loan categories to adjust UI details.

---

## 7. Route Protection Overlay

The protected pages are wrapped within `ProtectedRoute` at the time of rendering in `main.rs` `switch(route)`.

```mermaid
flowchart LR
    Switch[Switch<Route>] -->|Accounts| PR1[ProtectedRoute]
    PR1 --> AP[AccountsPage]
    Switch -->|AccountDetail {id}| PR2[ProtectedRoute]
    PR2 --> DP[AccountDetailPage]
```

---

## 8. Environment & Dev Banner

`App` shows a development banner in dpebug mode with compile-time environment variables supplied by `trunk`.

```mermaid
flowchart LR
    Trunk[trunk build vars]
    Trunk -->|API_BASE_URL| App
    Trunk -->|KEYCLOAK_URL| App
    Trunk -->|KEYCLOAK_REALM| App
    Trunk -->|KEYCLOAK_CLIENT_ID| App
    Trunk -->|KEYCLOAK_REDIRECT_URI| App
    App -->|if debug| DevBanner[Dev Info Message]
```

Variables:
- `API_BASE_URL`, `KEYCLOAK_URL`, `KEYCLOAK_REALM`, `KEYCLOAK_CLIENT_ID`, `KEYCLOAK_REDIRECT_URI`.

---

## 9. Key Components Index

- App (`frontend/src/main.rs`): bootstraps router, user context, and shell.
- AppShell (`frontend/src/components/app_shell.rs`): navbar, content area, profile modal via `ybc::ModalCloserProvider`.
- LoginPage (`frontend/src/components/login_page.rs`): login card, invokes `start_login`.
- CallbackPage (`frontend/src/components/callback_page.rs`): completes auth via `handle_callback`, navigates to Accounts.
- ProtectedRoute (`frontend/src/components/protected_route.rs`): gatekeeper checking token & use refresh token if expired, Do not store in LocalStorage.
- AccountsPage (`frontend/src/pages/accounts_page.rs`): list with filter, search, sort, icons, export, pagination; fetches from API.
- AccountFilter (`frontend/src/pages/account_filter.rs`): compose filter logic: start/end dates, category. Generate an error if start > end, if only one date set.
- AccountDetailPage (`frontend/src/pages/account_detail_page.rs`): detailed view; icon helpers and copy-to-clipboard.
- ProfileModal (`frontend/src/components/profile_modal.rs`): modal for user profile. Ensure `ProfileModal` implements focus trap, ARIA roles, keyboard close. Update `frontend/src/components/app_shell.rs` and `frontend/src/components/profile_modal.rs`
- Router (`frontend/src/router.rs`): defines route paths and the `Route` enum.

---

End of document.
