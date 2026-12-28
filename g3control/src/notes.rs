//! Les notes de version. Elles viennent de CHANGEMENTS.md, le même fichier que les releases GitHub :
//! il est copié dans le logiciel à la compilation, donc elles se lisent sans Internet.
use crate::i18n;
use std::{fs, path::Path};

const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// La dernière version dont les notes ont été montrées, à côté des réglages mais hors du profil :
/// un profil importé d'un autre PC ne doit rien changer ici
const FILE: &str = "notes_vues.txt";

pub type Number = (u32, u32, u32);
/// « 3.6 » ou « 3.6.0 »
pub fn number(v: &str) -> Option<Number> {
    let mut parts = v.trim().split('.').map(|p| p.parse::<u32>().ok());
    let (major, minor) = (parts.next()??, parts.next()??);
    let patch = match parts.next() { Some(p) => p?, None => 0 };
    parts.next().is_none().then_some((major, minor, patch))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { New, Better, Fix, Speed, Look }
impl Kind {
    pub const ALL: [Kind; 5] = [Kind::New, Kind::Better, Kind::Fix, Kind::Speed, Kind::Look];
    fn key(self) -> &'static str {
        match self { Kind::New => "notes.new", Kind::Better => "notes.better", Kind::Fix => "notes.fix", Kind::Speed => "notes.speed", Kind::Look => "notes.look" }
    }
    pub fn title(self) -> &'static str { i18n::tr(self.key()) }
}

pub struct Item { pub title: &'static str, pub text: &'static str }
pub struct Release { pub name: &'static str, pub number: Number, pub groups: Vec<(Kind, Vec<Item>)>, pub remarks: Vec<&'static str> }

/// Les versions qui ont des notes, de la plus récente à la plus ancienne
pub fn all() -> Vec<Release> { parse(i18n::LANGS[i18n::active()].notes, i18n::active()) }
fn parse(text: &'static str, lang: usize) -> Vec<Release> {
    let mut list: Vec<Release> = Vec::new();
    let (mut inside, mut hidden, mut kind) = (false, false, None);
    for line in text.lines() {
        let line = line.trim();
        // Le mode d'emploi en tête de fichier est un commentaire
        if line.starts_with("<!--") { hidden = true; }
        if hidden { hidden = !line.ends_with("-->"); continue; }
        if let Some(rest) = line.strip_prefix("## ") {
            let name = rest.strip_prefix("Version ").map(str::trim);
            inside = false;
            kind = None;
            if let Some((name, number)) = name.and_then(|n| Some((n, number(n)?))) {
                list.push(Release { name, number, groups: Vec::new(), remarks: Vec::new() });
                inside = true;
            }
        } else if !inside || line.is_empty() {
        } else if let Some(title) = line.strip_prefix("### ") {
            kind = Kind::ALL.into_iter().find(|k| i18n::text_in(lang, k.key()) == title.trim());
        } else if let Some(release) = list.last_mut() {
            let Some(line) = line.strip_prefix("- ") else { release.remarks.push(line); continue };
            // « **Titre** : texte » en français, « **Title**: text » ailleurs
            let item = line.strip_prefix("**").and_then(|l| l.split_once("**")).and_then(|(t, rest)| Some((t, rest.trim_start().strip_prefix(':')?.trim()))).map_or(Item { title: "", text: line }, |(title, text)| Item { title, text });
            // Sans catégorie connue, la ligne reste visible dans les améliorations
            let kind = kind.unwrap_or(Kind::Better);
            match release.groups.iter_mut().find(|g| g.0 == kind) { Some(g) => g.1.push(item), None => release.groups.push((kind, vec![item])) }
        }
    }
    list.retain(|r| !r.groups.is_empty());
    list.sort_by(|a, b| b.number.cmp(&a.number));
    list
}

/// Au lancement : s'il y a des notes jamais montrées, la version à partir de laquelle les afficher
/// (elle non comprise). `new_install` : la présentation de départ n'est pas encore passée.
pub fn pending(dir: &Path, new_install: bool) -> Option<Number> { since(dir, new_install, CURRENT, &all()) }
fn since(dir: &Path, new_install: bool, current: &str, releases: &[Release]) -> Option<Number> {
    let now = number(current)?;
    let seen = fs::read_to_string(dir.join(FILE)).ok().and_then(|s| number(&s));
    // Déjà vues, ou retour à une version plus ancienne : rien
    if seen.map_or(false, |v| v >= now) { return None; }
    let from = match seen {
        Some(v) => v,
        // Première installation : la présentation suffit
        None if new_install => { mark(dir, current); return None; }
        // Version d'avant ce système : seulement les notes de la version installée
        None => releases.iter().map(|r| r.number).find(|&n| n < now).unwrap_or((0, 0, 0)),
    };
    if releases.iter().any(|r| r.number > from && r.number <= now) { return Some(from); }
    mark(dir, current);
    None
}
/// À appeler quand les notes sont à l'écran : elles ne reviendront plus
pub fn mark_seen(dir: &Path) { mark(dir, CURRENT) }
fn mark(dir: &Path, version: &str) {
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(dir.join(FILE), version);
}
/// La version installée
pub fn installed() -> Number { number(CURRENT).unwrap_or_default() }

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("g3-notes-{name}"));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn file_is_complete() {
        let list = all();
        // La version compilée doit avoir ses notes, sinon la fenêtre ne s'ouvrirait pas
        assert_eq!(list[0].number, installed(), "ajoute la version dans CHANGEMENTS.md");
        assert!(list.windows(2).all(|w| w[0].number > w[1].number));
        assert!(list.iter().flat_map(|r| &r.groups).flat_map(|g| &g.1).all(|i| !i.title.is_empty() && !i.text.is_empty()));
        assert_eq!(list.last().unwrap().name, "1.70");
    }

    /// Les notes traduites disent la même chose : mêmes versions, mêmes catégories, autant de lignes
    #[test]
    fn same_notes_in_every_language() {
        let shape = |i: usize| parse(i18n::LANGS[i].notes, i).iter()
            .map(|r| (r.number, r.groups.iter().map(|g| (Kind::ALL.iter().position(|k| *k == g.0), g.1.len(), g.1.iter().all(|x| !x.title.is_empty()))).collect::<Vec<_>>(), r.remarks.len()))
            .collect::<Vec<_>>();
        for i in 1..i18n::LANGS.len() { assert_eq!(shape(0), shape(i), "{}", i18n::LANGS[i].code); }
    }

    #[test]
    fn shown_once() {
        let list = all();
        // Nouvelle installation : rien, ni maintenant ni après
        let d = folder("new");
        assert_eq!(since(&d, true, "3.6.0", &list), None);
        assert_eq!(since(&d, false, "3.6.0", &list), None);
        // Déjà installé avant ce système : la version installée seulement, et plus après lecture
        let d = folder("old");
        assert_eq!(since(&d, false, "3.6.0", &list), Some((3, 5, 0)));
        mark(&d, "3.6.0");
        assert_eq!(since(&d, false, "3.6.0", &list), None);
        // Plusieurs versions sautées : toutes celles d'après la dernière lue
        let d = folder("skip");
        mark(&d, "3.3.0");
        assert_eq!(since(&d, false, "3.6.0", &list), Some((3, 3, 0)));
        // Retour en arrière : rien
        mark(&d, "9.0.0");
        assert_eq!(since(&d, false, "3.6.0", &list), None);
        // Version sans notes : rien
        let d = folder("none");
        mark(&d, "3.6.0");
        assert_eq!(since(&d, false, "3.6.1", &list), None);
    }
}
