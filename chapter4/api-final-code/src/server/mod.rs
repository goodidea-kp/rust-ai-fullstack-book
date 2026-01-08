use std::collections::HashMap;

use axum::Router;
use axum::{body::Body, extract::*, response::Response, routing::*};
use axum_extra::extract::{CookieJar, Host, Query as QueryExtra};
use bytes::Bytes;
use http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header::CONTENT_TYPE};
use tracing::error;
use validator::{Validate, ValidationErrors};

use crate::{header, types::*};

#[allow(unused_imports)]
use crate::{apis, models};

/// Setup API Server.
pub fn new<I, A, E>(api_impl: I) -> Router
where
    I: AsRef<A> + Clone + Send + Sync + 'static,
    A: apis::account_information::AccountInformation<E> + Send + Sync + 'static,
    E: std::fmt::Debug + Send + Sync + 'static,
{
    // build our application with a route
    Router::new()
        .route("/fdx/v6/accounts", get(search_for_accounts::<I, A, E>))
        .route("/fdx/v6/accounts/{account_id}", get(get_account::<I, A, E>))
        .with_state(api_impl)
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
/// GetAccount - GET /fdx/v6/accounts/{accountId}
#[tracing::instrument(skip_all)]
async fn get_account<I, A, E>(
    method: Method,
    host: Host,
    cookies: CookieJar,
    headers: HeaderMap,
    Path(path_params): Path<models::GetAccountPathParams>,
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
            Some(v) => match header::IntoHeaderValue::<uuid::Uuid>::try_from(v) {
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
        let header_fdx_api_actor_type = headers.get(HeaderName::from_static("fdx-api-actor-type"));

        let header_fdx_api_actor_type = match header_fdx_api_actor_type {
            Some(v) => match header::IntoHeaderValue::<String>::try_from(v) {
                Ok(result) => Some(result.0),
                Err(err) => {
                    return Response::builder()
                        .status(StatusCode::BAD_REQUEST)
                        .body(Body::from(format!(
                            "Invalid header FDX-API-Actor-Type - {err}"
                        )))
                        .map_err(|e| {
                            error!(error = ?e);
                            StatusCode::INTERNAL_SERVER_ERROR
                        });
                }
            },
            None => None,
        };
        let header_fdx_api_data_provider_id =
            headers.get(HeaderName::from_static("fdx-api-data-provider-id"));

        let header_fdx_api_data_provider_id = match header_fdx_api_data_provider_id {
            Some(v) => match header::IntoHeaderValue::<String>::try_from(v) {
                Ok(result) => Some(result.0),
                Err(err) => {
                    return Response::builder()
                        .status(StatusCode::BAD_REQUEST)
                        .body(Body::from(format!(
                            "Invalid header FDX-API-Data-Provider-Id - {err}"
                        )))
                        .map_err(|e| {
                            error!(error = ?e);
                            StatusCode::INTERNAL_SERVER_ERROR
                        });
                }
            },
            None => None,
        };

        models::GetAccountHeaderParams {
            x_fapi_interaction_id: header_x_fapi_interaction_id,
            fdx_api_actor_type: header_fdx_api_actor_type,
            fdx_api_data_provider_id: header_fdx_api_data_provider_id,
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
/// SearchForAccounts - GET /fdx/v6/accounts
#[tracing::instrument(skip_all)]
async fn search_for_accounts<I, A, E>(
    method: Method,
    host: Host,
    cookies: CookieJar,
    headers: HeaderMap,
    QueryExtra(query_params): QueryExtra<models::SearchForAccountsQueryParams>,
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
            Some(v) => match header::IntoHeaderValue::<uuid::Uuid>::try_from(v) {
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
        let header_fdx_api_actor_type = headers.get(HeaderName::from_static("fdx-api-actor-type"));

        let header_fdx_api_actor_type = match header_fdx_api_actor_type {
            Some(v) => match header::IntoHeaderValue::<String>::try_from(v) {
                Ok(result) => Some(result.0),
                Err(err) => {
                    return Response::builder()
                        .status(StatusCode::BAD_REQUEST)
                        .body(Body::from(format!(
                            "Invalid header FDX-API-Actor-Type - {err}"
                        )))
                        .map_err(|e| {
                            error!(error = ?e);
                            StatusCode::INTERNAL_SERVER_ERROR
                        });
                }
            },
            None => None,
        };
        let header_fdx_api_data_provider_id =
            headers.get(HeaderName::from_static("fdx-api-data-provider-id"));

        let header_fdx_api_data_provider_id = match header_fdx_api_data_provider_id {
            Some(v) => match header::IntoHeaderValue::<String>::try_from(v) {
                Ok(result) => Some(result.0),
                Err(err) => {
                    return Response::builder()
                        .status(StatusCode::BAD_REQUEST)
                        .body(Body::from(format!(
                            "Invalid header FDX-API-Data-Provider-Id - {err}"
                        )))
                        .map_err(|e| {
                            error!(error = ?e);
                            StatusCode::INTERNAL_SERVER_ERROR
                        });
                }
            },
            None => None,
        };

        models::SearchForAccountsHeaderParams {
            x_fapi_interaction_id: header_x_fapi_interaction_id,
            fdx_api_actor_type: header_fdx_api_actor_type,
            fdx_api_data_provider_id: header_fdx_api_data_provider_id,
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                apis::account_information::SearchForAccountsResponse::Status404_AccountWithIdNotFound
                                                    {
                                                        body,
                                                        x_fapi_interaction_id
                                                    }
                                                => {
                                                    if let Some(x_fapi_interaction_id) = x_fapi_interaction_id {
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
                                                    let x_fapi_interaction_id = match header::IntoHeaderValue(x_fapi_interaction_id).try_into() {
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
