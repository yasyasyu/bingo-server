use crate::domain::DomainError;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// API のエラー
///
/// `{ "error": "<メッセージ>" }` の形の JSON と、対応するステータスコードを返します。
#[derive(Debug, PartialEq, Eq)]
pub enum ApiError {
    /// リクエストの内容が正しくない (400)
    BadRequest(String),
    /// 今の状態では処理できない (409)
    Conflict(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            ApiError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            ApiError::Conflict(m) => (StatusCode::CONFLICT, m),
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}

impl From<DomainError> for ApiError {
    fn from(e: DomainError) -> Self {
        let msg = e.to_string();
        match e {
            DomainError::GuestCountMismatch { .. } | DomainError::GuestIndexOutOfRange { .. } => {
                ApiError::BadRequest(msg)
            }
            DomainError::IncompleteGuests(_) => ApiError::Conflict(msg),
        }
    }
}
