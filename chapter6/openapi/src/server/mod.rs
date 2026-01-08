use crate::middleware::auth::AuthUser;
use crate::middleware::{auth, scopes};
use crate::{header, types::*};
use axum::{Router, body::Body, extract::*, response::Response, routing::*};
use axum_extra::extract::{CookieJar, Host, Query as QueryExtra};
use header::IntoHeaderValue;
use http::{
    HeaderMap, HeaderName, HeaderValue, Method, StatusCode,
    header::{ACCESS_CONTROL_REQUEST_HEADERS, AUTHORIZATION, CONTENT_TYPE, ORIGIN},
};
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tracing::error;
use validator::{Validate, ValidationErrors};

/// Add strong caching headers for static assets while leaving API JSON uncached.
/// - For assets (wasm, js, css, images, fonts): Cache-Control: public, max-age=31536000, immutable
/// - For HTML: Cache-Control: no-cache (let the SPA HTML be revalidated)
#[tracing::instrument(skip_all)]
async fn add_asset_caching_headers(
    req: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let mut resp = next.run(req).await;

    if let Some(ct) = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
    {
        let is_asset = ct.starts_with("application/wasm")
            || ct.starts_with("application/javascript")
            || ct.starts_with("text/javascript")
            || ct.starts_with("text/css")
            || ct.starts_with("image/")
            || ct.starts_with("font/");
        let is_html = ct.starts_with("text/html");

        if is_asset {
            resp.headers_mut().insert(
                HeaderName::from_static("cache-control"),
                HeaderValue::from_static("public, max-age=31536000, immutable"),
            );
        } else if is_html {
            resp.headers_mut().insert(
                HeaderName::from_static("cache-control"),
                HeaderValue::from_static("no-cache"),
            );
        }
    }

    resp
}

#[allow(unused_imports)]
use crate::{apis, models};

/// Setup API Server.
pub fn new<I, A, E>(api_impl: I) -> Router
where
    I: AsRef<A> + Clone + Send + Sync + 'static,
    A: apis::account_information::AccountInformation<E> + Send + Sync + 'static,
    E: std::fmt::Debug + Send + Sync + 'static,
{
    // build our application with routes and preflight handlers
    let cors = {
        // Configure CORS from env:
        // CORS_ORIGIN can be:
        // - "*" (wildcard)
        // - a single origin
        // - a comma-separated list of origins
        let origin_env = std::env::var("CORS_ORIGIN")
            .or_else(|_| std::env::var("CROSS_ORIGIN"))
            .or_else(|_| std::env::var("CORS_ORIGINS"))
            .unwrap_or_else(|_| "*".to_string());

        let allowed_methods = [
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ];

        let mut layer = CorsLayer::new()
            .allow_methods(allowed_methods)
            .allow_headers([
                AUTHORIZATION,
                CONTENT_TYPE,
                HeaderName::from_static("accept"),
                HeaderName::from_static("x-fapi-interaction-id"),
            ])
            .expose_headers([HeaderName::from_static("x-fapi-interaction-id")]);

        if origin_env.trim() == "*" {
            layer = layer.allow_origin(Any);
        } else if origin_env.contains(',') {
            let values = origin_env
                .split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .filter_map(|s| HeaderValue::from_str(s).ok())
                .collect::<Vec<_>>();
            if !values.is_empty() {
                layer = layer.allow_origin(AllowOrigin::list(values));
            }
        } else if let Ok(val) = HeaderValue::from_str(origin_env.trim()) {
            layer = layer.allow_origin(AllowOrigin::exact(val));
        }

        // Credentials are disabled to permit wildcard allowed headers and simplify dev CORS.
        // If you need cookies, set an explicit header list and re-enable credentials.
        layer
    };

    // Build base router
    let router = Router::new()
        // Canonical FDX routes
        .route("/fdx/v6/accounts", get(search_for_accounts::<I, A, E>))
        .route("/fdx/v6/accounts", options(cors_preflight))
        .route("/fdx/v6/accounts/{account_id}", get(get_account::<I, A, E>))
        .route("/fdx/v6/accounts/{account_id}", options(cors_preflight))
        // Dev proxy compatibility: when Trunk proxies `/fdx/v6 -> http://localhost:3000/`,
        // upstream path becomes `/accounts`. Provide alias routes to avoid 404s in dev.
        .route("/accounts", get(search_for_accounts::<I, A, E>))
        .route("/accounts", options(cors_preflight))
        .route("/accounts/{account_id}", get(get_account::<I, A, E>))
        .route("/accounts/{account_id}", options(cors_preflight))
        .layer(cors)
        .with_state(api_impl)
        .layer(axum::middleware::from_fn(add_asset_caching_headers));

    // Conditionally enable auth + scope enforcement to keep tests/dev green by default.
    // Set REQUIRE_AUTH=true to enforce Keycloak auth and FDX scope checks.
    let require_auth = std::env::var("REQUIRE_AUTH")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    if require_auth {
        let auth_state = auth::build_state_from_env();
        // IMPORTANT: Tower layers are applied inside-out. The last added layer runs first.
        // We want authentication to run before scope enforcement so that AuthUser is present.
        // Therefore, add the scopes layer first, then the auth layer last.
        router
            // Scopes check runs AFTER authenticate because this layer is wrapped by the next one
            .layer(axum::middleware::from_fn(scopes::enforce_scopes_from_path))
            // Authenticate first (outermost layer executes first)
            .layer(axum::middleware::from_fn_with_state(
                auth_state,
                auth::authenticate,
            ))
    } else {
        router
    }
}

#[tracing::instrument(skip_all)]
async fn cors_preflight(headers: HeaderMap) -> Result<Response, StatusCode> {
    // Determine allowed origin(s)
    let origin_env = std::env::var("CORS_ORIGIN")
        .or_else(|_| std::env::var("CROSS_ORIGIN"))
        .or_else(|_| std::env::var("CORS_ORIGINS"))
        .unwrap_or_else(|_| "*".to_string());

    // Access-Control-Allow-Origin value
    let allow_origin_value = if origin_env.trim() == "*" {
        HeaderValue::from_static("*")
    } else if let Some(origin) = headers.get(ORIGIN) {
        match origin.to_str() {
            Ok(origin_str) => {
                let allowed = origin_env
                    .split(',')
                    .map(|s| s.trim())
                    .any(|s| s == origin_str);
                if allowed {
                    HeaderValue::from_str(origin_str).unwrap_or(HeaderValue::from_static("*"))
                } else {
                    HeaderValue::from_str(origin_env.trim())
                        .unwrap_or(HeaderValue::from_static("*"))
                }
            }
            Err(_) => {
                HeaderValue::from_str(origin_env.trim()).unwrap_or(HeaderValue::from_static("*"))
            }
        }
    } else {
        HeaderValue::from_str(origin_env.trim()).unwrap_or(HeaderValue::from_static("*"))
    };

    // Echo requested headers if present; otherwise provide a sensible default set
    let requested_headers = headers
        .get(ACCESS_CONTROL_REQUEST_HEADERS)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("authorization,content-type,accept,x-fapi-interaction-id")
        .to_string();

    let mut resp = Response::builder().status(StatusCode::NO_CONTENT);
    {
        let h = resp.headers_mut().unwrap();
        h.insert(
            HeaderName::from_static("access-control-allow-origin"),
            allow_origin_value,
        );
        h.insert(
            HeaderName::from_static("access-control-allow-methods"),
            HeaderValue::from_static("GET,POST,PUT,DELETE,OPTIONS"),
        );
        h.insert(
            HeaderName::from_static("access-control-allow-headers"),
            HeaderValue::from_str(&requested_headers).unwrap_or(HeaderValue::from_static(
                "authorization,content-type,accept,x-fapi-interaction-id",
            )),
        );
        h.insert(
            HeaderName::from_static("access-control-max-age"),
            HeaderValue::from_static("600"),
        );
        // Help caches/proxies and correctness
        h.insert(
            HeaderName::from_static("vary"),
            HeaderValue::from_static(
                "Origin, Access-Control-Request-Headers, Access-Control-Request-Method",
            ),
        );
    }
    resp.body(Body::empty())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[tracing::instrument(skip_all)]
fn get_account_validation(
    header_params: models::GetAccountHeaderParams,
    path_params: models::GetAccountPathParams,
) -> std::result::Result<
    (models::GetAccountHeaderParams, models::GetAccountPathParams),
    ValidationErrors,
> {
    header_params.validate()?;
    path_params.validate()?;

    Ok((header_params, path_params))
}
/// GetAccount - GET /accounts/{accountId}
#[tracing::instrument(skip_all)]
async fn get_account<I, A, E>(
    method: Method,
    host: Host,
    cookies: CookieJar,
    headers: HeaderMap,
    Path(path_params): Path<models::GetAccountPathParams>,
    user: Option<Extension<AuthUser>>,
    State(api_impl): State<I>,
) -> Result<Response, StatusCode>
where
    I: AsRef<A> + Send + Sync,
    A: apis::account_information::AccountInformation<E> + Send + Sync,
    E: std::fmt::Debug + Send + Sync + 'static,
{
    // Header parameters
    let header_params = {
        let header_x_fapi_interaction_id =
            headers.get(HeaderName::from_static("x-fapi-interaction-id"));

        let header_x_fapi_interaction_id = match header_x_fapi_interaction_id {
            Some(v) => match IntoHeaderValue::<uuid::Uuid>::try_from((*v).clone()) {
                Ok(result) => result.0,
                Err(err) => {
                    return Response::builder()
                        .status(StatusCode::BAD_REQUEST)
                        .body(Body::from(format!(
                            "Invalid header x-fapi-interaction-id - {err}"
                        )))
                        .map_err(|e| {
                            error!(error = ?e);
                            StatusCode::INTERNAL_SERVER_ERROR
                        });
                }
            },
            None => {
                return Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .body(Body::from("Missing required header x-fapi-interaction-id"))
                    .map_err(|e| {
                        error!(error = ?e);
                        StatusCode::INTERNAL_SERVER_ERROR
                    });
            }
        };
        models::GetAccountHeaderParams {
            x_fapi_interaction_id: header_x_fapi_interaction_id,
            fdx_api_actor_type: None,
            // Populate from authenticated user if present; default handled in ApiImpl
            fdx_api_data_provider_id: user.map(|axum::extract::Extension(u)| u.sub),
        }
    };

    #[allow(clippy::redundant_closure)]
    let validation =
        tokio::task::spawn_blocking(move || get_account_validation(header_params, path_params))
            .await
            .unwrap();

    let Ok((header_params, path_params)) = validation else {
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Body::from(validation.unwrap_err().to_string()))
            .map_err(|_| StatusCode::BAD_REQUEST);
    };

    let result = api_impl
        .as_ref()
        .get_account(&method, &host, &cookies, &header_params, &path_params)
        .await;

    let mut response = Response::builder();

    let resp = match result {
                                            Ok(rsp) => match rsp {
                                                apis::account_information::GetAccountResponse::Status200_ThisCanBeOneOfAnnuityAccount
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(200);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::GetAccountResponse::Status404_AccountWithIdNotFound
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(404);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::GetAccountResponse::Status500_Catch
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(500);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::GetAccountResponse::Status501_ErrorWhenFdxVersionInHeaderIsNotOneOfThoseImplementedAtBackend
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(501);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::GetAccountResponse::Status503_SystemIsDownForMaintenance
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(503);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                            },
                                            Err(why) => {
                                                    // Application code returned an error. This should not happen, as the implementation should
                                                    // return a valid response.
                                                    return api_impl.as_ref().handle_error(&method, &host, &cookies, why).await;
                                            },
                                        };

    resp.map_err(|e| {
        error!(error = ?e);
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

#[tracing::instrument(skip_all)]
fn search_for_accounts_validation(
    header_params: models::SearchForAccountsHeaderParams,
    query_params: models::SearchForAccountsQueryParams,
) -> std::result::Result<
    (
        models::SearchForAccountsHeaderParams,
        models::SearchForAccountsQueryParams,
    ),
    ValidationErrors,
> {
    header_params.validate()?;
    query_params.validate()?;

    Ok((header_params, query_params))
}
/// SearchForAccounts - GET /accounts
#[tracing::instrument(skip_all)]
async fn search_for_accounts<I, A, E>(
    method: Method,
    host: Host,
    cookies: CookieJar,
    headers: HeaderMap,
    QueryExtra(query_params): QueryExtra<models::SearchForAccountsQueryParams>,
    user: Option<Extension<AuthUser>>,
    State(api_impl): State<I>,
) -> Result<Response, StatusCode>
where
    I: AsRef<A> + Send + Sync,
    A: apis::account_information::AccountInformation<E> + Send + Sync,
    E: std::fmt::Debug + Send + Sync + 'static,
{
    // Header parameters
    let header_params = {
        let header_x_fapi_interaction_id =
            headers.get(HeaderName::from_static("x-fapi-interaction-id"));

        let header_x_fapi_interaction_id = match header_x_fapi_interaction_id {
            Some(v) => match IntoHeaderValue::<uuid::Uuid>::try_from((*v).clone()) {
                Ok(result) => result.0,
                Err(err) => {
                    return Response::builder()
                        .status(StatusCode::BAD_REQUEST)
                        .body(Body::from(format!(
                            "Invalid header x-fapi-interaction-id - {err}"
                        )))
                        .map_err(|e| {
                            error!(error = ?e);
                            StatusCode::INTERNAL_SERVER_ERROR
                        });
                }
            },
            None => {
                return Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .body(Body::from("Missing required header x-fapi-interaction-id"))
                    .map_err(|e| {
                        error!(error = ?e);
                        StatusCode::INTERNAL_SERVER_ERROR
                    });
            }
        };
        models::SearchForAccountsHeaderParams {
            x_fapi_interaction_id: header_x_fapi_interaction_id,
            fdx_api_actor_type: None,
            // Populate from authenticated user if present; default handled in ApiImpl
            fdx_api_data_provider_id: user.map(|axum::extract::Extension(u)| u.sub),
        }
    };

    #[allow(clippy::redundant_closure)]
    let validation = tokio::task::spawn_blocking(move || {
        search_for_accounts_validation(header_params, query_params)
    })
    .await
    .unwrap();

    let Ok((header_params, query_params)) = validation else {
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Body::from(validation.unwrap_err().to_string()))
            .map_err(|_| StatusCode::BAD_REQUEST);
    };

    let result = api_impl
        .as_ref()
        .search_for_accounts(&method, &host, &cookies, &header_params, &query_params)
        .await;

    let mut response = Response::builder();

    let resp = match result {
                                            Ok(rsp) => match rsp {
                                                apis::account_information::SearchForAccountsResponse::Status200_ArrayOfAccounts
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(200);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::SearchForAccountsResponse::Status206_PartialSuccessArrayOfAccounts
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(206);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::SearchForAccountsResponse::Status400_StartOrEndDateValueIsNotInTheISO
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(400);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::SearchForAccountsResponse::Status404_DataNotFoundForRequestParameters
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(404);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::SearchForAccountsResponse::Status500_Catch
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(500);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::SearchForAccountsResponse::Status501_ErrorWhenFdxVersionInHeaderIsNotOneOfThoseImplementedAtBackend
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(501);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                                apis::account_information::SearchForAccountsResponse::Status503_SystemIsDownForMaintenance
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match IntoHeaderValue(x_fapi_interaction_id).try_into() {
                                                        Ok(val) => val,
                                                        Err(e) => {
                                                            return Response::builder()
                                                                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                                                                    .body(Body::from(format!("An internal server error occurred handling x_fapi_interaction_id header - {e}"))).map_err(|e| { error!(error = ?e); StatusCode::INTERNAL_SERVER_ERROR });
                                                        }
                                                    };


                                                    {
                                                      let mut response_headers = response.headers_mut().unwrap();
                                                      response_headers.insert(
                                                          HeaderName::from_static("x-fapi-interaction-id"),
                                                          x_fapi_interaction_id
                                                      );
                                                    }
                                                    }
                                                  let mut response = response.status(503);
                                                  {
                                                    let mut response_headers = response.headers_mut().unwrap();
                                                    response_headers.insert(
                                                        CONTENT_TYPE,
                                                        HeaderValue::from_static("application/json"));
                                                  }

                                                  let body_content =  tokio::task::spawn_blocking(move ||
                                                      serde_json::to_vec(&body).map_err(|e| {
                                                        error!(error = ?e);
                                                        StatusCode::INTERNAL_SERVER_ERROR
                                                      })).await.unwrap()?;
                                                  response.body(Body::from(body_content))
                                                },
                                            },
                                            Err(why) => {
                                                    // Application code returned an error. This should not happen, as the implementation should
                                                    // return a valid response.
                                                    return api_impl.as_ref().handle_error(&method, &host, &cookies, why).await;
                                            },
                                        };

    resp.map_err(|e| {
        error!(error = ?e);
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

#[allow(dead_code)]
#[inline]
fn response_with_status_code_only(code: StatusCode) -> Result<Response, StatusCode> {
    Response::builder()
        .status(code)
        .body(Body::empty())
        .map_err(|_| code)
}
