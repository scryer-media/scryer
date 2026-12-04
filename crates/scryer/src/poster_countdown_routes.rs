//! Countdown layers: the "leaving in N days" badge a season poster or an
//! episode title card is pushed with, drawn alone by the overlay renderer so
//! the web client can lay it over the image it shows. Scryer then shows the
//! badge a media server is sent, not an imitation of it.

use std::collections::HashMap;

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use chrono::NaiveDate;
use scryer_application::AppUseCase;
use scryer_application::overlays::{
    MAX_COUNTDOWN_DAYS, OverlayCountdown, PosterOverlayImageRead, PushShape,
};

use crate::{title_image_not_modified, title_image_response};

/// `GET /images/countdowns/{shape}?due=YYYY-MM-DD&days=N&w=W&h=H`: the
/// countdown for an image of `w` x `h` of `shape` (`portrait` or
/// `landscape`), due on `due` with `days` left.
pub(crate) const COUNTDOWN_LAYER_PATH: &str = "/images/countdowns/{shape}";

/// The query parameter that asks a title poster route for the dated poster.
pub(crate) const COUNTDOWN_QUERY: &str = "countdown";

pub(crate) async fn countdown_layer_handler(
    State(app): State<AppUseCase>,
    AxumPath(shape): AxumPath<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let Some(request) = LayerRequest::parse(&shape, &query) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    match app
        .poster_countdown_layer(
            request.countdown,
            request.shape,
            request.width,
            request.height,
            |etag| title_image_not_modified(etag, None, &headers),
        )
        .await
    {
        Ok(PosterOverlayImageRead::Answered(response)) => response,
        Ok(PosterOverlayImageRead::Image(image)) => {
            title_image_response(image.bytes, image.content_type, &image.etag, None, &headers)
        }
        Ok(PosterOverlayImageRead::Original) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            tracing::warn!(error = %error, "failed to draw a countdown layer");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct LayerRequest {
    countdown: OverlayCountdown,
    shape: PushShape,
    width: u32,
    height: u32,
}

impl LayerRequest {
    fn parse(shape: &str, query: &HashMap<String, String>) -> Option<Self> {
        let shape = match shape {
            "portrait" => PushShape::Portrait,
            "landscape" => PushShape::Landscape,
            _ => return None,
        };
        let date = NaiveDate::parse_from_str(query.get("due")?, "%Y-%m-%d").ok()?;
        let days_left = query
            .get("days")?
            .parse::<u32>()
            .ok()
            .filter(|days| *days <= MAX_COUNTDOWN_DAYS)?;
        let side = |key: &str| query.get(key)?.parse::<u32>().ok().filter(|side| *side > 0);
        Some(Self {
            countdown: OverlayCountdown { date, days_left },
            shape,
            width: side("w")?,
            height: side("h")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect()
    }

    #[test]
    fn a_layer_request_reads_its_shape_countdown_and_size() {
        let parsed = LayerRequest::parse(
            "landscape",
            &query(&[
                ("due", "2026-12-09"),
                ("days", "6"),
                ("w", "300"),
                ("h", "169"),
            ]),
        );
        assert_eq!(
            parsed,
            Some(LayerRequest {
                countdown: OverlayCountdown {
                    date: NaiveDate::from_ymd_opt(2026, 12, 9).unwrap(),
                    days_left: 6,
                },
                shape: PushShape::Landscape,
                width: 300,
                height: 169,
            })
        );
    }

    #[test]
    fn a_layer_request_refuses_what_no_badge_shows() {
        let good = [
            ("due", "2026-12-09"),
            ("days", "6"),
            ("w", "300"),
            ("h", "169"),
        ];
        assert!(LayerRequest::parse("square", &query(&good)).is_none());
        for (key, bad) in [
            ("due", "12/09/2026"),
            ("days", "10000"),
            ("days", "-1"),
            ("w", "0"),
            ("h", "tall"),
        ] {
            let mut pairs = query(&good);
            pairs.insert(key.to_string(), bad.to_string());
            assert!(
                LayerRequest::parse("portrait", &pairs).is_none(),
                "{key}={bad}"
            );
        }
        let mut missing = query(&good);
        missing.remove("w");
        assert!(LayerRequest::parse("portrait", &missing).is_none());
    }
}
