//! Les langues. Chaque texte du logiciel a une clé, traduite dans lang/fr.json, en.json et es.json.
//! Ajouter une langue : copier fr.json et CHANGEMENTS.md, les traduire, puis ajouter une ligne à LANGS.
use std::{collections::HashMap, fmt::Display, fs, path::Path};
use std::sync::{atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}, OnceLock};

pub struct Lang {
    pub code: &'static str,
    /// Nom de la langue dans sa propre langue
    pub name: &'static str,
    /// Numéro de la langue principale pour Windows
    windows: u16,
    json: &'static str,
    pub notes: &'static str,
}
/// La première est celle utilisée quand la langue de Windows n'est pas prise en charge
pub const LANGS: [Lang; 3] = [
    Lang { code: "fr", name: "Français", windows: 0x0C, json: include_str!("../lang/fr.json"), notes: include_str!("../../CHANGEMENTS.md") },
    Lang { code: "en", name: "English", windows: 0x09, json: include_str!("../lang/en.json"), notes: include_str!("../../CHANGEMENTS.en.md") },
    Lang { code: "es", name: "Español", windows: 0x0A, json: include_str!("../lang/es.json"), notes: include_str!("../../CHANGEMENTS.es.md") },
];
/// Le choix de ce PC, hors du profil : un profil importé ne change pas la langue
const FILE: &str = "langue.txt";

static ACTIVE: AtomicUsize = AtomicUsize::new(0);
static FOLLOW: AtomicBool = AtomicBool::new(true);
/// Une table de textes par langue, lue seulement quand la langue sert
static TABLES: [OnceLock<HashMap<String, String>>; LANGS.len()] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];

fn table(lang: usize) -> &'static HashMap<String, String> {
    TABLES[lang].get_or_init(|| serde_json::from_str(LANGS[lang].json).unwrap_or_default())
}
/// Le texte d'une clé dans une langue ; à défaut en français, à défaut la clé
pub fn text_in(lang: usize, key: &'static str) -> &'static str {
    table(lang).get(key).or_else(|| table(0).get(key)).map_or(key, String::as_str)
}
pub fn tr(key: &'static str) -> &'static str { text_in(ACTIVE.load(Relaxed), key) }
/// Le texte d'une clé, avec {0}, {1}… remplacés
pub fn trf(key: &'static str, values: &[&dyn Display]) -> String {
    values.iter().enumerate().fold(tr(key).to_string(), |text, (i, v)| text.replace(&format!("{{{i}}}"), &v.to_string()))
}

pub fn active() -> usize { ACTIVE.load(Relaxed) }
/// Vrai : la langue est celle de Windows
pub fn following() -> bool { FOLLOW.load(Relaxed) }

#[link(name = "kernel32")]
extern "system" { fn GetUserDefaultUILanguage() -> u16; }
fn from_windows(id: u16) -> Option<usize> { LANGS.iter().position(|l| l.windows == id & 0x3FF) }
/// La langue d'affichage de Windows, si G3 Control la connaît
pub fn windows() -> Option<usize> { from_windows(unsafe { GetUserDefaultUILanguage() }) }

/// « fr », « en », « es » ; tout le reste veut dire suivre Windows
fn saved(dir: &Path) -> Option<usize> {
    let text = fs::read_to_string(dir.join(FILE)).ok()?;
    LANGS.iter().position(|l| l.code == text.trim())
}
/// Applique le choix enregistré, ou la langue de Windows
pub fn load(dir: &Path) {
    let choice = saved(dir);
    FOLLOW.store(choice.is_none(), Relaxed);
    ACTIVE.store(choice.unwrap_or_else(|| windows().unwrap_or(0)), Relaxed);
}
/// Change de langue tout de suite et s'en souvient. Vide : suivre Windows.
pub fn choose(dir: &Path, choice: Option<usize>) {
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(dir.join(FILE), choice.map_or("auto", |i| LANGS[i].code));
    load(dir);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn holes(text: &str) -> BTreeSet<&str> { (0..4).map(|i| ["{0}", "{1}", "{2}", "{3}"][i]).filter(|h| text.contains(h)).collect() }

    #[test]
    fn every_language_is_complete() {
        let french: BTreeMap<String, String> = serde_json::from_str(LANGS[0].json).unwrap();
        assert!(french.len() > 300);
        for lang in &LANGS[1..] {
            let other: BTreeMap<String, String> = serde_json::from_str(lang.json).unwrap();
            assert_eq!(french.keys().collect::<Vec<_>>(), other.keys().collect::<Vec<_>>(), "{}", lang.code);
            for (key, text) in &other {
                assert!(!text.trim().is_empty(), "{} {key}", lang.code);
                assert_eq!(holes(text), holes(&french[key]), "{} {key}", lang.code);
            }
        }
    }

    /// Une clé écrite dans le code mais absente du fichier s'afficherait telle quelle
    #[test]
    fn every_key_used_exists() {
        let sources = [include_str!("ui.rs"), include_str!("ui/mix.rs"), include_str!("ui/board.rs"), include_str!("ui/lights.rs"),
            include_str!("ui/settings.rs"), include_str!("ui/welcome.rs"), include_str!("ui/menu.rs"), include_str!("ui/news.rs"),
            include_str!("ui/lang.rs"), include_str!("engine.rs"), include_str!("sound.rs"), include_str!("cable.rs"), include_str!("main.rs"),
            include_str!("theme.rs"), include_str!("notes.rs")];
        let french: BTreeMap<String, String> = serde_json::from_str(LANGS[0].json).unwrap();
        let groups: BTreeSet<&str> = french.keys().filter_map(|k| k.split_once('.')).map(|k| k.0).collect();
        let mut used = BTreeSet::new();
        for source in sources {
            // Les morceaux entre guillemets qui ressemblent à « groupe.nom »
            for word in source.split('"') {
                let Some((group, name)) = word.split_once('.') else { continue };
                if groups.contains(group) && !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') { used.insert(word); }
            }
        }
        let missing: Vec<_> = used.iter().filter(|k| !french.contains_key(**k) && !k.ends_with(".txt") && !k.ends_with(".json")).collect();
        assert!(missing.is_empty(), "{missing:?}");
        let unused: Vec<_> = french.keys().filter(|k| !used.contains(k.as_str())).collect();
        assert!(unused.is_empty(), "textes jamais affichés : {unused:?}");
    }

    #[test]
    fn windows_language() {
        for (id, code) in [(0x040C, "fr"), (0x0C0C, "fr"), (0x0409, "en"), (0x0809, "en"), (0x040A, "es"), (0x0C0A, "es"), (0x080A, "es")] {
            assert_eq!(from_windows(id).map(|i| LANGS[i].code), Some(code), "{id:04x}");
        }
        // Allemand, italien : pas pris en charge, donc français
        assert_eq!(from_windows(0x0407), None);
        assert_eq!(from_windows(0x0410), None);
    }

    #[test]
    fn choice_is_remembered() {
        let dir = std::env::temp_dir().join(format!("g3-langue-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(saved(&dir), None);
        fs::create_dir_all(&dir).unwrap();
        for (i, lang) in LANGS.iter().enumerate() {
            fs::write(dir.join(FILE), lang.code).unwrap();
            assert_eq!(saved(&dir), Some(i));
        }
        fs::write(dir.join(FILE), "auto").unwrap();
        assert_eq!(saved(&dir), None);
    }
}
