//! Poster overlays: the SQL store, the render engine and its file layout.
//! The template contract is specified in `template`.

#[cfg(feature = "image-processing")]
mod engine;
#[cfg(feature = "image-processing")]
mod episode_masters;
#[cfg(feature = "image-processing")]
mod render;
mod store;
#[cfg(feature = "image-processing")]
mod template;
#[cfg(all(test, feature = "image-processing"))]
mod tests;

#[cfg(feature = "image-processing")]
pub use engine::{
    HttpOverlaySourceFetch, MAX_COLLECTION_LOGO_BYTES, OverlayEngine, OverlaySourceFetch,
};
#[cfg(feature = "image-processing")]
pub use episode_masters::EpisodeMasterEngine;
#[cfg(all(test, feature = "image-processing"))]
pub(crate) use render::encode_master;
#[cfg(feature = "image-processing")]
pub use render::{
    BUILTIN_TEMPLATE, COLLECTION_POSTER_HEIGHT, COLLECTION_POSTER_WIDTH, COUNTDOWN_TEMPLATE,
    EMBEDDED_FONT_FAMILY, EPISODE_PREVIEW_HEIGHT, EPISODE_PREVIEW_WIDTH, MARKER_PREFIX,
    MAX_COLLECTION_LOGO_DIMENSION, OverlayRenderer, PREVIEW_HEIGHT, PREVIEW_WIDTH, add_marker,
    has_marker, marker_exif, marker_input_hash,
};
pub use store::PosterOverlayStore;
#[cfg(feature = "image-processing")]
pub use template::{
    EPISODE_BUILTIN_TEMPLATE, LOGO_ID_PREFIX, LOGOS, TEMPLATE_FIELDS, evaluate_condition,
    preprocess, substitute, validate,
};
