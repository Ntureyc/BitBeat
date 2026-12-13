# Recording sources and permissions

Reviewed 13 December 2026. The app bundles catalog metadata. Audio comes directly from the listed sources.

## Quran and spiritual audio

[MP3Quran v4](https://docs.mp3quran.net/) supplies recitations, reading styles, text, chapter files and ayah timing. Its [usage statement](https://www.mp3quran.net/privacy-en.html) permits developers to use links and copy materials from the site. Saut uses this permission for playback and offline copies. It does not assign its own license to these recordings.

- [Surahs](https://api.mp3quran.net/v4/surahs?locale=en) are indexed in English, Arabic and Bengali. The [recitations](https://api.mp3quran.net/v4/recitations?locale=en&all=true) seed contains 300 entries from catalog version 18. The app fetches the current localized index, paginates locally and uses cached results or a built-in snapshot during outages.
- [Radio](https://api.mp3quran.net/v4/radios?locale=en) channels 135, 136, 175 and 140 provide morning and evening adhkar, stories and biography. They are streamed live only.
- [Al-Tabari tafsir](https://api.mp3quran.net/v4/tafsirs/1/items?all=true) includes 307 Arabic lectures. Verse boundaries and text come from the provider's timing or matching text edition. The player does not estimate missing timestamps.

## Voices

The [Nasheed Directory](https://nasheed.lomeyo.com/), [its source and rubric](https://github.com/lomeyollc/nasheed-directory) and the [public voice-only API](https://nasheed.lomeyo.com/api/public/v1/tracks?instrumentation=voice_only) provide the following recordings. The directory uses automated vocal classification. It does not establish human or religious certification. The [allowlist](src/data/voices.json) stores the credited artist, source, attribution, license, evidence URLs and SHA-256 per track. The source metadata and file checksums were checked separately. Ownership claims come from the credited sources.

| Work | Creator and source | License |
| --- | --- | --- |
| Dua Mango | [Nazeer Nadir](https://archive.org/details/DuaMango) | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) |
| Hamd | [Abdul Haseeb Khan](https://archive.org/details/ABDULKHANHAMD) | [CC BY 2.5](https://creativecommons.org/licenses/by/2.5/) |
| The Adhan, Muslim Call to Prayer | [Aaqib Azeez, Atcovi on Wikimedia Commons](https://commons.wikimedia.org/wiki/File:The_Adhan_-_Muslim_Call_to_Prayer_-_Aaqib_Azeez.mp3) | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) |

Saut uses the supplied versions without edits. The adhan is listed under Duas & adhkar. Preserve attribution when sharing copies. Adaptations of the CC BY-SA work require a compatible share-alike license.

### Optional object storage

For Cloudflare R2 or another HTTPS object store, place authorized copies of the exact listed vocal files at `<base>/<sha256>.mp3` with audio/mpeg content type. Publish the corresponding credits. Set the build variable `SAUT_VOICE_MIRROR` to the public HTTPS base URL before compiling the native host. Only eligible vocal downloads use the mirror. Streaming continues to use the original source. The app validates the digest before saving. Never include credentials in this URL.

## Podcasts

[Read Alfurqan](https://www.readalfurqan.com/) by Hashem Nabil. The [publisher feed](https://feeds.simplecast.com/HL9g21kR) identifies the show as [CC BY-ND 4.0](https://creativecommons.org/licenses/by-nd/4.0/). The seven [selected episodes](src/data/podcasts.json) play directly from the original enclosure URLs. Saut does not edit, mirror or offer downloads of these episodes.

## Corrections and removal

[Open an issue](https://github.com/Ntureyc/saut/issues/new) with the recording title, source and concern. Do not post private documents or contact information. Remove disputed entries pending review. Review new entries individually before adding them.
