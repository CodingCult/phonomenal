# Phonomenal

> audio synthesis

## Goals

- Be able to turn [IPA](https://en.wikipedia.org/wiki/International_Phonetic_Alphabet) into smooth audio.
- Can tweak different settings for the voice such as [pitch](https://en.wikipedia.org/wiki/Audio_frequency), [timbre](https://en.wikipedia.org/wiki/Timbre), etc.
- GUI for controls, as well as [spectrogram](https://en.wikipedia.org/wiki/Spectrogram), input IPA, tunable settings, and able to play the audio.
- Option to change the length of each [segment](https://en.wikipedia.org/wiki/Segment_(linguistics)).
- Voice settings are exportable to a file, and importable.

## Roadmap

- Begin testing GUI and audio synthesis by implementing a basic GUI:
    - Sine wave with pitch slider and spectrogram viewer
    - Replace sine wave with Rosenberg pulse
        - Rosenberg pulse has three phases: open, closing, closed. Ratios should be adjustable but it can be simply scaled to change pitch.

Main synthesis references:
- [https://www.fon.hum.uva.nl/david/ma_ssp/doc/Klatt-1980-JAS000971.pdf]


### Basic vowel synthesis
- Implement vowel synthesis by implementing F0, F1, F2, F3 frequencies as a filter
    - include a draggable vowel chart that alters F1 and F2 in real time
    - rounding slider which adjusts F1, F2, F3
- Include default vowel chart with positions of canonic vowel placements

### Basic consonant synthesis
Input could look like selecting the manner and place of articulation in dropdown

- Implement semivowels/approximants and nasals using the existing vowel structure
    - implement already existing ones from the vowel synth
    - alveolar approximant and rhotacized vowels
    - nasals with antiformants
    - voiced lateral approximants
        - with antiformants + sharper transition
- Implement fricative synthesis with voicing
- Implement trill/tap synthesis with voicing
- Implement stop synthesis with aspiration and voicing

- Then with changes in formant frequencies before and after consonants are articulated

### More advanced synthesis
- Whisper/voiceless approximants
- Implement creaky voice by changing Rosenberg pulse ratios
- Intonation and tone
- Clicks and ejectives

## Relevant topics needing study

- Frequency domain
- Acoustics
    - Resonators
- Phonetics

