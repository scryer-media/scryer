pub fn normalize_subtitle_language_code(code: &str) -> Option<String> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return None;
    }

    let upper = trimmed.replace('_', "-").to_ascii_uppercase();
    let normalized = match upper.as_str() {
        "ALB" | "SQ" | "SQI" => "sqi",
        "ARA" | "AR" => "ara",
        "ARM" | "HY" | "HYE" => "hye",
        "BAQ" | "EU" | "EUS" => "eus",
        "BEN" | "BN" => "ben",
        "BOS" | "BS" => "bos",
        "BUL" | "BG" | "BGAUDIO" | "BG-AUDIO" => "bul",
        "BUR" | "MY" | "MYA" => "mya",
        "CAT" | "CA" => "cat",
        "CHI" | "ZH" | "ZHO" | "ZH-CN" | "CHS" | "SC" | "ZHS" | "HANS" | "GB" => "zho",
        "CHT" | "TC" | "ZHT" | "HANT" | "BIG5" | "ZH-TW" => "zht",
        "CES" | "CS" | "CZE" => "ces",
        "DAN" | "DA" | "DK" => "dan",
        "DE" | "DEU" | "GER" | "GERMAN" => "deu",
        "DUT" | "NL" | "NLD" => "nld",
        "EA" | "ES-MX" => "ea",
        "EL" | "ELL" | "GRE" => "ell",
        "EN" | "ENG" | "EN-GB" | "EN-US" => "eng",
        "ES" | "SPA" | "ESP" => "spa",
        "EST" | "ET" => "est",
        "FA" | "FAS" | "PER" => "fas",
        "FI" | "FIN" => "fin",
        "FRA" | "FR" | "FRE" | "VF" | "VF2" | "VFF" | "VFQ" => "fra",
        "GEO" | "KA" | "KAT" => "kat",
        "HE" | "HEB" | "IW" => "heb",
        "HI" | "HIN" => "hin",
        "HR" | "HRV" => "hrv",
        "HU" | "HUN" => "hun",
        "ICE" | "IS" | "ISL" => "isl",
        "ID" | "IND" => "ind",
        "IT" | "ITA" => "ita",
        "JA" | "JPN" | "JP" => "jpn",
        "KO" | "KOR" | "KORSUB" | "KORSUBS" => "kor",
        "LAV" | "LV" => "lav",
        "LIT" | "LT" => "lit",
        "MAC" | "MK" | "MKD" => "mkd",
        "MAY" | "MS" | "MSA" => "msa",
        "NOR" | "NB" | "NN" | "NO" => "nor",
        "PL" | "POL" => "pol",
        "POB" | "PB" | "PT-BR" => "pob",
        "POR" | "PT" | "PT-PT" => "por",
        "RO" | "RON" | "RUM" | "RODUBBED" => "ron",
        "RU" | "RUS" => "rus",
        "SCC" | "SR" | "SRP" => "srp",
        "SIN" | "SI" => "sin",
        "SK" | "SLK" | "SLO" => "slk",
        "SLV" | "SL" => "slv",
        "SV" | "SWE" => "swe",
        "TH" | "THA" => "tha",
        "TR" | "TUR" => "tur",
        "UK" | "UKR" => "ukr",
        "UR" | "URD" => "urd",
        "VI" | "VIE" => "vie",
        _ if upper.len() == 3 && upper.chars().all(|ch| ch.is_ascii_alphanumeric()) => {
            return Some(upper.to_ascii_lowercase());
        }
        _ => return None,
    };

    Some(normalized.to_string())
}

/// The subtitle code of a language someone chose for a subtitle, or `None`
/// when `code` names no language. [`normalize_subtitle_language_code`] also
/// keeps three-letter codes it does not know, as providers and files give them.
pub(crate) fn normalize_known_subtitle_language_code(code: &str) -> Option<String> {
    normalize_subtitle_language_code(code).filter(|code| {
        // Scryer's own codes for regional variants ISO 639-2 does not tell apart.
        matches!(code.as_str(), "ea" | "pob" | "zht")
            || crate::media::language::is_language_code(code)
    })
}

pub fn same_subtitle_language(a: &str, b: &str) -> bool {
    match (
        normalize_subtitle_language_code(a),
        normalize_subtitle_language_code(b),
    ) {
        (Some(left), Some(right)) => left == right,
        _ => false,
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn normalizes_legacy_and_provider_codes() {
        assert_eq!(
            normalize_subtitle_language_code("fre").as_deref(),
            Some("fra")
        );
        assert_eq!(
            normalize_subtitle_language_code("ger").as_deref(),
            Some("deu")
        );
        assert_eq!(
            normalize_subtitle_language_code("pt-PT").as_deref(),
            Some("por")
        );
        assert_eq!(
            normalize_subtitle_language_code("pt-BR").as_deref(),
            Some("pob")
        );
        assert_eq!(
            normalize_subtitle_language_code("zh-CN").as_deref(),
            Some("zho")
        );
        assert_eq!(
            normalize_subtitle_language_code("zh-TW").as_deref(),
            Some("zht")
        );
        assert_eq!(
            normalize_subtitle_language_code("es-MX").as_deref(),
            Some("ea")
        );
    }

    #[test]
    fn a_chosen_language_must_be_a_known_one() {
        for (code, expected) in [
            ("sv", "swe"),
            ("GER", "deu"),
            ("pt-BR", "pob"),
            ("zht", "zht"),
            ("ea", "ea"),
            // Known to ISO 639-2, though the picker does not offer it.
            ("wel", "wel"),
            ("tam", "tam"),
        ] {
            assert_eq!(
                normalize_known_subtitle_language_code(code).as_deref(),
                Some(expected),
                "{code}"
            );
        }
        for code in ["zz9", "xyz", "123", "und", "zxx", "mul", "e", "", "../"] {
            assert_eq!(
                normalize_known_subtitle_language_code(code),
                None,
                "{code:?}"
            );
        }
    }

    /// The upload dialog offers the web picker's languages: each must be one
    /// the server takes.
    #[test]
    fn every_language_the_web_picker_offers_is_known() {
        let table = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../apps/scryer-web/lib/constants/subtitle-languages.ts"),
        )
        .expect("the web picker table should be readable");
        let codes: Vec<&str> = table
            .split("code: \"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect();
        assert!(!codes.is_empty());
        for code in codes {
            assert!(
                normalize_known_subtitle_language_code(code).is_some(),
                "{code}"
            );
        }
    }

    #[test]
    fn compares_language_aliases() {
        assert!(same_subtitle_language("fre", "fra"));
        assert!(same_subtitle_language("pt-PT", "por"));
        assert!(same_subtitle_language("zh-CN", "zho"));
        assert!(!same_subtitle_language("por", "pob"));
    }
}
