//! Réduction du bruit de la voix envoyée à Discord. Des réseaux de neurones séparent la voix du
//! bruit, par tranches de 10 ms. Rien ne part sur Internet : tout est calculé sur ce PC.
//! - Léger : RNNoise (fondation Xiph, version Rust « nnnoiseless »), presque pas de processeur.
//! - Fort : DeepFilterNet 3 (version Rust « deep-filter-rt »), bien meilleur, plus gourmand.
//! Aucune commande n'est envoyée à la table ici.
use deep_filter_rt::tract::{DfParams, DfTract, RuntimeParams};
use ndarray::Array2;
use nnnoiseless::DenoiseState;
use std::{collections::VecDeque, time::{Duration, Instant}};

/// Les deux réseaux travaillent à 48 000 valeurs par seconde, par tranches de 10 ms
const RATE: u32 = 48_000;
const FRAME: usize = DenoiseState::FRAME_SIZE;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Strength { Light, Strong }
impl Strength {
    /// Niveau du bouton Bruit : 0 arrêt, 1 léger, 2 fort
    pub fn level(level: u8) -> Option<Strength> {
        match level { 0 => None, 1 => Some(Strength::Light), _ => Some(Strength::Strong) }
    }
}

/// Retire les grondements sous la voix (ventilateur, coups sur le bureau) : filtre passe-haut à 80 Hz
struct HighPass { x: [f32; 2], y: [f32; 2], b: [f32; 3], a: [f32; 2] }
impl HighPass {
    fn new() -> Self {
        let w = std::f32::consts::TAU * 80.0 / RATE as f32;
        let (sin, cos) = w.sin_cos();
        let alpha = sin * std::f32::consts::FRAC_1_SQRT_2;
        let a0 = 1.0 + alpha;
        let b = (1.0 + cos) / 2.0 / a0;
        HighPass { x: [0.0; 2], y: [0.0; 2], b: [b, -2.0 * b, b], a: [-2.0 * cos / a0, (1.0 - alpha) / a0] }
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1] - self.a[0] * self.y[0] - self.a[1] * self.y[1];
        self.x = [x, self.x[0]];
        // Les toutes petites valeurs ralentissent certains processeurs : elles valent zéro
        self.y = [if y.abs() < 1e-20 { 0.0 } else { y }, self.y[0]];
        y
    }
}

/// Changement de fréquence (44 100 ↔ 48 000 Hz, etc.) sans abîmer la voix : sinus cardinal fenêtré
struct Resampler { table: Vec<f32>, input: Vec<f32>, position: f64, step: f64 }
const TAPS: usize = 32;
const PHASES: usize = 256;
impl Resampler {
    fn new(from: u32, to: u32) -> Self {
        // En descendant, on coupe ce que la nouvelle fréquence ne peut pas porter
        let cut = (to as f64 / from as f64).min(1.0) * 0.95;
        let mut table = Vec::with_capacity(PHASES * TAPS);
        for p in 0..PHASES {
            let frac = p as f64 / PHASES as f64;
            let row = table.len();
            let mut sum = 0.0;
            for k in 0..TAPS {
                let t = k as f64 - (TAPS / 2 - 1) as f64 - frac;
                let sinc = if t == 0.0 { 1.0 } else { let a = std::f64::consts::PI * cut * t; a.sin() / a };
                let u = std::f64::consts::PI * t / (TAPS / 2) as f64;
                let value = sinc * (0.42 + 0.5 * u.cos() + 0.08 * (2.0 * u).cos());
                sum += value;
                table.push(value as f32);
            }
            for v in &mut table[row..] { *v = (*v as f64 / sum) as f32; }
        }
        Resampler { table, input: vec![0.0; TAPS / 2 - 1], position: 0.0, step: from as f64 / to as f64 }
    }
    fn run(&mut self, input: &[f32], mut out: impl FnMut(f32)) {
        self.input.extend_from_slice(input);
        while (self.position as usize) + TAPS <= self.input.len() {
            let at = self.position as usize;
            let phase = ((self.position - at as f64) * PHASES as f64) as usize;
            out(self.input[at..at + TAPS].iter().zip(&self.table[phase * TAPS..]).map(|(a, b)| a * b).sum());
            self.position += self.step;
        }
        let used = (self.position as usize).min(self.input.len());
        self.input.drain(..used);
        self.position -= used as f64;
    }
}

/// Le gros réseau et ses tampons, gardés d'une tranche à l'autre
struct Deep {
    net: DfTract,
    noisy: Array2<f32>,
    clean: Array2<f32>,
    /// Tranches de suite avec de la voix, et tranches restantes pendant lesquelles on considère que tu parles
    heard: u32,
    hold: u32,
}
impl Deep {
    fn new() -> Option<Deep> {
        // Le réseau n'abandonne une tranche que si la voix est vraiment introuvable
        let params = RuntimeParams::default_with_ch(1).with_thresholds(-30.0, 35.0, 35.0);
        let net = DfTract::new(DfParams::default(), &params).ok()?;
        (net.sr == RATE as usize && net.hop_size == FRAME).then(|| Deep { net, noisy: Array2::zeros((1, FRAME)), clean: Array2::zeros((1, FRAME)), heard: 0, hold: 0 })
    }
    fn frame(&mut self, input: &[f32], out: &mut [f32; FRAME]) {
        for (x, sample) in self.noisy.iter_mut().zip(input) { *x = *sample; }
        // `snr` : ce que le réseau entend de voix par rapport au bruit, en dB
        let Ok(snr) = self.net.process(self.noisy.view(), self.clean.view_mut()) else { out.copy_from_slice(input); return };
        // Pendant que tu parles, la coupe du bruit est limitée à 24 dB : la voix n'est pas mangée
        // par le clavier. Entre les phrases elle est totale.
        // Il faut 30 ms de voix de suite : une touche de clavier est trop courte pour compter
        self.heard = if snr > -8.0 { self.heard + 1 } else { 0 };
        if self.heard >= 3 { self.hold = 30; } else { self.hold = self.hold.saturating_sub(1); }
        self.net.set_atten_lim(if self.hold > 0 { 24.0 } else { 100.0 });
        for (o, x) in out.iter_mut().zip(self.clean.iter()) { *o = *x; }
    }
}

enum Engine { Light(Box<DenoiseState<'static>>, HighPass), Strong(Box<Deep>) }
impl Engine {
    fn light() -> Engine { Engine::Light(DenoiseState::new(), HighPass::new()) }
    fn frame(&mut self, input: &[f32], out: &mut [f32; FRAME]) {
        match self {
            Engine::Light(net, high) => {
                // Ce réseau attend des valeurs à l'échelle d'un son 16 bits
                let mut scaled = [0.0; FRAME];
                for (x, sample) in scaled.iter_mut().zip(input) { *x = high.run(*sample) * 32768.0; }
                net.process_frame(out, &scaled);
                for x in out.iter_mut() { *x /= 32768.0; }
            }
            Engine::Strong(deep) => deep.frame(input, out),
        }
    }
}

/// Nettoie la voix bloc par bloc, en rendant toujours autant de valeurs qu'elle en reçoit
pub struct Cleaner {
    pub strength: Strength,
    /// Levé si ce PC ne suit pas le niveau fort : le léger a pris sa place
    pub too_slow: bool,
    engine: Engine,
    up: Option<Resampler>,
    down: Option<Resampler>,
    /// Son à 48 000 Hz en attente d'une tranche complète
    pending: Vec<f32>,
    /// Son nettoyé, à la fréquence du micro, pas encore rendu
    ready: VecDeque<f32>,
    /// Plus fort niveau entendu récemment, et grossissements des tranches encore dans le réseau
    level: f32,
    gains: VecDeque<f32>,
    /// Temps de calcul et nombre de tranches depuis la dernière vérification
    spent: Duration,
    frames: u32,
}
impl Cleaner {
    pub fn new(rate: u32, strength: Strength) -> Self {
        let resample = rate != RATE;
        // Avance de silence : le temps de remplir la première tranche
        let delay = if resample { (FRAME as u64 * rate as u64).div_ceil(RATE as u64) as usize + TAPS * 2 } else { FRAME };
        let mut too_slow = false;
        let engine = match strength {
            Strength::Light => Engine::light(),
            Strength::Strong => match Deep::new() { Some(deep) => Engine::Strong(Box::new(deep)), None => { too_slow = true; Engine::light() } },
        };
        Cleaner {
            strength, too_slow, engine,
            up: resample.then(|| Resampler::new(rate, RATE)), down: resample.then(|| Resampler::new(RATE, rate)),
            pending: Vec::with_capacity(FRAME * 2), ready: std::iter::repeat(0.0).take(delay).collect(),
            level: 0.0, gains: std::iter::repeat(1.0).take(if strength == Strength::Strong && !too_slow { 3 } else { 1 }).collect(),
            spent: Duration::ZERO, frames: 0,
        }
    }
    /// Un micro réglé bas donne une voix que les réseaux prennent pour du silence : elle est
    /// grossie avant eux, puis remise à sa taille après. Le volume final ne change pas.
    fn frame(&mut self, at: usize, out: &mut [f32; FRAME]) {
        let mut input = [0.0; FRAME];
        for (x, sample) in input.iter_mut().zip(&self.pending[at..at + FRAME]) { *x = if sample.is_finite() { *sample } else { 0.0 }; }
        let peak = input.iter().fold(0.0f32, |top, x| top.max(x.abs()));
        self.level = peak.max(self.level * 0.998);
        let gain = 1.0 / self.level.clamp(0.01, 1.0);
        for x in input.iter_mut() { *x *= gain; }
        // Le réseau rend le son avec une à trois tranches de retard : on retire le grossissement
        // que cette tranche-là avait reçu
        self.gains.push_back(gain);
        let gain = self.gains.pop_front().unwrap_or(1.0);
        self.engine.frame(&input, out);
        for x in out.iter_mut() { *x /= gain; }
    }
    /// `block` : voix seule, entre -1 et 1, à la fréquence du micro. Remplacée par la voix nettoyée.
    pub fn process(&mut self, block: &mut [f32]) {
        match &mut self.up {
            Some(up) => { let pending = &mut self.pending; up.run(block, |x| pending.push(x)); }
            None => self.pending.extend_from_slice(block),
        }
        let started = Instant::now();
        let mut done = 0;
        while done + FRAME <= self.pending.len() {
            let mut out = [0.0; FRAME];
            self.frame(done, &mut out);
            done += FRAME;
            self.frames += 1;
            match &mut self.down {
                Some(down) => { let ready = &mut self.ready; down.run(&out, |x| ready.push_back(x)); }
                None => self.ready.extend(out),
            }
        }
        self.pending.drain(..done);
        self.spent += started.elapsed();
        // Sur 3 secondes de voix : si le calcul prend plus de 70 % du temps, la voix se hacherait
        if self.frames >= 300 {
            if matches!(self.engine, Engine::Strong(_)) && self.spent > Duration::from_millis(7) * self.frames {
                (self.engine, self.too_slow) = (Engine::light(), true);
                self.gains.truncate(1);
            }
            (self.spent, self.frames) = (Duration::ZERO, 0);
        }
        for x in block.iter_mut() { *x = self.ready.pop_front().unwrap_or(0.0); }
    }
}

/// Une seule voie à partir d'un son à plusieurs voies entrelacées. Une voie vide (micro livré
/// sur un seul côté) n'est pas comptée : la voix garde son volume.
pub fn mono(data: &[f32], channels: usize, out: &mut Vec<f32>) {
    out.clear();
    let channels = channels.max(1);
    if channels == 1 { out.extend_from_slice(data); return; }
    let mut energy = [0.0f32; 8];
    let used = channels.min(8);
    for frame in data.chunks_exact(channels) { for c in 0..used { energy[c] += frame[c] * frame[c]; } }
    let top = energy.iter().copied().fold(0.0, f32::max);
    let keep: [bool; 8] = std::array::from_fn(|c| c < used && energy[c] >= top * 0.01);
    let count = keep.iter().filter(|k| **k).count().max(1) as f32;
    for frame in data.chunks_exact(channels) { out.push((0..used).filter(|&c| keep[c]).map(|c| frame[c]).sum::<f32>() / count); }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    /// Souffle de ventilateur reproductible : surtout des graves et des médiums
    pub(crate) fn hiss(n: usize) -> Vec<f32> {
        let (mut seed, mut low) = (12345u32, 0.0f32);
        (0..n).map(|_| {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            low = 0.85 * low + 0.15 * (((seed >> 8) % 20001) as f32 / 10_000.0 - 1.0);
            low * 0.3
        }).collect()
    }
    fn rms(x: &[f32]) -> f32 { (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt() }
    /// Passe `x` par blocs de tailles irrégulières, comme un vrai micro
    fn run(c: &mut Cleaner, x: &[f32]) -> Vec<f32> {
        let mut out = x.to_vec();
        let (mut at, mut seed) = (0, 7usize);
        while at < out.len() {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let end = (at + 1 + (seed >> 8) % 1500).min(out.len());
            c.process(&mut out[at..end]);
            at = end;
        }
        out
    }
    /// Baisse du bruit en dB, une fois le réseau calé (après 2 secondes)
    fn lowered(strength: Strength, rate: u32) -> f32 {
        let x = hiss(rate as usize * 5);
        let mut c = Cleaner::new(rate, strength);
        let out = run(&mut c, &x);
        assert_eq!(out.len(), x.len());
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        20.0 * (rms(&x[rate as usize * 2..]) / rms(&out[rate as usize * 2..]).max(1e-9)).log10()
    }
    #[test]
    fn le_bruit_baisse_a_toutes_les_frequences() {
        for rate in [16_000, 44_100, 48_000, 96_000] {
            let (light, strong) = (lowered(Strength::Light, rate), lowered(Strength::Strong, rate));
            println!("{rate} Hz : léger -{light:.1} dB, fort -{strong:.1} dB");
            // Un bruit fabriqué trompe plus le réseau léger qu'un vrai bruit (mesuré à part :
            // ventilateur, aspirateur, clavier baissent de 28 à 49 dB à toutes les fréquences)
            assert!(light > 5.0, "léger à {rate} Hz : {light}");
            assert!(strong > 20.0, "fort à {rate} Hz : {strong}");
        }
    }
    #[test]
    fn le_silence_reste_silencieux_et_les_valeurs_folles_sont_ignorees() {
        for strength in [Strength::Light, Strength::Strong] {
            let mut c = Cleaner::new(48_000, strength);
            assert!(run(&mut c, &[0.0; 48_000]).iter().all(|v| v.abs() < 1e-3));
            let mut bad = hiss(48_000);
            for i in (0..bad.len()).step_by(997) { bad[i] = f32::NAN; bad[i / 2] = f32::INFINITY; }
            assert!(run(&mut c, &bad).iter().all(|v| v.is_finite()));
            // Après les valeurs folles, le nettoyage marche toujours
            let out = run(&mut c, &hiss(48_000 * 6));
            let left: Vec<f32> = out.chunks(48_000).map(rms).collect();
            println!("{strength:?} après les valeurs folles, souffle restant par seconde : {left:?}");
            // Pas abîmé : comme un nettoyage qui n'a jamais vu de valeur folle, ou au moins 20 dB sous le bruit
            let fresh = rms(&run(&mut Cleaner::new(48_000, strength), &hiss(48_000 * 6))[48_000 * 5..]);
            assert!(out.iter().all(|v| v.is_finite()) && left[5] < (fresh * 2.0).max(rms(&hiss(48_000)) * 0.1), "{strength:?} {left:?} {fresh}");
        }
    }
    /// Une voix imitée : harmoniques d'une note qui bouge, façonnées comme des voyelles, par syllabes
    fn vowels(n: usize) -> Vec<f32> {
        let mut phase = 0.0f32;
        (0..n).map(|i| {
            let t = i as f32 / 48_000.0;
            let note = 130.0 + 25.0 * (t * 2.3).sin() + 6.0 * (t * 11.0).sin();
            phase += std::f32::consts::TAU * note / 48_000.0;
            let (f1, f2) = if (t * 1.7).fract() < 0.5 { (700.0, 1200.0) } else { (350.0, 2200.0) };
            let near = |f: f32, at: f32, wide: f32| (-((f - at) / wide).powi(2)).exp();
            let sum: f32 = (1..30).map(|h| { let f = note * h as f32; (near(f, f1, 150.0) + 0.6 * near(f, f2, 200.0) + 0.02) * (phase * h as f32).sin() }).sum();
            let syllable = ((t * 3.5).fract() * std::f32::consts::PI).sin().powf(0.6);
            0.12 * sum * syllable
        }).collect()
    }
    /// Un micro réglé très bas n'est pas pris pour du silence : la voix ressort comme à volume fort
    #[test]
    fn une_voix_basse_n_est_pas_coupee() {
        let x = vowels(48_000 * 6);
        for strength in [Strength::Light, Strength::Strong] {
            let mut kept = |k: f32| {
                let small: Vec<f32> = x.iter().map(|v| v * k).collect();
                rms(&run(&mut Cleaner::new(48_000, strength), &small)[48_000..]) / rms(&small[48_000..])
            };
            let (loud, quiet) = (kept(1.0), kept(0.005));
            println!("RESULTAT {strength:?} : voix gardée {:.0} % à volume normal, {:.0} % à volume très bas", loud * 100.0, quiet * 100.0);
            assert!((quiet - loud).abs() < 0.15 * loud.max(0.1), "{strength:?} {loud} {quiet}");
        }
    }
    #[test]
    fn niveaux_du_bouton_bruit() {
        assert_eq!((Strength::level(0), Strength::level(1), Strength::level(2), Strength::level(9)), (None, Some(Strength::Light), Some(Strength::Strong), Some(Strength::Strong)));
    }
    #[test]
    fn plusieurs_voies_en_une() {
        let mut out = Vec::new();
        mono(&[0.5, 0.5, -0.2, -0.2], 2, &mut out);
        assert_eq!(out, [0.5, -0.2]);
        // Micro livré sur la seule voie de gauche : la voix n'est pas divisée par deux
        mono(&[0.5, 0.0, -0.2, 0.0], 2, &mut out);
        assert_eq!(out, [0.5, -0.2]);
        mono(&[0.3, 0.1], 1, &mut out);
        assert_eq!(out, [0.3, 0.1]);
        mono(&[0.0; 4], 2, &mut out);
        assert_eq!(out, [0.0, 0.0]);
    }
    /// Temps de calcul sur cette machine, à lire dans le journal des essais
    #[test]
    fn temps_de_calcul() {
        let x = hiss(48_000 * 20);
        for strength in [Strength::Light, Strength::Strong] {
            let mut c = Cleaner::new(48_000, strength);
            let t = Instant::now();
            run(&mut c, &x);
            let part = t.elapsed().as_secs_f32() / 20.0 * 100.0;
            println!("RESULTAT {strength:?} : {part:.1} % d'un coeur");
            assert!(!c.too_slow && part < 60.0, "{strength:?} {part}");
        }
    }
}
