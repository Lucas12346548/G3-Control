# Ajoute des traces à une copie de travail, pour l'essai des langues seulement : textes coupés par « … »
# et place des onglets et des boutons de langue. Jamais utilisé pour la version publiée.
def sub(path, old, new):
    s = open(path, encoding='utf-8').read()
    assert s.count(old) == 1, (path, old)
    open(path, 'w', encoding='utf-8').write(s.replace(old, new))

U = 'g3control/src/ui.rs'
sub(U, '    let rect = anchor.anchor_rect(Rect::from_min_size(pos, galley.size()));\n',
    '''    if galley.elided { trace("G3_TRONQUE", text, true); }
    let rect = anchor.anchor_rect(Rect::from_min_size(pos, galley.size()));
''')
sub(U, '/// Texte centré sur deux lignes au plus\n', '''fn trace(variable: &str, line: &str, append: bool) {
    use std::io::Write;
    let Ok(file) = std::env::var(variable) else { return };
    let Ok(mut f) = std::fs::OpenOptions::new().create(true).write(true).append(append).truncate(!append).open(file) else { return };
    let _ = writeln!(f, "{line}");
}
/// Texte centré sur deux lignes au plus
''')
sub(U, '    // Le clic d\'abord : la pastille',
    '''    trace("G3_NAV", &places.iter().map(|p| format!("{} ", p.center().x as i32)).collect::<String>(), false);
    // Le clic d'abord : la pastille''')
sub('g3control/src/ui/lang.rs', '        let on = i18n::active() == i;\n', '''        super::trace("G3_POS", &format!("{} {} {}", lang.code, tile.center().x as i32, tile.center().y as i32), true);
        let on = i18n::active() == i;
''')
sub('g3control/src/ui/lang.rs', '    let mut on = follow;\n',
    '''    super::trace("G3_POS", &format!("suivre 0 {}", ui.cursor().min.y as i32 + 29), true);
    let mut on = follow;
''')
