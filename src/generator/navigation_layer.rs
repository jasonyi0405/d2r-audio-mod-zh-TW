//! What a navigation package was made from, and what of it belongs in a Mod.
//!
//! A package carries whole game files. It fits any distribution whose own
//! copies are the ones it was based on, so those are compared instead of build
//! numbers. Its scene files come from the China client, where some scenery
//! differs: only the navigation's own entries are taken from them.
use super::{decode_excel_text, parse_json_value, write_file, AudioModCompatibility};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::io;
use std::path::{Path, PathBuf};

/// The game files that D2RNav 4.2.0 to 4.3.1 were based on. Update them here
/// once a package for a newer game has been compared with that game.
const ORIGINALS: [(&str, &str); 8] = [
    (
        "data/hd/shaders/cs_light_bin_c.bin",
        "af43467c729c6e0bb7910c9fe5c8c3df204b75c999da63f1e9c69b270a64d23c",
    ),
    (
        "data/hd/shaders/cs_light_grid_c.bin",
        "d7b96173f730a6ff947e552c434fd7bfe4316f2972d2132a97b11624cc241847",
    ),
    (
        "data/hd/shaders/ps_global_attenuation_p.bin",
        "a0cf2b3c63e45b569d4335fabe41c065908e56b5d298091c37221aba3aec4fb7",
    ),
    (
        "data/hd/shaders/ps_ui_p.bin",
        "4d851dfe052b22a7d09cee21d8a6b63ef3d376ed6f768d39d704abc710528b36",
    ),
    (
        "data/hd/shaders/vs_ui_v.bin",
        "a80b36ccf51c5ca6ba0bcc9c3aafe8d8e1fe70fdcdd715f990c0ee74a772af4d",
    ),
    (
        "data/global/tiles/act2/town/ground.dt1",
        "aca013485a2e09a687d16bdf3959849ee7958dc15da278412c3f2ffd69634fa6",
    ),
    (
        "data/global/tiles/act3/docktown/ruinflr.dt1",
        "649b9f41238108985650683073c21cea0b499397ee231c3ae31919de51ae49db",
    ),
    (
        "data/global/tiles/act4/mesa/floor.dt1",
        "a93e65f2288cc58a607f97c3507232c817068dc498bd58dc4520c8a82817ad01",
    ),
];

// Tests bring their own game files, so they bring their digests too.
#[cfg(test)]
thread_local! {
    pub(super) static SAMPLE: std::cell::RefCell<Vec<(&'static str, String)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn originals() -> Vec<(&'static str, String)> {
    #[cfg(test)]
    if let Some(sample) = SAMPLE.with_borrow(|sample| (!sample.is_empty()).then(|| sample.clone()))
    {
        return sample;
    }
    ORIGINALS
        .iter()
        .map(|(rel, digest)| (*rel, digest.to_string()))
        .collect()
}

pub(super) fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Columns of existing rows that a package may change, by table.
fn may_change(table: &str, column: &str) -> bool {
    let column = column.to_ascii_lowercase();
    match table {
        "monstats.txt" => {
            let numbered = |prefix: &str, suffix: &str| {
                column
                    .strip_prefix(prefix)
                    .and_then(|rest| rest.strip_suffix(suffix))
                    .is_some_and(|number| matches!(number.as_bytes(), [b'1'..=b'8']))
            };
            column == "monstatsex"
                || numbered("skill", "")
                || numbered("sk", "mode")
                || numbered("sk", "lvl")
        }
        "monstats2.txt" => matches!(column.as_str(), "light" | "light-r" | "light-g" | "light-b"),
        _ => false,
    }
}

pub(super) const VERSION_FILE: &str = "data/global/dataversionbuild.txt";
const TABLES: &str = "data/global/excel/";
const SCENES: &str = "data/hd/env/preset/";
const SHADERS: &str = "data/hd/shaders/";

/// Files that are merged here instead of by `composition::overlay`.
/// The unit icons in the Map and MapWalk packages are the game's own. Copying
/// them would only replace the Mod's.
pub(super) fn is_handled_here(rel: &str) -> bool {
    is_scene(rel) || rel.eq_ignore_ascii_case(VERSION_FILE) || is_unit_icon(rel)
}

fn is_unit_icon(rel: &str) -> bool {
    UNIT_ICONS
        .iter()
        .any(|(name, _)| rel.eq_ignore_ascii_case(&format!("{AUTOMAP}/{name}")))
}

fn is_scene(rel: &str) -> bool {
    let rel = rel.to_ascii_lowercase();
    rel.starts_with(SCENES) && rel.ends_with(".json")
}

/// Reads one of the game's own files by its path in a Mod.
pub(super) type ReadGame<'a> = &'a dyn Fn(&str) -> io::Result<Vec<u8>>;

/// The game's own file, or nothing where the game has none.
fn find_original(game: ReadGame, rel: &str) -> Result<Option<Vec<u8>>, String> {
    match game(rel) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "读不到游戏原版的 {}，无法确认导航包能不能用，已停止加工：{}",
            short(rel),
            error.kind()
        )),
    }
}

fn original(game: ReadGame, rel: &str) -> Result<Vec<u8>, String> {
    find_original(game, rel)?.ok_or_else(|| {
        format!(
            "游戏里找不到原版的 {}，无法确认导航包能不能用，已停止加工",
            short(rel)
        )
    })
}

fn original_scene(game: ReadGame, rel: &str) -> Result<Vec<u8>, String> {
    find_original(game, rel)?.ok_or_else(|| {
        format!(
            "游戏原版没有场景文件 {}，这个导航包可能不适合目前的游戏，已停止加工",
            short(rel)
        )
    })
}

/// Shaders and tiles by name; tables and scenes keep their folder.
fn short(rel: &str) -> &str {
    let lower = rel.to_ascii_lowercase();
    if lower.starts_with(TABLES) || lower.starts_with(SCENES) {
        let start = if lower.starts_with(TABLES) {
            "data/global/".len()
        } else {
            SCENES.len()
        };
        &rel[start..]
    } else {
        rel.rsplit('/').next().unwrap_or(rel)
    }
}

/// Every file of a package as `data/...` with forward slashes, in order.
pub(super) fn files(package: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut found = Vec::new();
    let mut todo = vec![package.join("data")];
    while let Some(directory) = todo.pop() {
        let entries = std::fs::read_dir(&directory).map_err(|error| error.to_string())?;
        for entry in entries {
            let entry = entry.map_err(|error| error.to_string())?;
            let kind = entry.file_type().map_err(|error| error.to_string())?;
            let path = entry.path();
            if kind.is_symlink() {
                return Err("资源目录含链接".into());
            }
            if kind.is_dir() {
                todo.push(path);
                continue;
            }
            let rel = path
                .strip_prefix(package)
                .map_err(|error| error.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            found.push((rel, path));
        }
    }
    found.sort();
    Ok(found)
}

/// Stops unless the game's own files are the ones this package was made from.
/// Nothing is written before this has passed.
pub(super) fn check(game: ReadGame, package: &Path) -> Result<(), String> {
    let originals = originals();
    for (rel, expected) in &originals {
        if digest(&original(game, rel)?) != *expected {
            return Err(format!(
                "游戏原版的 {} 和这个导航包依据的不同，可能是游戏更新了，请等导航包更新",
                short(rel)
            ));
        }
    }
    for (rel, path) in files(package)? {
        let lower = rel.to_ascii_lowercase();
        let read = || {
            std::fs::read(&path)
                .map_err(|error| format!("读取导航包的 {} 失败：{}", short(&rel), error.kind()))
        };
        if lower.starts_with(TABLES) && lower.ends_with(".txt") {
            check_table(&rel, &original(game, &rel)?, &read()?)?;
        } else if is_scene(&rel) {
            scene_value(&rel, &original_scene(game, &rel)?)?;
            Own::of(&rel, &scene_value(&rel, &read()?)?)?;
        } else if (lower.starts_with(SHADERS) || lower.ends_with(".dt1"))
            && !originals.iter().any(|(known, _)| *known == lower)
        {
            // Something only the navigation uses is fine; another game file is not.
            if find_original(game, &rel)?.is_some() {
                return Err(format!(
                    "导航包替换了还没有核对过的游戏文件 {}，已停止加工",
                    short(&rel)
                ));
            }
        }
    }
    Ok(())
}

/// The package's table must be the game's, with new rows at the end and only
/// the monsters' skill and light columns changed.
fn check_table(rel: &str, game: &[u8], package: &[u8]) -> Result<(), String> {
    fn rows(text: &str) -> Vec<Vec<&str>> {
        text.trim_start_matches('\u{feff}')
            .lines()
            .map(|line| line.trim_end_matches('\r'))
            .filter(|line| !line.is_empty())
            .map(|line| line.split('\t').collect())
            .collect()
    }
    fn list(names: &[String]) -> String {
        const SHOWN: usize = 6;
        let mut text = names
            .iter()
            .take(SHOWN)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        if names.len() > SHOWN {
            text.push_str(", ...");
        }
        text
    }
    let table = short(rel);
    let name = rel.rsplit('/').next().unwrap_or(rel).to_ascii_lowercase();
    let decode = |bytes| {
        decode_excel_text(bytes).map_err(|_| format!("看不懂数据表 {table} 的编码，已停止加工"))
    };
    let (game, package) = (decode(game)?, decode(package)?);
    let (game, package) = (rows(&game), rows(&package));
    let headers = game.first().cloned().unwrap_or_default();
    let given = package.first().cloned().unwrap_or_default();
    if headers != given {
        let changed = (0..headers.len().max(given.len()))
            .filter(|index| headers.get(*index) != given.get(*index))
            .map(|index| {
                let name = headers.get(index).or(given.get(index));
                name.copied().unwrap_or_default().to_string()
            })
            .collect::<Vec<_>>();
        return Err(format!(
            "游戏原版的 {table} 和这个导航包依据的字段不同（{}），可能是游戏更新了，请等导航包更新",
            list(&changed)
        ));
    }
    if package.len() < game.len() {
        return Err(format!(
            "这个导航包的 {table} 少了游戏原版的 {} 条数据，可能是游戏更新了，请等导航包更新",
            game.len() - package.len()
        ));
    }
    let mut changed: Vec<String> = Vec::new();
    for (before, after) in game.iter().zip(&package).skip(1) {
        if before == after {
            continue;
        }
        for index in 0..before.len().max(after.len()) {
            let cell = |row: &[&str]| row.get(index).copied().unwrap_or("").to_string();
            if cell(before) == cell(after) {
                continue;
            }
            let column = headers
                .get(index)
                .map_or_else(|| format!("#{}", index + 1), |column| column.to_string());
            if !may_change(&name, &column) && !changed.contains(&column) {
                changed.push(column);
            }
        }
    }
    if !changed.is_empty() {
        return Err(format!(
            "游戏原版的 {table} 和这个导航包依据的内容不同（{}），可能是游戏更新了，请等导航包更新",
            list(&changed)
        ));
    }
    Ok(())
}

fn scene_value(rel: &str, bytes: &[u8]) -> Result<Value, String> {
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|text| parse_json_value(text).ok())
        .filter(Value::is_object)
        .ok_or_else(|| format!("场景文件 {} 的内容不是有效的 JSON，已停止加工", short(rel)))
}

const MARK: &str = "wayfinder";

fn is_own_name(name: &str) -> bool {
    name.to_ascii_lowercase().starts_with(MARK)
}

fn name_of(item: &Value) -> Option<&str> {
    item.get("name").and_then(Value::as_str)
}

/// Asset lists hold `{"path": ...}` entries.
fn path_of(item: &Value) -> Option<&str> {
    item.as_str()
        .or_else(|| item.get("path").and_then(Value::as_str))
}

fn mentions_navigation(value: &Value) -> bool {
    let marked = |text: &str| text.to_ascii_lowercase().contains(MARK);
    match value {
        Value::String(text) => marked(text),
        Value::Array(items) => items.iter().any(mentions_navigation),
        Value::Object(fields) => fields
            .iter()
            .any(|(key, value)| marked(key) || mentions_navigation(value)),
        _ => false,
    }
}

/// The navigation's own entries of one package scene, taken out of `rest`.
struct Own {
    entities: Vec<Value>,
    tiles: Value,
    assets: Vec<Value>,
    /// Navigation is mentioned elsewhere too, which is not added to the Mod.
    leftover: bool,
}

impl Own {
    fn of(rel: &str, package: &Value) -> Result<Self, String> {
        let mut rest = package.clone();
        let mut take = |pointer: &str, own: fn(&Value) -> bool| {
            let Some(items) = rest.pointer_mut(pointer).and_then(Value::as_array_mut) else {
                return Vec::new();
            };
            let (taken, kept) = std::mem::take(items).into_iter().partition(own);
            *items = kept;
            taken
        };
        let entities = take("/entities", |item| name_of(item).is_some_and(is_own_name));
        let assets = take("/dependencies/json", |item| {
            path_of(item).is_some_and(|path| path.to_ascii_lowercase().contains(MARK))
        });
        let tiles = rest
            .get_mut("specialTiles")
            .map_or(Value::Null, take_own_tiles);
        if tiles.is_null() && rest.get("specialTiles").is_some_and(mentions_navigation) {
            return Err(format!("看不懂导航包的场景文件 {}，已停止加工", short(rel)));
        }
        Ok(Self {
            entities,
            tiles,
            assets,
            leftover: mentions_navigation(&rest),
        })
    }
}

/// Moves the navigation's tiles out, together with the categories they are in.
fn take_own_tiles(tiles: &mut Value) -> Value {
    match tiles {
        Value::Array(items) => {
            let (taken, kept): (Vec<_>, Vec<_>) = std::mem::take(items)
                .into_iter()
                .partition(|item| name_of(item).is_some_and(is_own_name));
            *items = kept;
            if taken.is_empty() {
                Value::Null
            } else {
                Value::Array(taken)
            }
        }
        Value::Object(fields) => {
            let mut taken = Map::new();
            for key in fields.keys().cloned().collect::<Vec<_>>() {
                if is_own_name(&key) {
                    taken.extend(fields.remove(&key).map(|value| (key, value)));
                    continue;
                }
                let own = fields.get_mut(&key).map_or(Value::Null, take_own_tiles);
                if !own.is_null() {
                    taken.insert(key, own);
                }
            }
            if taken.is_empty() {
                Value::Null
            } else {
                Value::Object(taken)
            }
        }
        _ => Value::Null,
    }
}

fn is_blank(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Array(items) => items.is_empty(),
        Value::Object(fields) => fields.is_empty(),
        _ => false,
    }
}

/// Appends entries, replacing those of the same name that are already there.
fn replace_named(
    list: &mut Value,
    own: Vec<Value>,
    name: fn(&Value) -> Option<&str>,
) -> Result<(), ()> {
    if own.is_empty() {
        return Ok(());
    }
    if is_blank(list) {
        *list = Value::Array(Vec::new());
    }
    let list = list.as_array_mut().ok_or(())?;
    list.retain(|item| {
        name(item).is_none_or(|existing| !own.iter().any(|added| name(added) == Some(existing)))
    });
    list.extend(own);
    Ok(())
}

fn add_tiles(target: &mut Value, own: Value) -> Result<(), ()> {
    match own {
        Value::Array(items) => replace_named(target, items, name_of),
        Value::Object(fields) => {
            if is_blank(target) {
                *target = Value::Object(Map::new());
            }
            let target = target.as_object_mut().ok_or(())?;
            for (key, value) in fields {
                match target.get_mut(&key) {
                    Some(existing) if !is_own_name(&key) => add_tiles(existing, value)?,
                    _ => {
                        target.insert(key, value);
                    }
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

struct Scene {
    /// Nothing when the Mod's file already has all of it.
    bytes: Option<Vec<u8>>,
    /// The Mod blanks this scene; it stays blank apart from the navigation.
    blanked: bool,
    leftover: bool,
}

/// Adds the package's scenes to the staged copy and notes what the user should
/// know about them.
pub(super) fn merge_scenes(
    game: ReadGame,
    package: &Path,
    mpq: &Path,
    owner: &str,
    log: &mut Vec<AudioModCompatibility>,
) -> Result<(), String> {
    let mut blanked = Vec::new();
    let mut leftover = Vec::new();
    for (rel, path) in files(package)? {
        if !is_scene(&rel) {
            continue;
        }
        let read = |path: &Path| std::fs::read(path).map_err(|error| error.to_string());
        let incoming = read(&path)?;
        let target = mpq.join(&rel);
        let local = target.is_file().then(|| read(&target)).transpose()?;
        let merged = scene(
            &rel,
            &original_scene(game, &rel)?,
            local.as_deref(),
            &incoming,
        )?;
        if merged.blanked {
            blanked.push(short(&rel).to_string());
        }
        if merged.leftover {
            leftover.push(short(&rel).to_string());
        }
        let Some(bytes) = merged.bytes else {
            continue;
        };
        write_file(&target, &bytes)?;
        if local.is_some() {
            log.push(AudioModCompatibility {
                target: rel,
                action: "merge_resource".into(),
                detail: owner.into(),
            });
        }
    }
    let mut note = |files: Vec<String>, action: &str, text: &str| {
        if !files.is_empty() {
            log.push(note(
                action,
                &files.join(", "),
                format!("{text}{}", files.join(", ")),
            ));
        }
    };
    note(
        blanked,
        "scenes_kept_blank",
        "原 Mod 清空的场景维持清空，只加入导航：",
    );
    note(
        leftover,
        "scenes_not_fully_added",
        "导航包的场景文件里还有没加进去的导航内容，导航可能不完整：",
    );
    Ok(())
}

/// Entries with this prefix are shown to the user together with the result.
const NOTE: &str = "navigation_note_";

fn note(action: &str, target: &str, detail: String) -> AudioModCompatibility {
    AudioModCompatibility {
        target: target.into(),
        action: format!("{NOTE}{action}"),
        detail,
    }
}

pub(super) fn icons_restored_note() -> AudioModCompatibility {
    note(
        "unit_icons",
        "data/hd/global/ui/automap",
        "小地图单位图标已换回原版".into(),
    )
}

/// Adds the navigation of one package scene to the Mod's own file, or to the
/// game's where the Mod has none.
fn scene(rel: &str, game: &[u8], local: Option<&[u8]>, package: &[u8]) -> Result<Scene, String> {
    let incoming = scene_value(rel, package)?;
    let own = Own::of(rel, &incoming)?;
    let blanked = local.is_some_and(|bytes| {
        bytes
            .strip_prefix(b"\xef\xbb\xbf")
            .unwrap_or(bytes)
            .trim_ascii()
            .is_empty()
    });
    let before = match local {
        Some(_) if blanked => {
            let game = scene_value(rel, game)?;
            let mut empty = Map::new();
            for key in ["type", "name", "biomeFilename", "perTileBiomeOverrides"] {
                if let Some(value) = game.get(key) {
                    empty.insert(key.into(), value.clone());
                }
            }
            Value::Object(empty)
        }
        Some(bytes) => scene_value(rel, bytes)?,
        None => scene_value(rel, game)?,
    };
    let mut merged = before.clone();
    let leftover = own.leftover;
    add(&mut merged, own)
        .map_err(|()| format!("看不懂 Mod 的场景文件 {}，已停止加工", short(rel)))?;
    let bytes = if merged == before && local.is_some() && !blanked {
        None
    } else if merged == incoming {
        Some(package.to_vec())
    } else {
        Some(serde_json::to_vec_pretty(&merged).map_err(|error| error.to_string())?)
    };
    Ok(Scene {
        bytes,
        blanked,
        leftover,
    })
}

fn add(scene: &mut Value, own: Own) -> Result<(), ()> {
    let fields = scene.as_object_mut().ok_or(())?;
    let mut field =
        |name: &str, needed: bool, fill: &mut dyn FnMut(&mut Value) -> Result<(), ()>| {
            if needed {
                fill(fields.entry(name).or_insert(Value::Null))
            } else {
                Ok(())
            }
        };
    let Own {
        entities,
        tiles,
        assets,
        ..
    } = own;
    field("entities", !entities.is_empty(), &mut |list| {
        replace_named(list, entities.clone(), name_of)
    })?;
    field("specialTiles", !tiles.is_null(), &mut |target| {
        add_tiles(target, tiles.clone())
    })?;
    field("dependencies", !assets.is_empty(), &mut |target| {
        if is_blank(target) {
            *target = Value::Object(Map::new());
        }
        let kinds = target.as_object_mut().ok_or(())?;
        replace_named(
            kinds.entry("json").or_insert(Value::Null),
            assets.clone(),
            path_of,
        )
    })
}

const AUTOMAP: &str = "data/hd/global/ui/automap";
const UNIT_ICONS: [(&str, [u32; 4]); 2] = [
    // Sheet width and height, frame width, frames: the game's own sizes.
    ("units.sprite", [560, 36, 68, 8]),
    ("units.lowend.sprite", [288, 18, 34, 8]),
];

pub(super) fn unit_icons(mpq: &Path) -> [PathBuf; 2] {
    let folder = mpq.join(AUTOMAP);
    UNIT_ICONS.map(|(name, _)| folder.join(name))
}

/// D2RNav finds the units on the minimap by the size of the game's own icons.
/// A file that is missing leaves the game's own icon in place.
pub(super) fn unit_icons_fit(mpq: &Path) -> bool {
    unit_icons(mpq)
        .iter()
        .zip(UNIT_ICONS)
        .all(|(path, (_, expected))| match std::fs::read(path) {
            Ok(bytes) => sprite_size(&bytes) == Some(expected),
            Err(error) => error.kind() == io::ErrorKind::NotFound,
        })
}

fn sprite_size(bytes: &[u8]) -> Option<[u32; 4]> {
    let long = |at: usize| {
        bytes
            .get(at..at + 4)
            .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    };
    let frame = bytes
        .get(6..8)
        .map(|bytes| u32::from(u16::from_le_bytes([bytes[0], bytes[1]])))?;
    Some([long(8)?, long(12)?, frame, long(20)?])
}
