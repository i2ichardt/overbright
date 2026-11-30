use super::*;
use std::path::PathBuf;

/// A game folder with only what the tests put in it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        let d = std::env::temp_dir().join(format!("ob-tuner-{}", ob_core::unique_tag()));
        std::fs::create_dir_all(&d).unwrap();
        Folder(d)
    }
    fn put(&self, rel: &str, text: &str) -> &Folder {
        let p = self.0.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
        self
    }
    /// The plugin and its settings as a sound pack installs them.
    fn tuner(&self) -> &Folder {
        self.put("scripts/NFSU2CarSoundTuner.asi", "")
            .put(
                "scripts/NFSU2CarSoundTunerSettings.ini",
                "[Main]\r\nEnableCarSoundTuner = 1                // Read car sound data\r\n",
            )
            .put("scripts/CarSoundData/AccelFromIdle/00.ini", "[AccelTrans]\r\nUnkFloat1= 0.200000\r\n")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A made-up engine record in the form engine sound packs use: engine record 1 moved onto a new bank, a GIN whose
/// name has no `GIN_` prefix, another sound id; the other fields left to the built-in record.
const ENGINE_01: &str = "[EngineData]\r\nMainRAMBankName=CAR_41_ENG_MB_EE.abk\r\nAuxRAMBankName=CAR_41_ENG_MB_SPU.abk\r\n\
CarID= 11\r\nGinsuAccel=test_rotary.gin\r\nUseDualGinsu= 0\r\nGinsuDecelID= 37\r\nAccelFromIdleID= 2\r\n\
MaxRPM= 9000.000000\r\nMinRPM= 900.000000\r\nAEMSVol= 18000\r\n";

#[test]
fn ini_reads_like_the_windows_profile_calls() {
    let i = Ini::parse(b"\xef\xbb\xbf[Main]\r\nEnableCarSoundTuner = 1   // comment\r\n; note\r\n[engineDATA]\r\nmaxrpm= 6509.5\r\nCarID=  -3x\r\n");
    assert_eq!(i.int("main", "enablecarsoundtuner", 7), 1);
    assert_eq!(i.float("EngineData", "MaxRPM", 0.0), 6509.5);
    assert_eq!(i.int("EngineData", "CarID", 0), -3);
    assert_eq!(i.int("EngineData", "Missing", 42), 42);
    assert_eq!(i.string("EngineData", "Missing", "dflt"), "dflt");
}

#[test]
fn keys_the_plugin_does_not_read_are_named() {
    let i = Ini::parse(b"[EngineData]\nMaxRPM=1\nMaxRMP=2\n[Other]\nCarID=3\n");
    assert_eq!(
        i.unknown("EngineData"),
        [("enginedata".to_string(), "maxrmp".to_string()), ("other".into(), "carid".into())]
    );
    assert!(Ini::parse(b"[Sweetner]\nSweetBank=x\n").unknown("SweetnerDataSet").is_empty());
}

#[test]
fn off_by_default_the_executables_records_stay() {
    let f = Folder::new();
    f.tuner().put("scripts/CarSoundData/EngineData/01.ini", ENGINE_01);
    install(&f.0, &[], false);
    assert!(active().is_none());
    assert_eq!(crate::audio::engine_chain::HybridMotor::new(1).abk_path(), "SOUND/ENGINE/CAR_01_ENG_MB_EE.abk");
    install(&f.0, &[], true);
    assert_eq!(crate::audio::engine_chain::HybridMotor::new(1).abk_path(), "SOUND/ENGINE/CAR_41_ENG_MB_EE.abk");
    set(None);
}

#[test]
fn the_builtin_copy_wraps_round_the_executables_records() {
    let d = builtin();
    assert_eq!(d.engines.len(), MAX);
    assert_eq!(d.engines[41].main_bank, "CAR_14_ENG_MB_EE.abk");
    assert_eq!(d.engines[42].aux_bank, "CAR_12_ENG_MB_SPU.abk");
    assert_eq!((d.engines[41].car_id, d.engines[7].car_id), (14, 7));
    // Entry 43 is record 0 again (43 engine records).
    assert_eq!(d.engines[43].rec.gin, d.engines[0].rec.gin);
    assert_eq!(d.sweeteners[41].bank, "SWTN_CAR_14_MB.abk");
    assert_eq!(d.shifts[0].bank, "GEAR_SML_Base.abk");
    assert_eq!(d.turbos[12].bank, "TURBO_TRUCK_0_MB.abk");
}

#[test]
fn without_the_plugin_or_switched_off_nothing_changes() {
    let f = Folder::new();
    f.put("scripts/CarSoundData/EngineData/01.ini", ENGINE_01);
    assert!(load(&f.0, &[]).is_none(), "CarSoundData without the plugin");
    f.tuner();
    assert!(load(&f.0, &[]).is_some());
    f.put("scripts/NFSU2CarSoundTunerSettings.ini", "[Main]\nEnableCarSoundTuner = 0\n");
    assert!(load(&f.0, &[]).is_none(), "switched off in its settings");
}

#[test]
fn a_sound_packs_records_reach_the_player_and_the_other_cars() {
    let f = Folder::new();
    f.tuner()
        .put("scripts/CarSoundData/EngineData/01.ini", ENGINE_01)
        .put("scripts/CarSoundData/CarTypeMapping/RX7.ini", "[CarTypeMapping]\r\nCarDataMapping= 25\r\n")
        .put(
            "scripts/CarSoundData/CarDataMapping/25.ini",
            "[Stock]\r\nEngineData= 1\r\nShiftPattern= 17\r\nTurboDataSet= 3\r\n",
        )
        .put(
            "scripts/CarSoundData/ShiftPatterns/17.ini",
            "[ShiftPattern]\r\nBankName=GEAR_SML_Base.abk\r\nUnk1= 14000\r\nUnk13= 9000\r\n",
        )
        .put(
            "scripts/CarSoundData/SweetnerDataSet/01.ini",
            "[Sweetner]\r\nSweetBank=SWTN_CAR_11_MB.abk\r\nSputterVol= 111\r\nShiftSweetsVol= 222\r\n",
        )
        .put("SOUND/ENGINE/test_rotary.gin", "x");
    let types = ["CORSA", "RX7"];
    let d = load(&f.0, &types).expect("the tuner's data");
    assert_eq!(d.types, [None, Some(25)]);
    set(Some(d));
    let rx7 = 1;
    assert_eq!(crate::audio::engine::sound_index(rx7), 25);
    let entry = crate::audio::engine::entry(rx7, &Default::default());
    assert_eq!(entry, 1);
    let h = crate::audio::engine_chain::HybridMotor::new(entry);
    assert_eq!(h.abk_path(), "SOUND/ENGINE/CAR_41_ENG_MB_EE.abk");
    assert_eq!(h.abk_id(), 11);
    assert_eq!(h.rec80().gin, "test_rotary.gin");
    assert!(!h.rec80().hybrid);
    assert_eq!((h.rec80().rpm_max, h.rec80().vol_a), (9000.0, 18000));
    // Keys the file does not have keep the built-in record's values.
    assert_eq!(h.rec80().vol_b, crate::audio::engine_chain::ENGINES[1].vol_b);
    assert_eq!(crate::audio::others::ai_bank(entry), "SOUND/ENGINE/CAR_41_ENG_MB_SPU.abk");
    assert!(crate::audio::engine::gin_path(&f.0, entry).is_some(), "a GIN without the GIN_ prefix");
    assert_eq!(crate::audio::carfx::shift_record(rx7, 0), 17);
    assert_eq!(crate::audio::carfx::shift_path(17), "SOUND/SHIFTING/GEAR_SML_Base.abk");
    // Record 0's down-shift volume is 8000, pattern 17's now 9000.
    assert!(
        crate::audio::carfx::shift_volume(1500.0, false, 17, 0x7FFF)
            > crate::audio::carfx::shift_volume(1500.0, false, 0, 0x7FFF)
    );
    assert_eq!(crate::audio::carfx::turbo_record(rx7, 0), 3);
    assert_eq!(crate::audio::carfx::swtn_path(1), "SOUND/ENGINE/SWTN_CAR_11_MB.abk");
    assert_eq!(crate::audio::carfx::swtn_volume(1, 8), 222);
    assert_eq!(id_max(), 99);
    // A car type without a mapping file keeps the executable's switch.
    set(None);
    let corsa_builtin = crate::audio::engine::sound_index(0);
    set(Some(load(&f.0, &types).unwrap()));
    assert_eq!(crate::audio::engine::sound_index(0), corsa_builtin);
    set(None);
    assert_eq!(crate::audio::engine_chain::HybridMotor::new(1).abk_path(), "SOUND/ENGINE/CAR_01_ENG_MB_EE.abk");
    assert_eq!(id_max(), 60);
}

/// The plugin's own dump of the executable's records (its repository's `CarSoundData`, `DumpSoundData = 1`) read
/// through the tuner gives the built-in tables back: the field mapping is the executable's. Runs when
/// `OB_TUNER_DUMP` names such a `CarSoundData` folder.
#[test]
fn the_plugins_dump_of_the_executable_is_the_builtin_tables() {
    let Some(dump) = std::env::var_os("OB_TUNER_DUMP") else { return };
    let f = Folder::new();
    f.tuner();
    let dst = f.0.join("scripts/CarSoundData");
    let _ = std::fs::remove_dir_all(&dst);
    for e in std::fs::read_dir(&dump).unwrap().flatten() {
        if e.file_name() == "CarTypeMapping" {
            continue;
        }
        let to = dst.join(e.file_name());
        std::fs::create_dir_all(&to).unwrap();
        for g in std::fs::read_dir(e.path()).unwrap().flatten() {
            std::fs::copy(g.path(), to.join(g.file_name())).unwrap();
        }
    }
    let d = load(&f.0, &[]).unwrap();
    let b = builtin();
    let f32s = |r: &Rec80| [r.rpm_max, r.rpm_min, r.d0, r.a1, r.b1, r.a0, r.b0, r.fixed_a, r.fixed_b];
    for i in 0..43 {
        let (x, y) = (&d.engines[i], &b.engines[i]);
        assert_eq!(
            (x.main_bank, x.aux_bank, x.car_id, x.launch),
            (y.main_bank, y.aux_bank, y.car_id, y.launch),
            "engine {i}"
        );
        assert_eq!(
            (x.rec.gin, x.rec.hybrid, x.rec.decel, x.rec.vol_a, x.rec.vol_b, x.rec.cutoff),
            (y.rec.gin, y.rec.hybrid, y.rec.decel, y.rec.vol_a, y.rec.vol_b, y.rec.cutoff),
            "engine {i}"
        );
        assert_eq!(f32s(&x.rec), f32s(&y.rec), "engine {i}");
        assert_eq!(
            (d.sweeteners[i].bank, d.sweeteners[i].vol4, d.sweeteners[i].vol8),
            (b.sweeteners[i].bank, b.sweeteners[i].vol4, b.sweeteners[i].vol8),
            "sweetener {i}"
        );
    }
    for i in 0..37 {
        let (x, y) = (&d.decels[i], &b.decels[i]);
        assert_eq!((x.gin, x.vol_a, x.vol_d, x.rpm0, x.rpm1), (y.gin, y.vol_a, y.vol_d, y.rpm0, y.rpm1), "decel {i}");
        assert_eq!(
            [x.up, x.down, x.d0, x.a1, x.b1, x.a0, x.b0],
            [y.up, y.down, y.d0, y.a1, y.b1, y.a0, y.b0],
            "decel {i}"
        );
    }
    for i in 0..16 {
        let (x, y) = (&d.shifts[i], &b.shifts[i]);
        assert_eq!((x.bank, x.vol_up, x.vol_down, x.rec), (y.bank, y.vol_up, y.vol_down, y.rec), "shift {i}");
    }
    for i in 0..33 {
        assert_eq!(d.mapping[i], b.mapping[i], "mapping {i}");
    }
    for i in 0..15 {
        let (x, y) = (&d.turbos[i], &b.turbos[i]);
        assert_eq!(
            (x.bank, x.whine, x.blow1, x.blow23, x.full, x.decay),
            (y.bank, y.whine, y.blow1, y.blow23, y.full, y.decay),
            "turbo {i}"
        );
    }
    assert_eq!(d.launches[..12], b.launches[..12]);
}

/// A real game folder with a Car Sound Tuner pack installed (`OB_TUNER_GAME`, a private copy, never the player's
/// folder): every car type that has a CarTypeMapping file, at every engine level, finds and decodes the engine
/// recordings and the banks the tuner's records name. Prints what it read.
#[test]
fn a_real_pack_in_a_game_copy_decodes() {
    let Some(root) = std::env::var_os("OB_TUNER_GAME").map(PathBuf::from) else { return };
    let dir = root.join("scripts/CarSoundData/CarTypeMapping");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".ini").map(str::to_string))
        .collect();
    names.sort();
    let types: Vec<&str> = names.iter().map(String::as_str).collect();
    set(Some(load(&root, &types).expect("the tuner's data")));
    let (mut gins, mut banks) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for (k, name) in types.iter().enumerate() {
        for level in 0..4 {
            let row = crate::audio::engine::sound_index(k);
            let [entry, shift, turbo] = mapping(row, level).unwrap();
            let h = crate::audio::engine_chain::HybridMotor::new(entry);
            let mut g = vec![h.rec80().gin];
            if h.rec80().hybrid {
                g.push(h.rec84().gin);
            }
            for gin in g {
                let p = crate::audio::engine::gin_file(&root, gin)
                    .unwrap_or_else(|| panic!("{name} level {level}: {gin} missing"));
                let b = ob_core::game_fs::read_file(&p).unwrap();
                assert!(crate::audio::gin::Gin::parse(&b).is_some(), "{name} level {level}: {gin} does not decode");
                gins.insert(gin.to_string());
            }
            let paths = [
                h.abk_path(),
                crate::audio::others::ai_bank(entry),
                crate::audio::carfx::swtn_path(entry),
                crate::audio::carfx::shift_path(shift),
                crate::audio::carfx::turbo_path(turbo),
            ];
            for p in paths {
                let b = ob_core::game_fs::read(&root, &p).unwrap_or_else(|e| panic!("{name} level {level}: {p}: {e}"));
                assert!(crate::audio::abk::Bank::parse(b).is_some(), "{name} level {level}: {p} does not parse");
                banks.insert(p);
            }
        }
    }
    set(None);
    eprintln!("real pack: {} car types, {} recordings and {} banks decoded", types.len(), gins.len(), banks.len());
    eprintln!("recordings: {}", gins.into_iter().collect::<Vec<_>>().join(" "));
}

#[test]
fn the_summary_and_the_off_hint_reach_the_default_log() {
    // No logger is installed here, so Info is filtered, as in a player's run: only `fact` lines reach the file.
    let logs = std::env::temp_dir().join(format!("ob-tuner-log-{}", ob_core::unique_tag()));
    ob_core::log_file::start(logs.clone());
    let f = Folder::new();
    f.tuner().put("scripts/CarSoundData/EngineData/01.ini", ENGINE_01);
    install(&f.0, &[], false);
    install(&f.0, &[], true);
    set(None);
    ob_core::log_file::flush(std::time::Duration::from_secs(5));
    let text: String = std::fs::read_dir(&logs)
        .unwrap()
        .filter_map(|e| std::fs::read_to_string(e.unwrap().path()).ok())
        .collect();
    let _ = std::fs::remove_dir_all(&logs);
    assert!(text.contains("car sounds: a Car Sound Tuner install is in the game folder; the 2004 car sounds are used"), "{text}");
    assert!(text.contains("car sounds: Car Sound Tuner data from scripts/CarSoundData ("), "{text}");
}
