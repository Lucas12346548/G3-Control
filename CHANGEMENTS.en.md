# Changes

<!--
English version of CHANGEMENTS.md: same versions, same categories, same number of lines.
-->

## Version 3.7
### New
- **Three languages**: French, English and Spanish. G3 Control uses the Windows language, otherwise French.
- **Language section**: in Settings, you see the language in use, pick one or go back to the Windows one. The change is immediate.
- **Installer**: it shows in the three languages too.
### Interface
- **Window title**: "G3 Control · Mix", the same in every language.

The mixer, the faders, the USB commands and your saved settings do not change.

## Version 3.6
### New
- **What's new window**: after an update, it opens once and explains what changed.
- **Update history**: in Settings, under Updates, you can read the notes of every version, even without Internet.
### Improvements
- **Crash trace**: the reason is written in the journal_hid.txt file.
### Fixes
- **Menu near the clock**: it says "Mute sounds", like the rest of the app.
### Performance
- **Window open but not active**: when you are in another window, G3 reads the mixer and the volumes less often.
- **Discord**: Discord's state is only checked on the Soundboard page, which shows it.
### Interface
- **Click animations**: a ring starts from the button, the muted track or the starting pad, then fades.
- **Page change**: a line of light runs under the header.

The mixer, the faders, the USB commands and your saved settings do not change.

## Version 3.5
### Performance
- **One redraw per page**: changing page redraws the window only once, instead of about ten times before.
- **Welcome tour**: it no longer redraws all the time.
### Interface
- **Apple-style animations removed**: no more springs, sliding pages and blocks, rings or pad equalizer.
- **New light animations**: the tab pill, the switches and hover. Only the small element you touch moves.
- **Theme and mixer photo**: they change at once, without a fade.

The mixer, the faders, the USB commands and your saved settings do not change.

## Version 3.4
### Performance
- **Drawing twice as fast**: during page changes and animations (measured: 12.9 ms then 6.4 ms per frame).
- **Background computed once**: it is then copied. The open window takes about 3 MB more, given back when closed.
### Interface
- **Page change**: the blocks slide and only the text fades in.

The mixer, the faders, the USB commands and your saved settings do not change.

## Version 3.3
### Performance
- **Sound levels**: a moving level only redraws the page that shows it, 15 times per second at most, and twice per second when the window is not active.
- **Memory given back**: also when the window stays open unused (inactive, or 8 seconds without mouse or keyboard).
### Fixes
- **Page change**: no more empty page for one frame, all blocks arrive together.
- **Hover**: no more bouncing or shaking text.
- **Tabs and settings**: their names stay readable while the pill slides.

The mixer, the faders, the USB commands and your saved settings do not change.

## Version 3.2
### Improvements
- **Soundboard page redone**: three cards with their title, bigger colored pads, clearer sliders and lists.
- **Menu near the clock**: simpler and without the buggy effects. The Lights part stays in the RGB page.
### Fixes
- **Your voice volume**: your mic track shows the same number as the Soundboard page.
- **Sound names**: names that are too long fit on one line.
### Interface
- **Spring animations**: they start fast, settle gently and follow your mouse without jerks. Waves and reflections are removed.

The mixer, the faders, the USB commands and your saved settings do not change.

## Version 3.1
### New
- **17 new themes**: 23 in total, with Neon, Cyberpunk, Lava, Ocean, Gold, Galaxy, Matrix and more.
### Interface
- **Header and buttons**: each theme has its gradient and a background with touches of light.
- **Page change**: the blocks arrive one after another, from the side of the chosen page.
- **Click and hover**: a wave starts from the clicked button, hovered buttons lift with a glow.
- **Mute and pads**: Mute sends a red ring, a playing pad glows and shows a small equalizer.

The mixer, the faders, the USB commands and your saved settings do not change.

## Version 3.0
### New
- **3D RGB page**: the mixer (3D view or top view) changes with your settings. Ring, Pads, Mute, Mix and Keys tabs.
- **G3 theme**: in the logo colors, chosen by default. The Midnight theme is replaced by Dark.
### Improvements
- **Mixer page**: the 4 tracks, their volume, their Mute, the 4 pads, Noise and Monitoring in one place.
- **Tidy settings**: in 5 categories, Startup, Appearance, G3 mixer, Updates and PC usage.
### Performance
- **No redraw at rest**: measured on Windows Server 2025 without a mixer, window closed 0.7 MB and 0% processor.
### Interface
- **All new interface**: in the logo colors, with short animations.

The mixer, the faders, the USB commands and your saved settings do not change.

## Version 2.7
### Improvements
- **Mic volume**: G3 holds back the peaks of your voice and sets the virtual cable to 100%. In testing, a quiet voice comes out about 8 times louder at 970% than at 100%.
- **Level received by Discord**: a bar under the mic volume. G3 warns if Discord listens to your mic instead of the cable.
### Performance
- **Window closed, voice on**: about 40% less processor and 0.7 MB of memory on average (measured on Windows Server 2025 without a mixer).

The mixer, the faders and the USB commands do not change.

## Version 2.6
### New
- **Menu near the clock**: on right-click, the four sounds, track mute, lights, game mode and update.
- **Welcome tour**: on first install, with the theme choice and a "Skip" button.
- **Six themes**: Dark, Midnight, Violet, Light, Sakura, Mint.
- **Game mode**: a full screen game on the same screen closes the G3 window.
### Performance
- **Memory without a window**: less than 1 MB (measured on Windows Server 2025 without a mixer).

The mixer, the faders and the USB commands do not change.

## Version 2.5
### New
- **Link button on each track**: it sends the track sound into your mic through the virtual cable. It follows the track volume and is cut by Mute.

The mixer, the faders and the USB commands do not change. Tested on Windows Server 2025.

## Version 2.4
### Improvements
- **Soundboard and Settings pages**: they are redone. "Mute soundboard" is now called "Mute sounds".
### Performance
- **Memory**: with the window closed, the app gives its memory back to Windows.

The mixer, the faders and the USB commands do not change.

## Version 2.3
### New
- **Automatic update turned on**: this version is signed. Install it by hand once, the next ones are offered inside the app.

## Version 2.2
### New
- **Automatic update**: an "Install" button appears when a version comes out. The app downloads, checks the signature, installs then reopens.

The mixer, the faders and the USB commands do not change.

## Version 2.1
### New
- **Profile in one file**: "Export" creates MonG3.g3profil (settings, lights, mic volume, sounds) to copy to a USB stick. "Import" loads it on another PC.
### Fixes
- **Sound deleted from the PC**: it no longer blocks exporting the rest.
### Performance
- **Memory**: with the window closed, the app list is only read again when Windows reports a new sound, or once a minute.

The USB commands do not change.

## Version 2.0
### Improvements
- **Mic volume up to 1000%**: 150% before. It acts on the voice sent to Discord through the virtual cable. A voice pushed hard can distort.

The USB commands do not change.

## Version 1.99
### New
- **Mic of your choice on a track**: the fader sets its volume, the Mute button cuts it, on screen and on the mixer.
### Fixes
- **Removed mic**: a mic removed from a muted track gets its sound back.
- **Playing sound**: it is no longer cut when the app retries opening the mic.
- **Mixer or mic unplugged**: sound reopens by itself.
- **Start with Windows**: the check in the menu near the clock follows the window setting.
- **Memory log**: it starts over when full instead of stopping.
- **Protected profile**: it can no longer be half written if the PC shuts down.
- **Remove button**: it also stops the pad's sound.
### Performance
- **Memory**: the Windows audio objects are kept, and the device list is only read again when a device changes.

The USB commands do not change.

## Version 1.98
### New
- **No key**: each pad's key menu offers it. The pad still works on screen and on the mixer.

The USB commands do not change.

## Version 1.97
### New
- **Stop a sound**: a second press on a pad while playing stops its sound. The other pads keep going.

The USB commands do not change. Press on the mixer NOT tested.

## Version 1.96
### New
- **Pad color on the mixer**: the chosen color shows, with the 8 colors of the G3.

The other USB commands do not change, Mute included. Colors on the mixer NOT tested: check on the G3.

## Version 1.95
### Fixes
- **Virtual cable recognized**: also when Windows names it "Speakers (VB-Audio Virtual Cable)".
- **Sound output**: if the cable is the Windows sound output, G3 Control puts the headphones back.
- **My headphones**: the list no longer offers the cable. The first time, voice and headphone monitoring are turned on.

The USB commands do not change. Change of default devices NOT tested on Windows.

## Version 1.94
### New
- **Automatic soundboard**: when the cable is there, mic and headphones are picked alone and the voice is mixed.
- **Default mic**: the cable becomes the Windows mic while G3 Control runs. Quitting gives back the real mic.
### Improvements
- **Blocked mic message**: a clear message when Windows blocks access to the mic.

The USB commands do not change. Change of default mic NOT tested on Windows.

## Version 1.93
### Interface
- **New logo**: file, window, taskbar, near the clock, menu and installer.
- **Blue colors**: in the app and the installer.

The USB commands do not change.

## Version 1.92
### Improvements
- **Virtual cable with the installer**: VB-CABLE is set up along with G3 Control, if missing. You need Internet and a restart.

The USB commands do not change. VB-CABLE install NOT tested on Windows.

## Version 1.91
### New
- **Install the virtual cable**: a button on the Soundboard page downloads VB-CABLE from the official site and starts its setup.
### Improvements
- **Mic choice**: it turns on "Mix my voice". The cable is not in the mic list.

The USB commands do not change. Download and install NOT tested on Windows.

## Version 1.90
### New
- **Reduce animations**: an option in Settings.
### Improvements
- **Empty pad**: a click opens the sound choice.
- **Taskbar**: minimizing the window keeps it in the taskbar.
### Performance
- **New display engine**: it draws with the processor and only redraws the areas that change.
- **Window closed**: it is destroyed when the app goes near the clock.
### Interface
- **New interface**: real app icons, red Mute with crossed mic, tooltips in French.
- **Animations**: fader, sound level, buttons, pads and page change.

Tested under Wine (Linux), NOT tested on Windows or on the G3.

## Version 1.80
### New
- **Mute light**: on by default, track by track.
### Fixes
- **Active button color**: with "Blue" chosen, active tracks lit up red.

Not tested on the mixer or on Windows.

## Version 1.70
### Improvements
- **Light check**: guided in Settings, in 6 steps, with the result in journal_hid.txt. The lights are off by default.
### Performance
- **Memory**: minimizing the window frees the interface, like the close button.

Compiled, NOT tested on Windows or on the G3.
