//! Whether what a plugin declares about held payloads matches what its
//! component imports.
//!
//! `host_held_payload` decides what the host sends and expects back, and the
//! import decides what the plugin can reach. A plugin that has one without the
//! other would lose the content of every exchange, or hold an interface it
//! never asked for, so it is refused when it is loaded.

use std::fmt;

use scryer_application::reason_codes::ReasonCode;
use scryer_plugin_sdk::PluginDescriptor;
use wasmparser::{Chunk, Parser, Payload};

/// The imports that reach content on the host, without their versions.
const HELD_PAYLOAD_IMPORTS: [&str; 3] = [
    "scryer:payload/held",
    "scryer:payload/archive",
    "scryer:download-client/payload",
];

/// Why a plugin's declaration and its component do not fit together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeldPayloadRefusal {
    /// `host_held_payload` is declared, and nothing is imported to reach it.
    DeclaredNotImported,
    /// The interface is imported, and `host_held_payload` is not declared.
    ImportedNotDeclared,
}

#[cfg(test)]
impl HeldPayloadRefusal {
    pub(crate) const ALL: [Self; 2] = [Self::DeclaredNotImported, Self::ImportedNotDeclared];
}

/// Written out because the refusal displays as its sentence, not its code.
impl ReasonCode for HeldPayloadRefusal {
    fn code(self) -> &'static str {
        match self {
            Self::DeclaredNotImported => "PLUGIN_HELD_PAYLOAD_NOT_IMPORTED",
            Self::ImportedNotDeclared => "PLUGIN_HELD_PAYLOAD_NOT_DECLARED",
        }
    }

    fn parse(code: &str) -> Option<Self> {
        match code {
            "PLUGIN_HELD_PAYLOAD_NOT_IMPORTED" => Some(Self::DeclaredNotImported),
            "PLUGIN_HELD_PAYLOAD_NOT_DECLARED" => Some(Self::ImportedNotDeclared),
            _ => None,
        }
    }
}

impl fmt::Display for HeldPayloadRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::DeclaredNotImported => {
                "the plugin declares host_held_payload, but its component does not import the \
                 interface that reaches held payloads"
            }
            Self::ImportedNotDeclared => {
                "the plugin's component imports the held payload interface, but its descriptor \
                 does not declare host_held_payload"
            }
        })
    }
}

impl std::error::Error for HeldPayloadRefusal {}

impl From<HeldPayloadRefusal> for String {
    fn from(refusal: HeldPayloadRefusal) -> Self {
        refusal.to_string()
    }
}

/// Refuses a plugin whose descriptor and component disagree about held
/// payloads.
pub(crate) fn check_held_payload_contract(
    descriptor: &PluginDescriptor,
    wasm: &[u8],
) -> Result<(), HeldPayloadRefusal> {
    match (descriptor.host_held_payload(), imports_held_payload(wasm)) {
        (true, false) => Err(HeldPayloadRefusal::DeclaredNotImported),
        (false, true) => Err(HeldPayloadRefusal::ImportedNotDeclared),
        (true, true) | (false, false) => Ok(()),
    }
}

/// Whether the component itself names one of [`HELD_PAYLOAD_IMPORTS`]. Modules
/// and components nested in it are passed over. An artifact that is no
/// component imports nothing here; loading it reports what is wrong with it.
fn imports_held_payload(wasm: &[u8]) -> bool {
    let mut parser = Parser::new(0);
    let mut rest = wasm;
    while let Ok(Chunk::Parsed { payload, consumed }) = parser.parse(rest, true) {
        let mut next = consumed;
        match payload {
            Payload::ComponentImportSection(imports) => {
                if imports
                    .into_iter()
                    .map_while(Result::ok)
                    .any(|import| is_held_payload_import(import.name.name))
                {
                    return true;
                }
            }
            Payload::ModuleSection {
                unchecked_range, ..
            }
            | Payload::ComponentSection {
                unchecked_range, ..
            } => {
                let nested = unchecked_range.end.saturating_sub(unchecked_range.start);
                next = usize::try_from(nested)
                    .ok()
                    .and_then(|nested| next.checked_add(nested))
                    .unwrap_or(usize::MAX);
            }
            Payload::End(_) => return false,
            _ => {}
        }
        let Some(after) = rest.get(next..) else {
            return false;
        };
        rest = after;
    }
    false
}

fn is_held_payload_import(name: &str) -> bool {
    let interface = name
        .split_once('@')
        .map_or(name, |(interface, _)| interface);
    HELD_PAYLOAD_IMPORTS.contains(&interface)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn component(body: &str) -> Vec<u8> {
        wat::parse_str(format!("(component {body})")).expect("the component assembles")
    }

    #[test]
    fn only_the_components_own_imports_count() {
        for (body, expected) in [
            ("", false),
            (r#"(import "scryer:host/services@1.0.0" (instance))"#, false),
            (r#"(import "scryer:payload/held@1.0.0" (instance))"#, true),
            (r#"(import "scryer:payload/held@1.4.2" (instance))"#, true),
            (
                r#"(import "scryer:payload/archive@1.0.0" (instance))"#,
                true,
            ),
            (
                r#"(import "scryer:download-client/payload@1.1.0" (instance))"#,
                true,
            ),
            (
                r#"(import "scryer:payload/heldover@1.0.0" (instance))"#,
                false,
            ),
            // Found behind a module, and not inside a nested component.
            (
                r#"(core module (memory 1) (func (export "f")))
                   (import "scryer:payload/held@1.0.0" (instance))"#,
                true,
            ),
            (
                r#"(component (import "scryer:payload/held@1.0.0" (instance)))
                   (import "scryer:host/services@1.0.0" (instance))"#,
                false,
            ),
        ] {
            assert_eq!(imports_held_payload(&component(body)), expected, "{body}");
        }
        assert!(!imports_held_payload(b""));
        assert!(!imports_held_payload(b"not a component"));
        let whole = component(r#"(core module (memory 1)) (import "a:b/c@1.0.0" (instance))"#);
        for length in 0..whole.len() {
            assert!(!imports_held_payload(&whole[..length]), "{length}");
        }
    }

    #[test]
    fn codes_are_distinct_and_prefixed() {
        assert_eq!(
            HeldPayloadRefusal::ALL.map(HeldPayloadRefusal::code),
            [
                "PLUGIN_HELD_PAYLOAD_NOT_IMPORTED",
                "PLUGIN_HELD_PAYLOAD_NOT_DECLARED"
            ]
        );
        for refusal in HeldPayloadRefusal::ALL {
            assert_eq!(HeldPayloadRefusal::parse(refusal.code()), Some(refusal));
        }
    }
}
