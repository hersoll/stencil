use axum::{Json, extract::rejection::JsonRejection, http::StatusCode, response::IntoResponse};
use problems::picker;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::info;
use types::{difficulty::DifficultyCategory, errors::ApiError};

#[derive(Debug, Serialize, Deserialize)]
pub struct SetOptions {
    topics: Vec<i32>,
    starting_difficulty: DifficultyCategory,
    ending_difficulty: DifficultyCategory,
    problem_count: u8,
}

/// Get a list of all the releases
pub async fn get_problem_counts(
    payload: Result<Json<SetOptions>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let options = match payload {
        Ok(Json(options)) => options,
        Err(e) => {
            info!("{}", e.to_string());
            return Err(ApiError::BadRequest(e.to_string()));
        }
    };

    let difficulties = DifficultyCategory::categories_to_absolute_difficulties(
        &options.starting_difficulty,
        &options.ending_difficulty,
    );

    // Is of type {id: i32, absolute_difficulty, relative_difficulty}
    let problems = db::problems::get_valid_problems_from_problem_count_request(
        options.topics,
        difficulties.clone(),
    )
    .await?;

    let min_difficulty = difficulties.first().unwrap();
    let max_difficulty = difficulties.last().unwrap();

    let counts = picker::distribute_problems(
        options.problem_count,
        &problems,
        *min_difficulty,
        *max_difficulty,
    )?;

    Ok((
        StatusCode::OK,
        [
            ("Cache-Control", "public, max-age=3600"), // Cache 1 hour
            ("Content-Type", "application/json"),
        ],
        Json(json!(counts)),
    ))
}
