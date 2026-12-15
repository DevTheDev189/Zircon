//! External mod API clients (Modrinth & CurseForge).

pub mod curseforge;
pub mod modrinth;
pub mod versions;

use std::fmt;

use serde::{Deserialize, Serialize};

/// Unified screenshot/gallery item for Rich Mod Discovery.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RichModImage {
    pub url: String,
    pub thumbnail_url: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub featured: bool,
}

/// Unified dependency entry for Rich Mod Discovery.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RichModDependency {
    pub project_id: Option<String>,
    pub title: Option<String>,
    pub dependency_type: String,
}

/// Provider-agnostic rich project metadata shared by both `zircon-server` and `zircon-launcher`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RichModDetails {
    pub id: String,
    pub slug: String,
    pub origin: String,
    pub title: String,
    pub summary: String,
    pub body: String,
    pub body_format: String, // "markdown" | "html"
    pub icon_url: String,
    pub author: String,
    pub downloads: u64,
    pub followers: Option<u64>,
    pub client_side: Option<String>,
    pub server_side: Option<String>,
    pub categories: Vec<String>,
    pub loaders: Vec<String>,
    pub game_versions: Vec<String>,
    pub license: Option<String>,
    pub updated_at: Option<String>,
    pub project_url: Option<String>,
    pub source_url: Option<String>,
    pub wiki_url: Option<String>,
    pub issues_url: Option<String>,
    pub discord_url: Option<String>,
    pub gallery: Vec<RichModImage>,
    pub dependencies: Vec<RichModDependency>,
}

/// Fetches unified `RichModDetails` from Modrinth (project + latest version dependencies).
pub async fn fetch_modrinth_rich_details(
    client: &modrinth::ModrinthApiClient,
    project_id: &str,
    mc_version: Option<&str>,
    loader: Option<&str>,
) -> Result<RichModDetails, ApiError> {
    let project = client.get_project(project_id).await?;
    let versions = client
        .list_project_versions(project_id, mc_version, loader)
        .await
        .unwrap_or_default();

    let mut dependencies = Vec::new();
    if let Some(latest) = versions.first() {
        for dep in &latest.dependencies {
            dependencies.push(RichModDependency {
                project_id: dep.project_id.clone(),
                title: dep.file_name.clone(),
                dependency_type: dep.dependency_type.clone(),
            });
        }
    }

    let gallery = project
        .gallery
        .into_iter()
        .filter(|g| !g.url.trim().is_empty())
        .map(|g| RichModImage {
            url: g.url,
            thumbnail_url: None,
            title: g.title,
            description: g.description,
            featured: g.featured,
        })
        .collect();

    let slug_or_id = if project.slug.is_empty() {
        project.id.clone()
    } else {
        project.slug.clone()
    };

    Ok(RichModDetails {
        id: project.id,
        slug: project.slug,
        origin: "modrinth".to_string(),
        title: project.title,
        summary: project.description.clone(),
        body: project.body.unwrap_or(project.description),
        body_format: "markdown".to_string(),
        icon_url: project.icon_url,
        author: project.author,
        downloads: project.downloads,
        followers: Some(project.followers),
        client_side: project.client_side,
        server_side: project.server_side,
        categories: project.categories,
        loaders: project.loaders,
        game_versions: project.game_versions,
        license: project.license.map(|l| {
            if !l.name.trim().is_empty() {
                l.name
            } else {
                l.id
            }
        }),
        updated_at: project.updated,
        project_url: Some(format!("https://modrinth.com/project/{slug_or_id}")),
        source_url: project.source_url,
        wiki_url: project.wiki_url,
        issues_url: project.issues_url,
        discord_url: project.discord_url,
        gallery,
        dependencies,
    })
}

/// Fetches unified `RichModDetails` from CurseForge (mod metadata + HTML description).
pub async fn fetch_curseforge_rich_details(
    client: &curseforge::CurseForgeApiClient,
    mod_id: i64,
) -> Result<RichModDetails, ApiError> {
    let (m, description_html) = tokio::try_join!(
        client.get_mod(mod_id),
        client.get_mod_description(mod_id)
    )?;

    let author = m.authors_string();
    let categories = m.categories.iter().map(|c| c.name.clone()).collect();
    let icon_url = m
        .logo
        .as_ref()
        .map(|l| {
            if !l.thumbnail_url.is_empty() {
                l.thumbnail_url.clone()
            } else {
                l.url.clone()
            }
        })
        .unwrap_or_default();

    let gallery = m
        .screenshots
        .into_iter()
        .filter(|s| !s.url.trim().is_empty())
        .map(|s| RichModImage {
            url: s.url,
            thumbnail_url: if s.thumbnail_url.is_empty() {
                None
            } else {
                Some(s.thumbnail_url)
            },
            title: if s.title.is_empty() {
                None
            } else {
                Some(s.title)
            },
            description: if s.description.is_empty() {
                None
            } else {
                Some(s.description)
            },
            featured: false,
        })
        .collect();

    let mut game_versions: Vec<String> = Vec::new();
    for f in &m.latest_files {
        for gv in &f.game_versions {
            if !gv.trim().is_empty() && !game_versions.contains(gv) {
                game_versions.push(gv.clone());
            }
        }
    }

    let links = m.links.unwrap_or_default();
    Ok(RichModDetails {
        id: m.id.to_string(),
        slug: m.slug,
        origin: "curseforge".to_string(),
        title: m.name,
        summary: m.summary.clone(),
        body: if description_html.trim().is_empty() {
            m.summary
        } else {
            description_html
        },
        body_format: "html".to_string(),
        icon_url,
        author,
        downloads: m.download_count,
        followers: None,
        client_side: None,
        server_side: None,
        categories,
        loaders: Vec::new(),
        game_versions,
        license: None,
        updated_at: m.date_modified,
        project_url: links.website_url,
        source_url: links.source_url,
        wiki_url: links.wiki_url,
        issues_url: links.issues_url,
        discord_url: None,
        gallery,
        dependencies: Vec::new(),
    })
}

/// Error raised by the provider API clients.
#[derive(Debug)]
pub enum ApiError {
    /// Transport / decoding failure.
    Http(reqwest::Error),
    /// Non-2xx HTTP response with the response body attached for diagnostics.
    Status { status: u16, body: String },
    /// The response body could not be decoded.
    Json(serde_json::Error),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::Http(e) => write!(f, "HTTP request failed: {e}"),
            ApiError::Status { status, body } => {
                write!(f, "API returned HTTP {status}: {body}")
            }
            ApiError::Json(e) => write!(f, "failed to decode API response: {e}"),
        }
    }
}

impl std::error::Error for ApiError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ApiError::Http(e) => Some(e),
            ApiError::Json(e) => Some(e),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for ApiError {
    fn from(e: reqwest::Error) -> Self {
        ApiError::Http(e)
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(e: serde_json::Error) -> Self {
        ApiError::Json(e)
    }
}
