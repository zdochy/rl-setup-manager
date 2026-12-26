//! The pro player catalog (`data/pros.json`, bundled in the app; Liquipedia, CC BY-SA 3.0).
//! Read-only. The front asks by player id and never sends a path or a link.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const DATA: &str = include_str!("../../data/pros.json");

#[derive(Debug, Deserialize)]
struct File {
    players: Vec<Player>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Camera {
    #[serde(default)]
    pub fov: Option<f32>,
    #[serde(default)]
    pub height: Option<f32>,
    #[serde(default)]
    pub angle: Option<f32>,
    #[serde(default)]
    pub distance: Option<f32>,
    #[serde(default)]
    pub stiffness: Option<f32>,
    #[serde(default, rename = "swivelSpeed")]
    pub swivel_speed: Option<f32>,
    #[serde(default, rename = "transitionSpeed")]
    pub transition_speed: Option<f32>,
    #[serde(default, rename = "ballCamera")]
    pub ball_camera: Option<String>,
    #[serde(default, rename = "cameraShake")]
    pub camera_shake: Option<bool>,
}

#[derive(Debug, Deserialize, Clone)]
struct Section<T> {
    values: T,
    #[serde(default)]
    date: Option<String>,
    #[serde(default)]
    source: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Deadzone {
    #[serde(default)]
    pub shape: Option<String>,
    #[serde(default)]
    pub deadzone: Option<f32>,
    #[serde(default, rename = "dodgeDeadzone")]
    pub dodge_deadzone: Option<f32>,
    #[serde(default, rename = "steeringSensitivity")]
    pub steering_sensitivity: Option<f32>,
    #[serde(default, rename = "aerialSensitivity")]
    pub aerial_sensitivity: Option<f32>,
}

#[derive(Debug, Deserialize)]
struct PageInfo {
    title: String,
    #[serde(rename = "revisionId")]
    revision_id: Option<u64>,
    #[serde(rename = "revisionTimestamp")]
    revision_timestamp: Option<String>,
    #[serde(rename = "retrievedAt")]
    retrieved_at: Option<String>,
    url: String,
}

#[derive(Debug, Deserialize)]
struct Player {
    id: String,
    #[serde(default)]
    team: Option<String>,
    page: PageInfo,
    camera: Section<Camera>,
    #[serde(default)]
    deadzone: Option<Section<Deadzone>>,
    #[serde(default)]
    controls: Option<Section<std::collections::BTreeMap<String, serde_json::Value>>>,
}

fn catalog() -> Result<&'static Vec<Player>, String> {
    static C: OnceLock<Result<Vec<Player>, String>> = OnceLock::new();
    C.get_or_init(|| {
        serde_json::from_str::<File>(DATA)
            .map(|mut f| {
                f.players
                    .sort_by_cached_key(|p| (p.id.to_lowercase(), p.id.clone()));
                f.players
            })
            .map_err(|e| format!("the pro catalog is damaged: {e}"))
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// "playstation" | "xbox" | "keyboard", or `None` when the data does not say.
fn input_of(p: &Player) -> Option<&'static str> {
    let device = p.controls.as_ref()?.values.get("device")?.as_str()?;
    match device {
        "playstation" | "ds4" => Some("playstation"),
        "xbox" => Some("xbox"),
        "kbm" => Some("keyboard"),
        _ => None,
    }
}

fn has_deadzone(p: &Player) -> bool {
    p.deadzone
        .as_ref()
        .is_some_and(|d| d.values.deadzone.is_some())
}

#[derive(Debug, Serialize)]
pub struct ProRow {
    pub id: String,
    /// Unique per player (the wiki page title): several players share a nickname.
    pub key: String,
    pub team: Option<String>,
    pub input: Option<&'static str>,
    pub camera: Camera2,
    pub camera_date: Option<String>,
}

/// The camera values the list shows (and the copy uses).
#[derive(Debug, Serialize, Clone, Copy, PartialEq, Default)]
pub struct Camera2 {
    pub fov: Option<f32>,
    pub distance: Option<f32>,
    pub height: Option<f32>,
    pub angle: Option<f32>,
    pub stiffness: Option<f32>,
    pub swivel_speed: Option<f32>,
    pub transition_speed: Option<f32>,
}

fn camera2(c: &Camera) -> Camera2 {
    Camera2 {
        fov: c.fov,
        distance: c.distance,
        height: c.height,
        angle: c.angle,
        stiffness: c.stiffness,
        swivel_speed: c.swivel_speed,
        transition_speed: c.transition_speed,
    }
}

#[derive(Debug, Serialize)]
pub struct ProPage {
    /// Players in the whole catalog.
    pub all: usize,
    /// Players that match the filters.
    pub total: usize,
    pub rows: Vec<ProRow>,
}

pub const MAX_PAGE: usize = 100;

/// One page of the catalog, by name. `input`: "controller" or "keyboard" (anything else: all).
pub fn list(
    query: &str,
    input: Option<&str>,
    only_deadzone: bool,
    offset: usize,
    limit: usize,
) -> Result<ProPage, String> {
    let all = catalog()?;
    let q: String = query
        .trim()
        .chars()
        .take(60)
        .collect::<String>()
        .to_lowercase();
    let limit = limit.clamp(1, MAX_PAGE);
    let hits = all.iter().filter(|p| {
        let kind = input_of(p);
        (q.is_empty()
            || p.id.to_lowercase().contains(&q)
            || p.team
                .as_deref()
                .is_some_and(|t| t.to_lowercase().contains(&q)))
            && match input {
                Some("controller") => matches!(kind, Some("playstation" | "xbox")),
                Some("keyboard") => kind == Some("keyboard"),
                _ => true,
            }
            && (!only_deadzone || has_deadzone(p))
    });
    let total = hits.clone().count();
    let rows = hits
        .skip(offset)
        .take(limit)
        .map(|p| ProRow {
            id: p.id.clone(),
            key: p.page.title.clone(),
            team: p.team.clone(),
            input: input_of(p),
            camera: camera2(&p.camera.values),
            camera_date: p.camera.date.clone(),
        })
        .collect();
    Ok(ProPage {
        all: all.len(),
        total,
        rows,
    })
}

#[derive(Debug, Serialize)]
pub struct Button {
    pub action: String,
    pub key: String,
}

#[derive(Debug, Serialize)]
pub struct ProPlayer {
    pub id: String,
    pub team: Option<String>,
    pub input: Option<&'static str>,
    pub page_title: String,
    pub page_revision: Option<u64>,
    pub page_edited: Option<String>,
    pub read_at: Option<String>,
    pub camera: Camera2,
    pub ball_camera: Option<String>,
    pub camera_shake: Option<bool>,
    pub camera_date: Option<String>,
    pub camera_has_source: bool,
    pub deadzone: Option<DeadzoneView>,
    pub deadzone_date: Option<String>,
    pub deadzone_has_source: bool,
    pub buttons: Vec<Button>,
    pub buttons_has_source: bool,
}

#[derive(Debug, Serialize)]
pub struct DeadzoneView {
    pub shape: Option<String>,
    pub deadzone: Option<f32>,
    pub dodge_deadzone: Option<f32>,
    pub steering_sensitivity: Option<f32>,
    pub aerial_sensitivity: Option<f32>,
}

const ACTIONS: [(&str, &str); 10] = [
    ("throttle", "Throttle"),
    ("reverse", "Reverse"),
    ("boost", "Boost"),
    ("jump", "Jump"),
    ("powerslide", "Powerslide"),
    ("airRoll", "Air roll"),
    ("airRollLeft", "Air roll left"),
    ("airRollRight", "Air roll right"),
    ("ballCamera", "Ball camera"),
    ("device", ""),
];

/// By the wiki page title first (unique), then by nickname (the first player with it).
fn find(id: &str) -> Result<&'static Player, String> {
    let all = catalog()?;
    all.iter()
        .find(|p| p.page.title == id)
        .or_else(|| all.iter().find(|p| p.id == id))
        .ok_or_else(|| "this player is not in the catalog".to_string())
}

pub fn player(id: &str) -> Result<ProPlayer, String> {
    let p = find(id)?;
    let buttons = p
        .controls
        .as_ref()
        .map(|c| {
            ACTIONS
                .iter()
                .filter(|(_, label)| !label.is_empty())
                .filter_map(|(key, label)| {
                    let v = c.values.get(*key)?.as_str()?;
                    Some(Button {
                        action: (*label).into(),
                        key: v.chars().take(40).collect(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(ProPlayer {
        id: p.id.clone(),
        team: p.team.clone(),
        input: input_of(p),
        page_title: p.page.title.clone(),
        page_revision: p.page.revision_id,
        page_edited: p.page.revision_timestamp.clone(),
        read_at: p.page.retrieved_at.clone(),
        camera: camera2(&p.camera.values),
        ball_camera: p.camera.values.ball_camera.clone(),
        camera_shake: p.camera.values.camera_shake,
        camera_date: p.camera.date.clone(),
        camera_has_source: link_of(p.camera.source.as_deref()).is_some(),
        deadzone: p.deadzone.as_ref().map(|d| DeadzoneView {
            shape: d.values.shape.clone(),
            deadzone: d.values.deadzone,
            dodge_deadzone: d.values.dodge_deadzone,
            steering_sensitivity: d.values.steering_sensitivity,
            aerial_sensitivity: d.values.aerial_sensitivity,
        }),
        deadzone_date: p.deadzone.as_ref().and_then(|d| d.date.clone()),
        deadzone_has_source: p
            .deadzone
            .as_ref()
            .is_some_and(|d| link_of(d.source.as_deref()).is_some()),
        buttons,
        buttons_has_source: p
            .controls
            .as_ref()
            .is_some_and(|c| link_of(c.source.as_deref()).is_some()),
    })
}

/// A link is only ever opened when it is a plain https address.
fn link_of(s: Option<&str>) -> Option<&str> {
    let s = s?;
    let ok = s.len() <= 400
        && s.starts_with("https://")
        && s.is_ascii()
        && !s
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "\"'<>^`|\\{}".contains(c));
    ok.then_some(s)
}

/// The host of an https address, lower case. `None` when the address has user info or a port
/// (`liquipedia.net@evil.example` must never read as Liquipedia) or an odd host.
fn host_of(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    let ok = !host.is_empty()
        && host.len() <= 253
        && host.contains('.')
        && !host.starts_with(['.', '-'])
        && !host.ends_with(['.', '-'])
        && !host.contains("..")
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    ok.then(|| host.to_ascii_lowercase())
}

/// Only Liquipedia itself opens without asking: its pages are the source of this catalog.
fn is_liquipedia(host: &str) -> bool {
    host == "liquipedia.net"
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LinkInfo {
    pub domain: String,
    /// `true` for Liquipedia: opens at once. Any other site needs the player's confirmation.
    pub direct: bool,
}

fn resolve(id: &str, which: &str) -> Result<(String, String), String> {
    let p = find(id)?;
    let url = match which {
        "page" => Some(p.page.url.as_str()),
        "camera" => p.camera.source.as_deref(),
        "deadzone" => p.deadzone.as_ref().and_then(|d| d.source.as_deref()),
        "controls" => p.controls.as_ref().and_then(|c| c.source.as_deref()),
        _ => None,
    };
    let url = link_of(url).ok_or_else(|| "no link for this".to_string())?;
    let host = host_of(url).ok_or_else(|| "no link for this".to_string())?;
    // The player page is always on Liquipedia; anything else there is damaged data.
    if which == "page"
        && (!is_liquipedia(&host) || !url.starts_with("https://liquipedia.net/rocketleague/"))
    {
        return Err("no link for this".into());
    }
    Ok((url.to_string(), host))
}

/// Where a link goes, so the screen can ask first when it is not Liquipedia.
pub fn link_info(id: &str, which: &str) -> Result<LinkInfo, String> {
    let (_, host) = resolve(id, which)?;
    Ok(LinkInfo {
        direct: is_liquipedia(&host),
        domain: host,
    })
}

/// The address to open for a player: "page" (Liquipedia) or the source of a section. Source links
/// come from a wiki anyone can edit: anything but Liquipedia is refused unless `confirmed`.
pub fn link(id: &str, which: &str, confirmed: bool) -> Result<String, String> {
    let (url, host) = resolve(id, which)?;
    if !is_liquipedia(&host) && !confirmed {
        return Err(format!("{host} needs your confirmation first"));
    }
    Ok(url)
}

/// The camera values of a player, as (field path, value) for the fields it lists.
pub fn camera_edits(id: &str) -> Result<Vec<(&'static str, f32)>, String> {
    let c = camera2(&find(id)?.camera.values);
    let list = [
        ("/Camera/FOV", c.fov),
        ("/Camera/Distance", c.distance),
        ("/Camera/Height", c.height),
        ("/Camera/Pitch", c.angle),
        ("/Camera/Stiffness", c.stiffness),
        ("/Camera/SwivelSpeed", c.swivel_speed),
        ("/Camera/TransitionSpeed", c.transition_speed),
    ];
    let v: Vec<_> = list
        .into_iter()
        .filter_map(|(p, v)| Some((p, v?)))
        .collect();
    if v.is_empty() {
        Err("this player has no camera values".into())
    } else {
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundled_catalog_loads_and_is_sorted() {
        let p = list("", None, false, 0, 100).unwrap();
        assert_eq!(p.all, 3040);
        assert_eq!(p.total, 3040);
        assert_eq!(p.rows.len(), 100);
        let ids: Vec<_> = p.rows.iter().map(|r| r.id.to_lowercase()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
    }

    #[test]
    fn filters_and_paging_work() {
        let all = list("", None, false, 0, 1).unwrap().total;
        let pad = list("", Some("controller"), false, 0, 1).unwrap().total;
        let kb = list("", Some("keyboard"), false, 0, 1).unwrap().total;
        assert!(pad > 1000 && kb > 50 && pad + kb < all);
        let dz = list("", None, true, 0, 1).unwrap().total;
        assert!(dz > 1000 && dz < all);
        // Search finds by name or team, ignoring case; no match is an empty page, not an error.
        let hit = list("LIMBO", None, false, 0, 10).unwrap();
        assert!(hit.rows.iter().any(|r| r.id == ".limbo"));
        assert_eq!(
            list("zzzz no such", None, false, 0, 10).unwrap().rows.len(),
            0
        );
        // Offsets past the end and absurd limits are harmless.
        assert!(
            list("", None, false, 1_000_000, 10)
                .unwrap()
                .rows
                .is_empty()
        );
        assert_eq!(
            list("", None, false, 0, usize::MAX).unwrap().rows.len(),
            MAX_PAGE
        );
        assert_eq!(list("", None, false, 0, 0).unwrap().rows.len(), 1);
        // A huge query is cut, not an error or a slowdown.
        assert!(list(&"a".repeat(100_000), None, false, 0, 10).is_ok());
    }

    #[test]
    fn a_player_has_camera_deadzone_buttons_and_sources() {
        let p = player(".limbo").unwrap();
        assert_eq!(p.input, Some("playstation"));
        assert_eq!(p.camera.fov, Some(110.0));
        assert!(p.deadzone.is_some() && p.camera_has_source);
        assert!(
            p.buttons
                .iter()
                .any(|b| b.action == "Boost" && b.key == "r1")
        );
        assert!(player("no such player").is_err());
        // Players without controls have no buttons and no input.
        assert!(
            list("", None, false, 0, 100)
                .unwrap()
                .rows
                .iter()
                .any(|r| r.input.is_none())
        );
    }

    #[test]
    fn links_are_https_only_and_come_from_the_data() {
        assert!(
            link(".limbo", "page", false)
                .unwrap()
                .starts_with("https://liquipedia.net/rocketleague/")
        );
        assert!(link(".limbo", "nope", true).is_err());
        assert!(link("no such player", "page", true).is_err());
        assert!(link_of(Some("http://x.example/")).is_none());
        assert!(link_of(Some("https://x.example/a b")).is_none());
        assert!(link_of(Some("https://x.example/\"&calc")).is_none());
        assert!(link_of(Some("file:///C:/Windows")).is_none());
        assert!(link_of(Some("Liquipedia inside source")).is_none());
        for p in catalog().unwrap() {
            for w in ["page", "camera", "deadzone", "controls"] {
                if let Ok(u) = link(&p.id, w, true) {
                    assert!(u.starts_with("https://") && !u.contains(' '), "{u}");
                }
            }
        }
    }

    #[test]
    fn only_liquipedia_opens_without_asking() {
        // The player page is Liquipedia: direct.
        let info = link_info(".limbo", "page").unwrap();
        assert_eq!(
            info,
            LinkInfo {
                domain: "liquipedia.net".into(),
                direct: true
            }
        );
        // A replay source is another site: it shows its domain and is refused until confirmed.
        let info = link_info(".limbo", "camera").unwrap();
        assert!(!info.direct, "{info:?}");
        assert!(!info.domain.contains('/') && !info.domain.is_empty());
        let refused = link(".limbo", "camera", false).unwrap_err();
        assert!(refused.contains(&info.domain), "{refused}");
        assert!(
            link(".limbo", "camera", true)
                .unwrap()
                .starts_with("https://")
        );
        // Across the whole catalog: unconfirmed links open only when their host is exactly Liquipedia.
        for p in catalog().unwrap() {
            for w in ["page", "camera", "deadzone", "controls"] {
                if let Ok(i) = link_info(&p.id, w) {
                    assert_eq!(
                        link(&p.id, w, false).is_ok(),
                        i.domain == "liquipedia.net",
                        "{} {w}",
                        p.id
                    );
                }
            }
        }
    }

    #[test]
    fn look_alike_hosts_are_never_liquipedia() {
        for (url, host) in [
            (
                "https://liquipedia.net/rocketleague/X",
                Some("liquipedia.net"),
            ),
            ("https://LIQUIPEDIA.NET/x", Some("liquipedia.net")),
            (
                "https://liquipedia.net.evil.example/x",
                Some("liquipedia.net.evil.example"),
            ),
            ("https://evil.example/liquipedia.net", Some("evil.example")),
            ("https://evil.example?liquipedia.net", Some("evil.example")),
            ("https://evil.example#liquipedia.net", Some("evil.example")),
            ("https://notliquipedia.net/x", Some("notliquipedia.net")),
            ("https://www.liquipedia.net/x", Some("www.liquipedia.net")),
            ("https://liquipedia.net@evil.example/x", None),
            ("https://liquipedia.net:443@evil.example/x", None),
            ("https://liquipedia.net:8080/x", None),
            ("https://liquipedia.net\\@evil.example/x", None),
            ("https://[::1]/x", None),
            ("https://localhost/x", None),
            ("https://127.0.0.1/x", Some("127.0.0.1")),
            ("https://-evil.example/x", None),
            ("https://evil..example/x", None),
            ("https:///x", None),
            ("http://liquipedia.net/x", None),
        ] {
            assert_eq!(host_of(url).as_deref(), host, "{url}");
            if let Some(h) = host {
                assert_eq!(is_liquipedia(h), h == "liquipedia.net", "{url}");
            }
        }
    }

    #[test]
    fn camera_edits_only_list_what_the_player_has() {
        let full = camera_edits(".limbo").unwrap();
        assert_eq!(full.len(), 7);
        let partial = catalog()
            .unwrap()
            .iter()
            .find(|p| p.camera.values.stiffness.is_none())
            .unwrap();
        assert!(camera_edits(&partial.id).unwrap().len() < 7);
    }

    #[test]
    fn players_sharing_a_nickname_are_told_apart() {
        let all = catalog().unwrap();
        let mut keys: Vec<&str> = all.iter().map(|p| p.page.title.as_str()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), all.len(), "page titles must be unique");
        for p in all.iter().filter(|p| p.id == "Ghost") {
            assert_eq!(find(&p.page.title).unwrap().page.title, p.page.title);
        }
    }
}
