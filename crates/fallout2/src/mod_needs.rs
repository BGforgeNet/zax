//! Catalog settings a mod does not work without (`needs.settings`), and what installing it does about
//! them.
//!
//! A need already met costs nothing. Any other is set on install, and the confirmation names it first
//! with its value now and the one it gets. A value ZAX set is recorded with the one it replaced and put
//! back once no installed mod needs it, unless the user has changed it since.

use std::collections::BTreeMap;

use zax_core::catalog::{SettingDef, ValueTest, matches_value_test};
use zax_core::config_io::{ConfigChange, ConfigFileContents};
use zax_core::ini::IniDocument;
use zax_platform::{Error, Result};

use crate::catalog::settings;
use crate::engine_config::live_targets;
use crate::manifest::{ModManifest, SettingNeed, part_options};
use crate::records::{InstallRecord, manifest_of};

/// A setting an install changes, as the confirmation shows it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../packages/ui/src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PlannedSetting {
    pub id: String,
    pub label: String,
    pub file: String,
    pub section: String,
    pub key: String,
    /// What the file holds now, absent where it holds no such key.
    pub from: Option<String>,
    pub to: String,
}

/// A value ZAX set because a mod needed it, and the one it replaced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlippedSetting {
    /// Absent where the file held no such key.
    pub from: Option<String>,
    pub to: String,
}

/// What the mod needs with these parts chosen: its own needs, then each chosen part's.
#[must_use]
pub fn needs_of<'a>(manifest: &'a ModManifest, parts: &[String]) -> Vec<&'a SettingNeed> {
    let mut out: Vec<&SettingNeed> = manifest.needs_settings.iter().collect();
    for part in part_options(manifest) {
        if parts.contains(&part.id) {
            out.extend(&part.needs_settings);
        }
    }
    out
}

fn def_of(id: &str) -> Option<&'static SettingDef> {
    settings().iter().find(|def| def.id == id)
}

/// The value at the setting's own address, which is the one its engine reads first.
fn current_value(def: &SettingDef, contents: &ConfigFileContents) -> Option<String> {
    let own = def.targets.own();
    let bytes = contents.get(&own.file)?.as_ref()?;
    IniDocument::parse(bytes).get_str(&own.section, &own.key)
}

/// What installing with these parts changes, or why it may not.
///
/// # Errors
///
/// Refuses a need whose file the install does not have, one this version's catalog does not carry, and
/// two needs of one setting no single value meets.
pub fn plan_settings(
    manifest: &ModManifest,
    parts: &[String],
    contents: &ConfigFileContents,
) -> Result<Vec<PlannedSetting>> {
    let name = &manifest.name;
    let mut out: Vec<PlannedSetting> = Vec::new();
    for need in needs_of(manifest, parts) {
        // Parsing refuses an id the catalog lacks, so a miss is a manifest a newer ZAX kept.
        let Some(def) = def_of(&need.id) else {
            return Err(Error::Unsupported(format!(
                "{name} needs the setting {}, which this version of ZAX does not know. Update ZAX.",
                need.id
            )));
        };
        let now = current_value(def, contents);
        if matches_value_test(def, now.as_deref(), &ValueTest::Is(need.values.clone())) {
            continue;
        }
        // The mod and a part may both name a setting; one write has to serve both.
        if let Some(planned) = out.iter().find(|planned| planned.id == need.id) {
            if need.values.contains(&planned.to) {
                continue;
            }
            return Err(Error::Unsupported(format!(
                "{name} needs {} set to two different values at once, so it cannot be installed \
                 with these parts.",
                def.label
            )));
        }
        let own = def.targets.own();
        let address = format!("{} [{}] {}", own.file, own.section, own.key);
        // Writing into a file the folder does not have would put the config of a component that is
        // not installed into the game folder.
        if contents.get(&own.file).is_none_or(Option::is_none) {
            return Err(Error::Unsupported(format!(
                "{name} needs \"{}\" ({address}), and this game folder has no {}, so the component \
                 that reads it is not installed.",
                def.label, own.file
            )));
        }
        let Some(to) = need.values.first() else {
            // Parsing refuses a need with no value.
            continue;
        };
        out.push(PlannedSetting {
            id: need.id.clone(),
            label: def.label.clone(),
            file: own.file.clone(),
            section: own.section.clone(),
            key: own.key.clone(),
            from: now,
            to: to.clone(),
        });
    }
    Ok(out)
}

/// One value written to every address of the setting this install reads.
fn changes_to(def: &SettingDef, value: &str, contents: &ConfigFileContents) -> Vec<ConfigChange> {
    live_targets(def, contents)
        .into_iter()
        .map(|target| ConfigChange {
            file: target.file.clone(),
            section: target.section.clone(),
            key: target.key.clone(),
            value: value.to_owned(),
        })
        .collect()
}

/// The writes that carry out a plan's settings.
#[must_use]
pub fn changes_for(planned: &[PlannedSetting], contents: &ConfigFileContents) -> Vec<ConfigChange> {
    planned
        .iter()
        .filter_map(|one| def_of(&one.id).map(|def| changes_to(def, &one.to, contents)))
        .flatten()
        .collect()
}

/// Whether any mod the record holds needs the setting. A mod whose kept manifest no longer parses
/// counts as needing it: releasing on a guess could silence a mod still installed.
fn still_needed(record: &InstallRecord, id: &str) -> bool {
    record.mods.iter().any(|held| {
        manifest_of(held).is_none_or(|manifest| {
            needs_of(&manifest, &held.parts)
                .iter()
                .any(|need| need.id == id)
        })
    })
}

/// The record's flipped values split into those an installed mod still needs, and the writes that put
/// the rest back.
///
/// A value the user changed since ZAX set it is theirs: it is dropped from the record and left alone.
/// A key the file did not hold before stays as ZAX wrote it, since the config writer sets keys and
/// never removes one.
#[must_use]
pub fn release_unneeded(
    record: &InstallRecord,
    contents: &ConfigFileContents,
) -> (BTreeMap<String, FlippedSetting>, Vec<ConfigChange>) {
    let mut kept = BTreeMap::new();
    let mut restores = Vec::new();
    for (id, flipped) in &record.flipped {
        if still_needed(record, id) {
            kept.insert(id.clone(), flipped.clone());
            continue;
        }
        let Some(def) = def_of(id) else {
            continue;
        };
        if current_value(def, contents).as_deref() != Some(flipped.to.as_str()) {
            continue;
        }
        if let Some(from) = &flipped.from {
            restores.extend(changes_to(def, from, contents));
        }
    }
    (kept, restores)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{ManifestDefaults, parse_manifest};
    use crate::records::InstalledMod;

    const DSHOW: &str = "sfall.Sound.AllowDShowSound";

    fn manifest(extra: &str) -> ModManifest {
        let text =
            format!("spec: 1\nid: music\nname: Music\nversion: \"1.0\"\ngame: fallout2\n{extra}");
        parse_manifest(text.as_bytes(), &ManifestDefaults::default()).expect("a manifest")
    }

    fn ddraw(text: &str) -> ConfigFileContents {
        ConfigFileContents::from([("ddraw.ini".to_owned(), Some(text.as_bytes().to_vec()))])
    }

    const NEEDS_DSHOW: &str = "needs.settings:\n  - { id: sfall.Sound.AllowDShowSound, is: [1] }\n";

    #[test]
    fn a_need_already_met_changes_nothing() {
        let planned = plan_settings(
            &manifest(NEEDS_DSHOW),
            &[],
            &ddraw("[Sound]\nAllowDShowSound=1\n"),
        )
        .expect("a plan");
        assert!(planned.is_empty());
    }

    #[test]
    fn an_unmet_need_is_planned_with_what_it_replaces() {
        let planned = plan_settings(
            &manifest(NEEDS_DSHOW),
            &[],
            &ddraw("[Sound]\nAllowDShowSound=0\n"),
        )
        .expect("a plan");
        let [one] = planned.as_slice() else {
            panic!("one planned setting, got {planned:?}");
        };
        assert_eq!(one.id, DSHOW);
        assert_eq!(one.from.as_deref(), Some("0"));
        assert_eq!(one.to, "1");
        assert_eq!(
            (one.file.as_str(), one.section.as_str()),
            ("ddraw.ini", "Sound")
        );
    }

    #[test]
    fn any_catalog_setting_a_mod_needs_is_planned() {
        let needs = "needs.settings:\n  - { id: sfall.Sound.AllowSoundForFloats, is: [1] }\n";
        let planned = plan_settings(
            &manifest(needs),
            &[],
            &ddraw("[Sound]\nAllowSoundForFloats=0\n"),
        )
        .expect("a plan");
        let [one] = planned.as_slice() else {
            panic!("one planned setting, got {planned:?}");
        };
        assert_eq!(
            (one.key.as_str(), one.from.as_deref(), one.to.as_str()),
            ("AllowSoundForFloats", Some("0"), "1")
        );
    }

    #[test]
    fn a_file_the_folder_does_not_have_is_not_created() {
        let refused = plan_settings(&manifest(NEEDS_DSHOW), &[], &ConfigFileContents::new())
            .expect_err("a refusal")
            .to_string();
        assert!(refused.contains("no ddraw.ini"), "{refused}");
    }

    #[test]
    fn a_part_needs_only_while_it_is_chosen() {
        let parts = "part-groups:\n  - { id: pack, label: Pack, pick: one }\nparts:\n  - id: acm\n    group: pack\n    label: ACM\n    archive: acm.zip\n  - id: wav\n    group: pack\n    label: WAV\n    archive: wav.zip\n    needs.settings:\n      - { id: sfall.Sound.AllowDShowSound, is: [1] }\n";
        let held = manifest(parts);
        let off = ddraw("[Sound]\nAllowDShowSound=0\n");
        assert!(
            plan_settings(&held, &["acm".to_owned()], &off)
                .expect("a plan")
                .is_empty()
        );
        assert_eq!(
            plan_settings(&held, &["wav".to_owned()], &off)
                .expect("a plan")
                .len(),
            1
        );
    }

    fn installed(manifest_text: &str) -> InstalledMod {
        InstalledMod {
            id: "music".to_owned(),
            version: "1.0".to_owned(),
            mod_type: None,
            reason: None,
            complete: true,
            files: vec!["mods/music.dat".to_owned()],
            entries: Vec::new(),
            parts: Vec::new(),
            manifest: format!(
                "spec: 1\nid: music\nname: Music\nversion: \"1.0\"\ngame: fallout2\n{manifest_text}"
            ),
            shipped: BTreeMap::new(),
            before: BTreeMap::new(),
            carried: BTreeMap::new(),
        }
    }

    fn flipped_from(from: Option<&str>) -> BTreeMap<String, FlippedSetting> {
        BTreeMap::from([(
            DSHOW.to_owned(),
            FlippedSetting {
                from: from.map(ToOwned::to_owned),
                to: "1".to_owned(),
            },
        )])
    }

    #[test]
    fn a_value_an_installed_mod_still_needs_is_kept() {
        let record = InstallRecord {
            mods: vec![installed(NEEDS_DSHOW)],
            flipped: flipped_from(Some("0")),
            ..InstallRecord::default()
        };
        let (kept, restores) = release_unneeded(&record, &ddraw("[Sound]\nAllowDShowSound=1\n"));
        assert_eq!(kept, record.flipped);
        assert!(restores.is_empty());
    }

    #[test]
    fn a_value_nothing_needs_goes_back() {
        let record = InstallRecord {
            mods: vec![installed("")],
            flipped: flipped_from(Some("0")),
            ..InstallRecord::default()
        };
        let (kept, restores) = release_unneeded(&record, &ddraw("[Sound]\nAllowDShowSound=1\n"));
        assert!(kept.is_empty());
        let [one] = restores.as_slice() else {
            panic!("one restore, got {restores:?}");
        };
        assert_eq!(
            (one.key.as_str(), one.value.as_str()),
            ("AllowDShowSound", "0")
        );
    }

    #[test]
    fn a_value_the_user_changed_since_is_left_alone() {
        let record = InstallRecord {
            flipped: flipped_from(Some("0")),
            ..InstallRecord::default()
        };
        let (kept, restores) = release_unneeded(&record, &ddraw("[Sound]\nAllowDShowSound=0\n"));
        assert!(kept.is_empty());
        assert!(restores.is_empty());
    }

    #[test]
    fn a_key_the_file_did_not_hold_stays_as_written() {
        let record = InstallRecord {
            flipped: flipped_from(None),
            ..InstallRecord::default()
        };
        let (kept, restores) = release_unneeded(&record, &ddraw("[Sound]\nAllowDShowSound=1\n"));
        assert!(kept.is_empty());
        assert!(restores.is_empty());
    }
}
