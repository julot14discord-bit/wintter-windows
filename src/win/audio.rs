//! Fil audio : mélange la boîte à musique et les bruitages.

use super::Wnd;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;
use winter::music::{effect, render, Sfx, RATE, SONGS};
use windows_sys::Win32::Media::Audio::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub enum Cmd {
    Play(usize),
    Stop,
    Volume(f32),
    Sfx(Sfx),
}

/// Le morceau a changé (enchaînement automatique).
pub const WM_SONG: u32 = WM_APP + 5;

const N: usize = 1024;
const BUFS: usize = 4;

struct Out {
    h: HWAVEOUT,
    hdr: Vec<Box<WAVEHDR>>,
    _data: Vec<Box<[i16; N]>>,
}

impl Out {
    fn open() -> Option<Out> {
        unsafe {
            let f = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_PCM as u16,
                nChannels: 1,
                nSamplesPerSec: RATE,
                nAvgBytesPerSec: RATE * 2,
                nBlockAlign: 2,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut h: HWAVEOUT = std::mem::zeroed();
            if waveOutOpen(&mut h, WAVE_MAPPER, &f, 0, 0, CALLBACK_NULL) != 0 {
                return None;
            }
            let mut data: Vec<Box<[i16; N]>> = (0..BUFS).map(|_| Box::new([0; N])).collect();
            let hdr = data
                .iter_mut()
                .map(|d| {
                    let mut w: Box<WAVEHDR> = Box::new(std::mem::zeroed());
                    w.lpData = d.as_mut_ptr() as _;
                    w.dwBufferLength = (N * 2) as u32;
                    waveOutPrepareHeader(h, &mut *w, std::mem::size_of::<WAVEHDR>() as u32);
                    w.dwFlags |= WHDR_DONE;
                    w
                })
                .collect();
            Some(Out { h, hdr, _data: data })
        }
    }
}

impl Drop for Out {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.h);
            for w in &mut self.hdr {
                waveOutUnprepareHeader(self.h, &mut **w, std::mem::size_of::<WAVEHDR>() as u32);
            }
            waveOutClose(self.h);
        }
    }
}

pub fn run(rx: Receiver<Cmd>, ui: Wnd, mut vol: f32) {
    let mut out: Option<Out> = None;
    let mut song: Option<(usize, Vec<f32>, usize)> = None;
    let mut fx: Vec<(Rc<Vec<f32>>, usize)> = Vec::new();
    let mut bank: HashMap<u32, Rc<Vec<f32>>> = HashMap::new();
    let mut gain = vol;
    let mut silent = 0;
    loop {
        // Rien à jouer : on dort jusqu'à la prochaine commande.
        let c = if out.is_none() {
            match rx.recv() {
                Ok(c) => Some(c),
                Err(_) => return,
            }
        } else {
            match rx.recv_timeout(Duration::from_millis(8)) {
                Ok(c) => Some(c),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        };
        match c {
            Some(Cmd::Play(i)) => {
                let i = i % SONGS.len();
                song = Some((i, render(&SONGS[i]), 0));
            }
            Some(Cmd::Stop) => song = None,
            Some(Cmd::Volume(v)) => vol = v,
            Some(Cmd::Sfx(e)) => {
                if fx.len() < 10 && vol > 0.0 {
                    let b = bank.entry(e as u32).or_insert_with(|| Rc::new(effect(e))).clone();
                    fx.push((b, 0));
                }
            }
            None => {}
        }
        if out.is_none() && (song.is_some() || !fx.is_empty()) {
            out = Out::open();
            if out.is_none() {
                // Pas de carte son : on abandonne sans bruit.
                song = None;
                fx.clear();
                continue;
            }
        }
        let Some(o) = out.as_mut() else { continue };
        for w in &mut o.hdr {
            if w.dwFlags & WHDR_DONE == 0 {
                continue;
            }
            // Le tampon est rendu par Windows (WHDR_DONE) : on peut l'écrire.
            let buf = unsafe { std::slice::from_raw_parts_mut(w.lpData as *mut i16, N) };
            for s in buf.iter_mut() {
                gain += (vol - gain) * 0.002;
                let mut x = 0.0;
                if let Some((_, d, p)) = song.as_mut() {
                    x += d.get(*p).copied().unwrap_or(0.0) * 0.8;
                    *p += 1;
                }
                for (d, p) in fx.iter_mut() {
                    x += d.get(*p).copied().unwrap_or(0.0);
                    *p += 1;
                }
                // Saturation douce plutôt qu'écrêtage.
                let y = (x * gain * gain * 1.5).tanh();
                *s = (y * 32000.0) as i16;
            }
            fx.retain(|(d, p)| *p < d.len());
            if song.as_ref().is_some_and(|(_, d, p)| *p >= d.len()) {
                let i = (song.as_ref().map_or(0, |s| s.0) + 1) % SONGS.len();
                song = Some((i, render(&SONGS[i]), 0));
                unsafe { PostMessageW(ui.h(), WM_SONG, i, 0) };
            }
            w.dwFlags &= !WHDR_DONE;
            unsafe { waveOutWrite(o.h, &mut **w, std::mem::size_of::<WAVEHDR>() as u32) };
        }
        if song.is_none() && fx.is_empty() {
            silent += 1;
            if silent > 80 {
                out = None;
                silent = 0;
            }
        } else {
            silent = 0;
        }
    }
}
