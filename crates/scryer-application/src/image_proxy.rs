use crate::{
    AppUseCase, ImageProxyKind, ImageProxyOwnerType, ImageProxyRegistration, ImageProxyRepository,
};
use std::sync::Arc;

pub fn image_proxy_source_token(
    normalized_upstream_url: Option<&str>,
    owner_type: Option<ImageProxyOwnerType>,
    owner_id: Option<&str>,
    image_kind: ImageProxyKind,
) -> String {
    fn update_part(hasher: &mut blake3::Hasher, value: Option<&str>) {
        match value {
            Some(value) => {
                hasher.update(&[1]);
                hasher.update(&(value.len() as u64).to_be_bytes());
                hasher.update(value.as_bytes());
            }
            None => {
                hasher.update(&[0]);
            }
        }
    }

    let mut hasher = blake3::Hasher::new();
    hasher.update(b"scryer:image-proxy-source:v1");
    update_part(&mut hasher, normalized_upstream_url);
    update_part(&mut hasher, owner_type.map(ImageProxyOwnerType::as_str));
    update_part(&mut hasher, owner_id);
    update_part(&mut hasher, Some(image_kind.as_str()));
    hasher.finalize().to_hex().to_string()
}

/// One display size the image proxy serves for a kind of image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageProxyVariant {
    /// The variant's name in the image route.
    pub name: &'static str,
    /// The widest a cached JPEG of this variant is re-encoded at.
    pub width: u32,
    /// TMDB's fixed-width rendition that covers the variant, fetched for it.
    pub tmdb_size: &'static str,
}

const fn variant(name: &'static str, width: u32, tmdb_size: &'static str) -> ImageProxyVariant {
    ImageProxyVariant {
        name,
        width,
        tmdb_size,
    }
}

/// The variants the proxy serves for `kind`, widest first. A `w250` poster
/// is fetched at TMDB's `w300` and keeps those 300 pixels.
pub fn image_proxy_variants(kind: ImageProxyKind) -> &'static [ImageProxyVariant] {
    const POSTER: &[ImageProxyVariant] = &[variant("w250", 300, "w300"), variant("w70", 70, "w92")];
    const FANART: &[ImageProxyVariant] = &[
        variant("w1280", 1280, "w1280"),
        variant("w300", 300, "w300"),
    ];
    const EPISODE_STILL: &[ImageProxyVariant] = &[variant("w300", 300, "w300")];
    const PERSON: &[ImageProxyVariant] = &[variant("w185", 185, "w185")];
    match kind {
        ImageProxyKind::Poster => POSTER,
        ImageProxyKind::Fanart => FANART,
        ImageProxyKind::EpisodeStill => EPISODE_STILL,
        ImageProxyKind::Person => PERSON,
    }
}

/// `variant` of `kind`, when the proxy serves it.
pub fn image_proxy_variant(
    kind: ImageProxyKind,
    variant: &str,
) -> Option<&'static ImageProxyVariant> {
    image_proxy_variants(kind)
        .iter()
        .find(|candidate| candidate.name == variant)
}

/// The address to fetch an image from at a display size. TMDB's image CDN
/// serves each asset at fixed widths, so its address is rewritten to the width
/// that covers the variant; a host without sized renditions keeps its address.
/// None when the address is not a URL or the kind has no such variant.
pub fn image_upstream_variant_url(
    source_url: &str,
    kind: ImageProxyKind,
    variant: &str,
) -> Option<String> {
    let mut parsed = url::Url::parse(source_url).ok()?;
    if parsed.host_str()?.eq_ignore_ascii_case("image.tmdb.org") {
        let size = image_proxy_variant(kind, variant)?.tmdb_size;
        let path = parsed.path();
        let prefix = "/t/p/";
        let rest = path.strip_prefix(prefix)?;
        let (_, asset) = rest.split_once('/')?;
        parsed.set_path(&format!("{prefix}{size}/{asset}"));
    }
    Some(parsed.to_string())
}

impl AppUseCase {
    pub fn media_image_url(
        &self,
        upstream_url: Option<&str>,
        owner_type: Option<ImageProxyOwnerType>,
        owner_id: Option<&str>,
        image_kind: ImageProxyKind,
        default_variant: &str,
    ) -> Option<String> {
        let upstream_url = upstream_url
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        if upstream_url.is_none() && owner_id.is_none() {
            return None;
        }

        Some(
            self.services
                .library
                .image_proxy
                .register_image_source(ImageProxyRegistration {
                    upstream_url,
                    owner_type,
                    owner_id: owner_id.map(str::to_string),
                    image_kind,
                    default_variant: default_variant.to_string(),
                }),
        )
    }

    pub fn image_proxy_repository(&self) -> Arc<dyn ImageProxyRepository> {
        self.services.library.image_proxy.clone()
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::image_proxy_source_token;
    use crate::{ImageProxyKind, ImageProxyOwnerType};

    #[test]
    fn source_tokens_use_unambiguous_versioned_context() {
        let left = image_proxy_source_token(
            Some("https://image.tmdb.org/t/p/original/a.jpg"),
            Some(ImageProxyOwnerType::Title),
            Some("a\0b"),
            ImageProxyKind::Poster,
        );
        let right = image_proxy_source_token(
            Some("https://image.tmdb.org/t/p/original/a.jpg\0a"),
            Some(ImageProxyOwnerType::Title),
            Some("b"),
            ImageProxyKind::Poster,
        );
        assert_ne!(left, right);
        let other_owner = image_proxy_source_token(
            Some("https://image.tmdb.org/t/p/original/a.jpg"),
            Some(ImageProxyOwnerType::Episode),
            Some("a\0b"),
            ImageProxyKind::Poster,
        );
        assert_ne!(left, other_owner);
    }

    /// Stored codes are part of every source token, so each one is fixed.
    #[test]
    fn owner_types_and_kinds_keep_their_stored_codes() {
        assert_eq!(
            ImageProxyOwnerType::ALL.map(ImageProxyOwnerType::as_str),
            [
                "title",
                "episode",
                "season",
                "movie",
                "discovery",
                "media_request",
                "metadata_search",
                "metadata_movie",
                "metadata_series",
                "metadata_episode",
            ]
        );
        assert_eq!(
            ImageProxyKind::ALL.map(ImageProxyKind::as_str),
            ["poster", "fanart", "episode_still", "person"]
        );
        for owner in ImageProxyOwnerType::ALL {
            assert_eq!(ImageProxyOwnerType::from_code(owner.as_str()), Some(owner));
        }
        for kind in ImageProxyKind::ALL {
            assert_eq!(ImageProxyKind::from_code(kind.as_str()), Some(kind));
        }
        assert_eq!(ImageProxyOwnerType::from_code("Title"), None);
        assert_eq!(ImageProxyKind::from_code("logo"), None);
    }

    /// Every variant the proxy serves, with its width and TMDB rendition,
    /// widest first within each kind.
    #[test]
    fn proxy_variants_carry_their_width_and_tmdb_rendition() {
        let table = ImageProxyKind::ALL
            .into_iter()
            .flat_map(|kind| {
                super::image_proxy_variants(kind)
                    .iter()
                    .map(move |variant| {
                        (
                            kind.as_str(),
                            variant.name,
                            variant.width,
                            variant.tmdb_size,
                        )
                    })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            table,
            [
                ("poster", "w250", 300, "w300"),
                ("poster", "w70", 70, "w92"),
                ("fanart", "w1280", 1280, "w1280"),
                ("fanart", "w300", 300, "w300"),
                ("episode_still", "w300", 300, "w300"),
                ("person", "w185", 185, "w185"),
            ]
        );
        assert!(super::image_proxy_variant(ImageProxyKind::Poster, "original").is_none());
    }
}
