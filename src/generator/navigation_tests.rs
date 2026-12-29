//! Whole builds with navigation on a made-up game: no real game file is used.
use super::navigation_layer::{self as layer, digest, SAMPLE};
use super::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;

const SHADERS: [&str; 5] = [
    "data/hd/shaders/cs_light_bin_c.bin",
    "data/hd/shaders/cs_light_grid_c.bin",
    "data/hd/shaders/ps_global_attenuation_p.bin",
    "data/hd/shaders/ps_ui_p.bin",
    "data/hd/shaders/vs_ui_v.bin",
];
const TILES: [&str; 3] = [
    "data/global/tiles/act2/town/ground.dt1",
    "data/global/tiles/act3/docktown/ruinflr.dt1",
    "data/global/tiles/act4/mesa/floor.dt1",
];
const TOWN: &str = "data/hd/env/preset/act1/town/towne1.json";
const DOCK: &str = "data/hd/env/preset/act3/docktown/docktown3.json";
const MONSTERS: &str = "data/global/excel/monstats.txt";
const LIGHTS: &str = "data/global/excel/monstats2.txt";
const STATES: &str = "data/global/excel/states.txt";
const VERSION: &str = "data/global/dataversionbuild.txt";
const ICONS: [&str; 2] = [
    "data/hd/global/ui/automap/units.sprite",
    "data/hd/global/ui/automap/units.lowend.sprite",
];
const OVERLAY: &str = "data/global/ui/layouts/d2rnavoverlayhd.json";

type Files = BTreeMap<&'static str, Vec<u8>>;

fn text(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}

fn asset(path: &str) -> Value {
    json!({ "path": path })
}

fn game_scene(name: &str) -> Value {
    json!({
        "type": "Preset", "name": name, "biomeFilename": "biome.json",
        "perTileBiomeOverrides": [1, 2],
        "dependencies": {
            "json": [asset("data/hd/skull.json")],
            "models": [asset("data/hd/skull.model")]
        },
        "entities": [{"name": "skull_pile_01", "id": 7}, {"name": "fire", "id": 8}],
        "specialTiles": {"act1/town/fence.dt1": [{"name": "fence", "id": 1}]},
        "terrain": {"lod": 1}
    })
}

/// The same scene with the navigation added the way D2RNav does it.
fn with_navigation(mut scene: Value) -> Value {
    let add = |list: &mut Value, item: Value| list.as_array_mut().unwrap().push(item);
    add(
        &mut scene["entities"],
        json!({"name": "wayfinder_light", "id": 900, "version": 2}),
    );
    scene["specialTiles"]["act1/town/floor.dt1"] =
        json!([{"name": "wayfinder_a", "id": 1}, {"name": "wayfinder_b", "id": 2}]);
    add(
        &mut scene["dependencies"]["json"],
        asset("data/hd/env/wayfinder/a.json"),
    );
    scene
}

/// The package's scene comes from another client: a skull is gone, a wall is new.
fn foreign(mut scene: Value) -> Value {
    let entities = scene["entities"].as_array_mut().unwrap();
    entities.retain(|item| item["name"] != "skull_pile_01");
    entities.insert(0, json!({"name": "wall_stone_buttress01", "id": 55}));
    scene["dependencies"]["models"] = json!([asset("data/hd/wall.model")]);
    scene["terrain"] = json!({"lod": 9});
    scene["specialTiles"]["act1/town/fence.dt1"] = json!([{"name": "china_fence", "id": 3}]);
    scene
}

fn icon(width: u32, height: u32, frame: u16, frames: u32) -> Vec<u8> {
    let mut bytes = b"SpA1\x1f\0".to_vec();
    bytes.extend(frame.to_le_bytes());
    bytes.extend(width.to_le_bytes());
    bytes.extend(height.to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(frames.to_le_bytes());
    bytes.extend([0; 16]);
    bytes
}

fn original_icons() -> [Vec<u8>; 2] {
    [icon(560, 36, 68, 8), icon(288, 18, 34, 8)]
}

struct Sample {
    root: PathBuf,
    game: Files,
    package: Files,
    source: Files,
}

impl Sample {
    fn new() -> Self {
        let mut game = Files::new();
        for path in SHADERS.into_iter().chain(TILES) {
            game.insert(path, format!("original {path}").into_bytes());
        }
        SAMPLE.set(
            game.iter()
                .map(|(path, bytes)| (*path, digest(bytes)))
                .collect(),
        );
        game.insert(TOWN, text(&game_scene("towne1")));
        game.insert(DOCK, text(&game_scene("docktown3")));
        game.insert(
            MONSTERS,
            b"Id\tSkill1\tSk1mode\tSk1lvl\tMonStatsEx\tLevel\r\nzombie\t\t\t\tzombie\t3\r\nExpansion\r\nfallen\t\t\t\tfallen\t1\r\n".to_vec(),
        );
        game.insert(
            LIGHTS,
            b"Id\tLight\tlight-r\tlight-g\tlight-b\r\nzombie\t0\t0\t0\t0\r\n".to_vec(),
        );
        game.insert(STATES, b"state\tid\r\nnone\t0\r\n".to_vec());
        let mut package = Files::new();
        for path in SHADERS.into_iter().chain(TILES) {
            package.insert(path, format!("navigation {path}").into_bytes());
        }
        for path in [TOWN, DOCK] {
            let scene = serde_json::from_slice(&game[path]).unwrap();
            package.insert(path, text(&with_navigation(scene)));
        }
        package.insert(
            MONSTERS,
            b"Id\tSkill1\tSk1mode\tSk1lvl\tMonStatsEx\tLevel\r\nzombie\txmark\tNU\t1\tzombie_nav\t3\r\nExpansion\r\nfallen\txmark\tNU\t1\tfallen_nav\t1\r\n".to_vec(),
        );
        package.insert(
            LIGHTS,
            b"Id\tLight\tlight-r\tlight-g\tlight-b\r\nzombie\t9\t255\t0\t1\r\nzombie_nav\t1\t1\t1\t1\r\n".to_vec(),
        );
        package.insert(STATES, b"state\tid\r\nnone\t0\r\nxmark\t1\r\n".to_vec());
        package.insert(VERSION, b"95039".to_vec());
        Self {
            root: std::env::temp_dir().join(format!("nav-build-{}", uuid::Uuid::new_v4())),
            game,
            package,
            source: Files::from([("data/local/mine.txt", b"mine".to_vec())]),
        }
    }

    fn write(&self) {
        let _ = fs::remove_dir_all(&self.root);
        let write = |root: &Path, files: &Files| {
            for (path, bytes) in files {
                write_file(&root.join(path), bytes).unwrap();
            }
        };
        let storage = self.root.join("game/data");
        fs::create_dir_all(&storage).unwrap();
        fs::create_dir_all(self.root.join("game/Data")).unwrap();
        let names = self
            .game
            .keys()
            .map(|path| format!("data/{path}"))
            .collect::<Vec<_>>();
        let files = names
            .iter()
            .map(String::as_str)
            .zip(self.game.values().map(Vec::as_slice))
            .collect::<Vec<_>>();
        crate::game_storage::write_sample(&storage, &files);
        crate::game_version::write_sample(&self.root.join("game/D2R.exe"), "3.4.95032");
        write(&self.root.join("mods/Mine/Mine.mpq"), &self.source);
        for mode in ["Map", "MapWalk", "Full"] {
            write(&self.root.join("v9.9.9").join(mode), &self.package);
        }
        write_file(&self.root.join("v9.9.9/Full").join(OVERLAY), b"{}").unwrap();
    }

    fn build(&self, mode: &str) -> Result<BuildAudioModReport, String> {
        self.build_from("Mine", mode)
    }

    fn build_from(&self, source: &str, mode: &str) -> Result<BuildAudioModReport, String> {
        self.build_with(source, mode, &format!("v9.9.9/{mode}"))
    }

    fn build_with(
        &self,
        source: &str,
        mode: &str,
        package: &str,
    ) -> Result<BuildAudioModReport, String> {
        let at = |path: &str| self.root.join(path).to_string_lossy().into_owned();
        let request: BuildAudioModRequest = serde_json::from_value(json!({
            "build_mode": "augment",
            "source_directory": at(&format!("mods/{source}/{source}.mpq")),
            "game_directory": at("game"),
            "output_directory": at("out"),
            "mod_name": format!("With{mode}"),
            "include_audio_telemetry": false, "include_room_tools": false,
            "nav_dir": at(package)
        }))
        .unwrap();
        build(request)
    }

    fn output(&self, report: &BuildAudioModReport, path: &str) -> Option<Vec<u8>> {
        fs::read(Path::new(&report.mpq_directory).join(path)).ok()
    }

    fn scene(&self, report: &BuildAudioModReport, path: &str) -> Value {
        parse_json_value(std::str::from_utf8(&self.output(report, path).unwrap()).unwrap()).unwrap()
    }

    fn tree(&self, path: &str) -> BTreeMap<String, Vec<u8>> {
        layer::files(&self.root.join(path))
            .unwrap_or_default()
            .into_iter()
            .map(|(rel, path)| (rel, fs::read(path).unwrap()))
            .collect()
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
        SAMPLE.take();
    }
}

fn names(list: &Value) -> Vec<&str> {
    list.as_array()
        .into_iter()
        .flatten()
        .map(|item| item["name"].as_str().or(item["path"].as_str()).unwrap())
        .collect()
}

fn notes(report: &BuildAudioModReport) -> Vec<&str> {
    report
        .compatibility
        .iter()
        .filter(|entry| entry.action.starts_with("navigation_note_"))
        .map(|entry| entry.detail.as_str())
        .collect()
}

#[test]
fn a_matching_game_takes_the_package_as_it_is_except_for_the_version() {
    let sample = Sample::new();
    sample.write();
    let report = sample.build("Full").unwrap();
    for (path, bytes) in &sample.package {
        let expected = if *path == VERSION {
            b"95032".as_slice()
        } else {
            bytes
        };
        assert_eq!(sample.output(&report, path).unwrap(), expected, "{path}");
    }
    assert_eq!(
        sample.output(&report, "data/local/mine.txt").unwrap(),
        b"mine"
    );
    assert_eq!(sample.output(&report, OVERLAY).unwrap(), b"{}");
    assert_eq!(report.feature_groups[0].fingerprint, "9.9.9-zhCN-Full");
    assert!(notes(&report).is_empty());
    // Nothing is written to what the Mod was made from.
    let mine = sample.tree("mods/Mine/Mine.mpq");
    assert_eq!(mine.len(), 1);
    assert_eq!(sample.tree("v9.9.9/Map")[VERSION], b"95039");
}

type Change = Box<dyn Fn(&mut Sample)>;

#[test]
fn a_different_game_file_stops_before_anything_is_written() {
    let mut cases: Vec<(String, Change, Vec<&str>)> = Vec::new();
    for path in SHADERS.into_iter().chain(TILES) {
        let name = path.rsplit('/').next().unwrap();
        cases.push((
            format!("changed {path}"),
            Box::new(move |sample| {
                sample.game.insert(path, b"after a patch".to_vec());
            }),
            vec![name, "依据的不同"],
        ));
        cases.push((
            format!("missing {path}"),
            Box::new(move |sample| {
                sample.game.remove(path);
            }),
            vec![name, "找不到原版"],
        ));
    }
    let table = |path: &'static str, text: &'static str| -> Change {
        Box::new(move |sample| {
            sample.game.insert(path, text.as_bytes().to_vec());
        })
    };
    cases.push((
        "a new column".into(),
        table(STATES, "state\tid\tnew\r\nnone\t0\t1\r\n"),
        vec!["excel/states.txt", "字段不同", "new"],
    ));
    cases.push((
        "another order of columns".into(),
        table(STATES, "id\tstate\r\n0\tnone\r\n"),
        vec!["excel/states.txt", "字段不同", "id"],
    ));
    cases.push((
        "a changed cell".into(),
        table(
            MONSTERS,
            "Id\tSkill1\tSk1mode\tSk1lvl\tMonStatsEx\tLevel\r\nzombie\t\t\t\tzombie\t4\r\n",
        ),
        vec!["excel/monstats.txt", "内容不同（Level）"],
    ));
    cases.push((
        "a changed cell of another table".into(),
        table(STATES, "state\tid\r\nnone\t5\r\n"),
        vec!["excel/states.txt", "内容不同（id）"],
    ));
    cases.push((
        "a new row".into(),
        table(STATES, "state\tid\r\nnone\t0\r\nfresh\t1\r\nmore\t2\r\n"),
        vec!["excel/states.txt", "少了游戏原版的 1 条数据"],
    ));
    cases.push((
        "no table".into(),
        Box::new(|sample| {
            sample.game.remove(LIGHTS);
        }),
        vec!["excel/monstats2.txt", "找不到原版"],
    ));
    cases.push((
        "no scene".into(),
        Box::new(|sample| {
            sample.game.remove(DOCK);
        }),
        vec!["act3/docktown/docktown3.json", "游戏原版没有场景文件"],
    ));
    cases.push((
        "an unknown game file".into(),
        Box::new(|sample| {
            sample.game.insert("data/hd/shaders/ps_fog_p.bin", vec![1]);
            sample
                .package
                .insert("data/hd/shaders/ps_fog_p.bin", vec![2]);
        }),
        vec!["ps_fog_p.bin", "还没有核对过"],
    ));
    cases.push((
        "a scene that cannot be read".into(),
        Box::new(|sample| {
            sample.package.insert(TOWN, b"{".to_vec());
        }),
        vec!["act1/town/towne1.json", "不是有效的 JSON"],
    ));
    for (case, change, expected) in cases {
        let mut sample = Sample::new();
        change(&mut sample);
        sample.write();
        write_file(&sample.root.join("out/WithMap/old.txt"), b"old").unwrap();
        let mine = sample.tree("mods/Mine/Mine.mpq");
        let error = sample.build("Map").unwrap_err();
        for part in expected {
            assert!(error.contains(part), "{case}: {error}");
        }
        assert_eq!(sample.tree("mods/Mine/Mine.mpq"), mine, "{case}");
        let left = fs::read_dir(sample.root.join("out"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(left, ["WithMap"], "{case}");
        assert_eq!(
            fs::read(sample.root.join("out/WithMap/old.txt")).unwrap(),
            b"old"
        );
    }
}

#[test]
fn a_new_kind_of_shader_or_tile_that_the_game_lacks_is_the_packages_own() {
    let mut sample = Sample::new();
    sample
        .package
        .insert("data/hd/shaders/ps_nav_p.bin", vec![2]);
    sample.write();
    let report = sample.build("Map").unwrap();
    assert_eq!(
        sample.output(&report, "data/hd/shaders/ps_nav_p.bin"),
        Some(vec![2])
    );
}

/// The Hub names a user's own export by its content instead of a version.
#[test]
fn a_users_own_export_is_labelled_by_its_content() {
    let sample = Sample::new();
    sample.write();
    let label = "custom-1a2b3c4d5e6f";
    fs::rename(
        sample.root.join("v9.9.9"),
        sample.root.join(format!("v{label}")),
    )
    .unwrap();
    for mode in ["Full", "Map", "MapWalk"] {
        let report = sample
            .build_with("Mine", mode, &format!("v{label}/{mode}"))
            .unwrap();
        let group = &report.feature_groups[0];
        assert_eq!(group.fingerprint, format!("{label}-zhCN-{mode}"));
        assert_eq!(group.id, format!("d2rnav_{}", mode.to_lowercase()));
        // The build of the export does not reach the Mod either.
        assert_eq!(sample.output(&report, VERSION).unwrap(), b"95032");
    }
}

#[test]
fn a_package_without_monster_marks_needs_no_tables() {
    let mut sample = Sample::new();
    for path in [MONSTERS, LIGHTS, STATES, VERSION] {
        sample.package.remove(path);
    }
    sample.write();
    let report = sample.build("Full").unwrap();
    assert_eq!(sample.output(&report, MONSTERS), None);
    assert_eq!(sample.output(&report, VERSION).unwrap(), b"95032");
}

#[test]
fn only_the_navigation_is_taken_from_a_scene_of_another_client() {
    let mut sample = Sample::new();
    for path in [TOWN, DOCK] {
        let scene = parse_json_value(std::str::from_utf8(&sample.package[path]).unwrap()).unwrap();
        sample.package.insert(path, text(&foreign(scene)));
    }
    // One scene is the Mod's own, the other comes from the game.
    let mut own = game_scene("towne1");
    own["entities"] = json!([{"name": "my_light", "id": 1}, {"name": "skull_pile_01", "id": 7}]);
    own["specialTiles"] = json!({"act1/town/floor.dt1": [{"name": "my_floor", "id": 4}]});
    sample.source.insert(TOWN, text(&own));
    sample.write();
    let report = sample.build("Full").unwrap();
    let own = sample.scene(&report, TOWN);
    assert_eq!(
        names(&own["entities"]),
        ["my_light", "skull_pile_01", "wayfinder_light"]
    );
    assert_eq!(
        names(&own["specialTiles"]["act1/town/floor.dt1"]),
        ["my_floor", "wayfinder_a", "wayfinder_b"]
    );
    assert_eq!(own["specialTiles"].as_object().unwrap().len(), 1);
    let game = sample.scene(&report, DOCK);
    assert_eq!(
        names(&game["entities"]),
        ["skull_pile_01", "fire", "wayfinder_light"]
    );
    assert_eq!(
        names(&game["specialTiles"]["act1/town/fence.dt1"]),
        ["fence"]
    );
    assert_eq!(
        names(&game["specialTiles"]["act1/town/floor.dt1"]),
        ["wayfinder_a", "wayfinder_b"]
    );
    for scene in [&own, &game] {
        assert_eq!(
            names(&scene["dependencies"]["json"]),
            ["data/hd/skull.json", "data/hd/env/wayfinder/a.json"]
        );
        assert_eq!(
            names(&scene["dependencies"]["models"]),
            ["data/hd/skull.model"]
        );
        assert_eq!(scene["terrain"], json!({"lod": 1}));
    }
    assert!(notes(&report).is_empty());
}

#[test]
fn emptied_scenes_stay_empty_and_comments_are_understood() {
    let mut sample = Sample::new();
    // Without `entities` on purpose, and one with only a light and comments.
    sample.source.insert(
        TOWN,
        br#"{"type":"Preset","name":"towne1","dependencies":{"models":[]},"terrain":{"lod":4}}"#
            .to_vec(),
    );
    sample.source.insert(
        DOCK,
        "\u{feff}{\n// 只留一盏灯\n\"type\":\"Preset\",\"entities\":[{\"name\":\"art_light\",\"id\":3}, // 灯\n]}"
            .as_bytes()
            .to_vec(),
    );
    sample.write();
    let report = sample.build("Full").unwrap();
    let town = sample.scene(&report, TOWN);
    assert_eq!(names(&town["entities"]), ["wayfinder_light"]);
    assert_eq!(
        names(&town["dependencies"]["json"]),
        ["data/hd/env/wayfinder/a.json"]
    );
    assert_eq!(town["dependencies"]["models"], json!([]));
    assert_eq!(town["terrain"], json!({"lod": 4}));
    assert_eq!(town["specialTiles"].as_object().unwrap().len(), 1);
    let dock = sample.scene(&report, DOCK);
    assert_eq!(names(&dock["entities"]), ["art_light", "wayfinder_light"]);
    assert_eq!(dock.get("terrain"), None);
    assert!(notes(&report).is_empty());
}

#[test]
fn a_blanked_scene_keeps_only_its_frame_and_is_reported() {
    let mut sample = Sample::new();
    sample.source.insert(TOWN, Vec::new());
    sample.write();
    let report = sample.build("Full").unwrap();
    let town = sample.scene(&report, TOWN);
    assert_eq!(
        town.as_object().unwrap().keys().collect::<Vec<_>>(),
        [
            "biomeFilename",
            "dependencies",
            "entities",
            "name",
            "perTileBiomeOverrides",
            "specialTiles",
            "type"
        ]
    );
    assert_eq!(names(&town["entities"]), ["wayfinder_light"]);
    assert_eq!(town["dependencies"].as_object().unwrap().len(), 1);
    assert_eq!(town["perTileBiomeOverrides"], json!([1, 2]));
    assert_eq!(
        notes(&report),
        ["原 Mod 清空的场景维持清空，只加入导航：act1/town/towne1.json"]
    );
}

#[test]
fn processing_again_replaces_the_navigation_instead_of_adding_it_twice() {
    let mut sample = Sample::new();
    sample.source.insert(TOWN, text(&game_scene("towne1")));
    sample.write();
    let first = sample.build("Full").unwrap();
    let again = |sample: &Sample| {
        let mods = sample.root.join("mods/Again/Again.mpq");
        let _ = fs::remove_dir_all(&mods);
        copy_directory(Path::new(&first.mpq_directory), &mods).unwrap();
        let _ = fs::remove_dir_all(sample.root.join("again"));
        sample.build_from("Again", "Full").unwrap()
    };
    let second = again(&sample);
    for path in [TOWN, DOCK] {
        assert_eq!(
            sample.output(&second, path),
            sample.output(&first, path),
            "{path}"
        );
    }
    // A newer package brings a changed light: the old one makes way.
    let newer = |mut scene: Value| {
        scene["entities"][2]["version"] = json!(3);
        scene
    };
    let scene = newer(with_navigation(game_scene("towne1")));
    fs::write(sample.root.join("v9.9.9/Full").join(TOWN), text(&scene)).unwrap();
    let third = again(&sample);
    let town = sample.scene(&third, TOWN);
    assert_eq!(
        names(&town["entities"]),
        ["skull_pile_01", "fire", "wayfinder_light"]
    );
    assert_eq!(town["entities"][2]["version"], 3);
}

#[test]
fn navigation_in_an_unexpected_place_is_reported() {
    let mut sample = Sample::new();
    let mut scene = with_navigation(game_scene("towne1"));
    scene["terrain"]["wayfinder"] = json!(1);
    sample.package.insert(TOWN, text(&scene));
    sample.write();
    let report = sample.build("Map").unwrap();
    assert_eq!(
        notes(&report),
        ["导航包的场景文件里还有没加进去的导航内容，导航可能不完整：act1/town/towne1.json"]
    );
}

#[test]
fn unit_icons_stay_only_when_the_navigation_can_find_them() {
    const NOTE: &str = "小地图单位图标已换回原版";
    let [large, small] = original_icons();
    let mini = [icon(544, 36, 66, 8), icon(272, 18, 32, 8)];
    let damaged = b"SpA1".to_vec();
    // The Mod's icons, the mode, and whether they are still there afterwards.
    let cases = [
        (Some(large.clone()), Some(small.clone()), "Full", true),
        (Some(mini[0].clone()), Some(mini[1].clone()), "Full", false),
        (Some(large.clone()), Some(mini[1].clone()), "Full", false),
        (Some(damaged), Some(small.clone()), "Full", false),
        (
            Some(icon(560, 36, 68, 9)),
            Some(small.clone()),
            "Full",
            false,
        ),
        (Some(large.clone()), None, "Full", true),
        (Some(large.clone()), Some(small.clone()), "Map", true),
        (Some(large.clone()), Some(mini[1].clone()), "Map", false),
        (Some(mini[0].clone()), Some(mini[1].clone()), "Map", false),
        (Some(large.clone()), Some(small.clone()), "MapWalk", true),
        (
            Some(mini[0].clone()),
            Some(mini[1].clone()),
            "MapWalk",
            false,
        ),
        (None, None, "Full", false),
        (None, None, "Map", false),
    ];
    for (index, (big, little, mode, stays)) in cases.into_iter().enumerate() {
        let mut sample = Sample::new();
        let had = big.is_some();
        for (path, bytes) in ICONS.into_iter().zip([&big, &little]) {
            sample
                .source
                .extend(bytes.iter().map(|bytes| (path, bytes.clone())));
        }
        sample.write();
        let mine = sample.tree("mods/Mine/Mine.mpq");
        let report = sample.build(mode).unwrap();
        let expected = |icon: Option<Vec<u8>>| icon.filter(|_| stays);
        assert_eq!(sample.output(&report, ICONS[0]), expected(big), "{index}");
        assert_eq!(
            sample.output(&report, ICONS[1]),
            expected(little),
            "{index}"
        );
        let noted = if had && !stays { vec![NOTE] } else { vec![] };
        assert_eq!(notes(&report), noted, "{index}");
        assert_eq!(sample.tree("mods/Mine/Mine.mpq"), mine, "{index}");
    }
    // Since 4.3.0 the minimap packages bring the game's own icons. They must
    // neither end up in the Mod nor replace the icons that came with it.
    let drawn = [large, small].map(|mut sheet| {
        sheet.extend(b"drawn by the Mod's author");
        sheet
    });
    let kinds = ["Map", "MapWalk"].map(|mode| [(None, mode), (Some(drawn.clone()), mode)]);
    for (own, mode) in kinds.into_iter().flatten() {
        let mut sample = Sample::new();
        sample
            .package
            .extend(ICONS.into_iter().zip(original_icons()));
        if let Some(own) = own.clone() {
            sample.source.extend(ICONS.into_iter().zip(own));
        }
        sample.write();
        let report = sample.build(mode).unwrap();
        assert!(notes(&report).is_empty());
        for (index, path) in ICONS.into_iter().enumerate() {
            let expected = own.as_ref().map(|own| own[index].clone());
            assert_eq!(sample.output(&report, path), expected, "{path}");
        }
        // The Hub's `validate_map_output` refuses a minimap product with any of these.
        for path in [
            OVERLAY,
            "data/hd/global/ui/panel/hud_02/navwatch_full.sprite",
            "data/hd/global/ui/panel/hud_02/navwatch_full.lowend.sprite",
        ] {
            assert_eq!(sample.output(&report, path), None, "{path}");
        }
    }
}

#[test]
fn navigation_needs_the_installed_game() {
    let sample = Sample::new();
    sample.write();
    fs::remove_file(sample.root.join("game/D2R.exe")).unwrap();
    assert!(sample
        .build("Map")
        .unwrap_err()
        .contains("无法识别当前游戏数据版本"));
    fs::remove_dir_all(sample.root.join("game")).unwrap();
    assert!(sample
        .build("Map")
        .unwrap_err()
        .contains("需要游戏原版数据"));
}
