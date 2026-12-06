//! Absolute paths on two machines, compared by whole components.
//!
//! A storage mapping joins a path prefix as Scryer sees it to the same
//! storage as an executor sees it. Either side may be a POSIX path or a
//! Windows path (a drive path or a UNC share), so a path is parsed into a root
//! and its components and written back with the separator of its own style.
//! Nothing here touches a filesystem.
//!
//! Case: drive letters and the server and share of a UNC path are compared
//! ignoring ASCII case, since no system treats them otherwise. Folder and file
//! components are compared exactly, on both styles. A POSIX filesystem is
//! case-sensitive, a Windows share can be (a Samba export, or an NTFS folder
//! with case sensitivity turned on), and Scryer's own paths come from its
//! directory listings, so their case is already the storage's. A source whose
//! case differs from a mapping is therefore left unmapped, and the job reads
//! it over the link; it is never sent to a folder that may be a different one.

/// How a path is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathStyle {
    /// `/` separated, rooted at `/`.
    Posix,
    /// `\` separated (`/` accepted on input), rooted at a drive or a share.
    Windows,
}

#[derive(Clone, Debug)]
enum Root {
    Posix,
    /// An upper-case drive letter.
    Drive(char),
    Unc {
        server: String,
        share: String,
    },
}

impl PartialEq for Root {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Posix, Self::Posix) => true,
            (Self::Drive(a), Self::Drive(b)) => a == b,
            (
                Self::Unc { server, share },
                Self::Unc {
                    server: other_server,
                    share: other_share,
                },
            ) => {
                server.eq_ignore_ascii_case(other_server) && share.eq_ignore_ascii_case(other_share)
            }
            _ => false,
        }
    }
}

/// Why text is not an absolute path this module can map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathProblem {
    /// Empty, or only blanks.
    Empty,
    /// Relative, drive-relative (`C:folder`) or rooted at nothing known.
    NotAbsolute,
    /// A control character, a `.` or `..` component, a Windows device or
    /// verbatim path (`\\?\`, `\\.\`), a UNC path without a share, or a
    /// Windows component holding a character Windows forbids.
    Invalid,
}

/// An absolute path parsed into its root and its components.
#[derive(Clone, Debug, PartialEq)]
pub struct AbsolutePath {
    root: Root,
    components: Vec<String>,
}

/// Characters a Windows file or folder name cannot hold, besides control
/// characters. `\` and `/` are separators there.
const WINDOWS_FORBIDDEN: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

fn windows_component_ok(component: &str) -> bool {
    !component.contains(WINDOWS_FORBIDDEN)
}

fn posix_component_ok(component: &str) -> bool {
    !component.contains('/')
}

/// Split a path's remainder into components, dropping empty ones (repeated
/// and trailing separators) and refusing `.` and `..`.
fn components(rest: &str, separators: &[char]) -> Result<Vec<String>, PathProblem> {
    let mut out = Vec::new();
    for component in rest.split(separators) {
        match component {
            "" => {}
            "." | ".." => return Err(PathProblem::Invalid),
            _ => out.push(component.to_string()),
        }
    }
    Ok(out)
}

impl AbsolutePath {
    /// Parse `text` as an absolute POSIX or Windows path. Surrounding blanks
    /// are not trimmed: they are part of a name.
    pub fn parse(text: &str) -> Result<Self, PathProblem> {
        if text.trim().is_empty() {
            return Err(PathProblem::Empty);
        }
        if text.chars().any(char::is_control) {
            return Err(PathProblem::Invalid);
        }
        // `\\server\share` and `//server/share` are UNC paths. POSIX leaves a
        // leading `//` to the system, and no Scryer library path starts so.
        let unc = text.strip_prefix(r"\\").or_else(|| {
            text.strip_prefix("//")
                .filter(|rest| !rest.starts_with('/'))
        });
        if unc.is_none()
            && let Some(rest) = text.strip_prefix('/')
        {
            return Ok(Self {
                root: Root::Posix,
                components: components(rest, &['/'])?,
            });
        }
        if let Some(rest) = unc {
            if rest.starts_with('?') || rest.starts_with('.') {
                return Err(PathProblem::Invalid);
            }
            let mut parts = rest.splitn(3, ['\\', '/']);
            let server = parts.next().unwrap_or_default();
            let share = parts.next().unwrap_or_default();
            if server.is_empty()
                || share.is_empty()
                || !windows_component_ok(server)
                || !windows_component_ok(share)
            {
                return Err(PathProblem::Invalid);
            }
            let components = components(parts.next().unwrap_or_default(), &['\\', '/'])?;
            if !components.iter().all(|c| windows_component_ok(c)) {
                return Err(PathProblem::Invalid);
            }
            return Ok(Self {
                root: Root::Unc {
                    server: server.to_string(),
                    share: share.to_string(),
                },
                components,
            });
        }
        let mut chars = text.chars();
        if let (Some(letter), Some(':')) = (chars.next(), chars.next())
            && letter.is_ascii_alphabetic()
        {
            let rest = chars.as_str();
            if !rest.starts_with(['\\', '/']) {
                return Err(PathProblem::NotAbsolute);
            }
            let components = components(rest, &['\\', '/'])?;
            if !components.iter().all(|c| windows_component_ok(c)) {
                return Err(PathProblem::Invalid);
            }
            return Ok(Self {
                root: Root::Drive(letter.to_ascii_uppercase()),
                components,
            });
        }
        Err(PathProblem::NotAbsolute)
    }

    pub fn style(&self) -> PathStyle {
        match self.root {
            Root::Posix => PathStyle::Posix,
            Root::Drive(_) | Root::Unc { .. } => PathStyle::Windows,
        }
    }

    /// The path written in its own style, with no trailing separator except
    /// on a bare root.
    pub fn render(&self) -> String {
        match &self.root {
            Root::Posix => format!("/{}", self.components.join("/")),
            Root::Drive(letter) => format!("{letter}:\\{}", self.components.join("\\")),
            Root::Unc { server, share } => {
                let mut out = format!(r"\\{server}\{share}");
                for component in &self.components {
                    out.push('\\');
                    out.push_str(component);
                }
                out
            }
        }
    }

    /// How many components it has below its root.
    pub fn depth(&self) -> usize {
        self.components.len()
    }

    /// Whether `prefix` is this path or one of its folders, by whole
    /// components.
    pub fn starts_with(&self, prefix: &AbsolutePath) -> bool {
        self.root == prefix.root
            && self.components.len() >= prefix.components.len()
            && self
                .components
                .iter()
                .zip(&prefix.components)
                .all(|(a, b)| a == b)
    }

    /// Whether the two name the same path.
    pub fn same_as(&self, other: &AbsolutePath) -> bool {
        self.starts_with(other) && self.components.len() == other.components.len()
    }

    /// This path with `prefix` replaced by `onto`; `None` when `prefix` is
    /// not a prefix of it, or when a component below the prefix cannot be
    /// written in `onto`'s style.
    pub fn rebase(&self, prefix: &AbsolutePath, onto: &AbsolutePath) -> Option<AbsolutePath> {
        if !self.starts_with(prefix) {
            return None;
        }
        let rest = &self.components[prefix.components.len()..];
        let fits = match onto.style() {
            PathStyle::Posix => rest.iter().all(|c| posix_component_ok(c)),
            PathStyle::Windows => rest.iter().all(|c| windows_component_ok(c)),
        };
        if !fits {
            return None;
        }
        let mut components = onto.components.clone();
        components.extend(rest.iter().cloned());
        Some(AbsolutePath {
            root: onto.root.clone(),
            components,
        })
    }
}
