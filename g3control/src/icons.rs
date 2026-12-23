//! Icône d'une application, lue dans son fichier .exe
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Retourne (côté, pixels RGBA) ou rien si le fichier n'a pas d'icône
pub fn exe_icon(path: &str, side: i32) -> Option<(usize, Vec<u8>)> {
    let wide: Vec<u16> = path.encode_utf16().collect();
    let mut name = [0u16; 260];
    if wide.len() >= name.len() { return None; }
    name[..wide.len()].copy_from_slice(&wide);
    let mut icon = [HICON::default()];
    unsafe {
        let n = PrivateExtractIconsW(&name, 0, side, side, Some(&mut icon), None, 0);
        if n == 0 || n == u32::MAX || icon[0].is_invalid() { return None; }
        let pixels = read(icon[0], side);
        let _ = DestroyIcon(icon[0]);
        pixels.map(|p| (side as usize, p))
    }
}
unsafe fn read(icon: HICON, side: i32) -> Option<Vec<u8>> {
    let mut info = ICONINFO::default();
    GetIconInfo(icon, &mut info).ok()?;
    let dc = GetDC(None);
    let mut header = BITMAPINFO::default();
    header.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: side, biHeight: -side, biPlanes: 1, biBitCount: 32, ..Default::default() };
    let len = (side * side * 4) as usize;
    let mut color = vec![0u8; len];
    let ok = GetDIBits(dc, info.hbmColor, 0, side as u32, Some(color.as_mut_ptr() as *mut _), &mut header, DIB_RGB_COLORS);
    // Vieille icône sans transparence : on se sert du masque
    if color.chunks_exact(4).all(|p| p[3] == 0) {
        let mut mask = vec![0u8; len];
        GetDIBits(dc, info.hbmMask, 0, side as u32, Some(mask.as_mut_ptr() as *mut _), &mut header, DIB_RGB_COLORS);
        for (p, m) in color.chunks_exact_mut(4).zip(mask.chunks_exact(4)) { p[3] = if m[0] == 0 { 255 } else { 0 }; }
    }
    ReleaseDC(None, dc);
    let _ = DeleteObject(info.hbmColor);
    let _ = DeleteObject(info.hbmMask);
    if ok == 0 { return None; }
    for p in color.chunks_exact_mut(4) { p.swap(0, 2); }
    Some(color)
}
