use crate::youtube::{
    clean_music_title, is_official_audio_title, strip_topic_suffix, SearchResultItem,
};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct RelatedRawHit {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub duration: Option<f64>,
    pub is_live: bool,
    pub is_topic_channel: bool,
    pub is_verified_artist: bool,
    pub view_count: Option<u64>,
    pub from_mix: bool,
    pub from_sidebar: bool,
    pub from_anchor_mix: bool,
    pub from_tag_search: bool,
    pub mix_rank: usize,
}

#[derive(Debug, Clone)]
pub struct TagSample {
    pub channel: String,
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct DiscoverOptions<'a> {
    pub strict_mode: bool,
    pub tags: &'a [String],
    pub avoid_artists: &'a [String],
    pub seed_title: Option<&'a str>,
    pub seed_artist: Option<&'a str>,
}

/// Dedicated ranking, deduplication & diversity engine for Discover (`Descubrir`) radio playlists.
/// Completely decoupled from HTTP transport (`youtube.rs`) and regular search ranking (`search_ranker.rs`).
pub struct DiscoverRanker;

impl DiscoverRanker {
    /// Rejects typical non-music / low-quality upload noise from Discover recommendations.
    pub fn is_non_music_junk_title(title: &str, allow_long_form: bool) -> bool {
        let lower = title.to_lowercase();
        const JUNK_PHRASES: &[&str] = &[
            "reaction",
            "reacción",
            "reaccion",
            "tutorial",
            "karaoke",
            "instrumental",
            "backing track",
            "no vocals",
            "no vocal",
            "minus one",
            "sing along",
            "off vocal",
            "how to play",
            "guitar lesson",
            "piano lesson",
            "drum lesson",
            "vocal coach",
            "behind the scenes",
            "making of",
            "interview",
            "entrevista",
            "howard stern",
            "stern show",
            "tonight show",
            "late show",
            "late night with",
            "jimmy fallon",
            "jimmy kimmel",
            "ellen show",
            "live on the",
            "live lounge",
            "medley",
            "mashup",
            "megamix",
            "songs in ",
            "album review",
            "track review",
            "top 10",
            "top 20",
            "full album",
            "álbum completo",
            "album completo",
            "1 hour",
            "1 hora",
            "2 hours",
            "3 hours",
            "10 hours",
            "sped up",
            "speed up",
            "slowed + reverb",
            "slowed and reverb",
            "nightcore",
            "8d audio",
            "8d music",
            "megamix",
            "nonstop mix",
            "non-stop mix",
            "playlist mix",
        ];
        if JUNK_PHRASES.iter().any(|p| lower.contains(p)) {
            return true;
        }
        if !allow_long_form && (lower.contains("podcast") || lower.contains("audiobook")) {
            return true;
        }
        false
    }

    /// Filters out channels dedicated to karaoke backing tracks or spoken TV/radio talk shows.
    pub fn is_non_music_junk_channel(channel: &str) -> bool {
        let lower = channel.to_lowercase();
        const JUNK_CHANNELS: &[&str] = &[
            "karaoke",
            "karafun",
            "sing king",
            "howard stern",
            "tonight show",
            "late show",
            "jimmy fallon",
            "jimmy kimmel",
            "ellen show",
        ];
        JUNK_CHANNELS.iter().any(|p| lower.contains(p))
    }

    /// Detects duplicate alternate versions of the same song
    /// (e.g. `SANTOS BRAVOS "0%" DEBUT VISUALIZER` vs `SANTOS BRAVOS “0%” Official MV`,
    /// `Stand By Me (Lirik) - Oasis` vs `Oasis - Stand By Me`).
    pub fn are_duplicate_titles(title_a: &str, title_b: &str) -> bool {
        let ta = canonical_song_tokens(title_a);
        let tb = canonical_song_tokens(title_b);
        if ta.is_empty() || tb.is_empty() {
            return false;
        }
        // Exact canonical word-set equality (order-independent, whole-word so "amor" != "roma")
        if ta == tb {
            return true;
        }
        // Whole-word set containment: if all tokens of the shorter title (len >= 3) appear inside
        // the longer title, it is the same song with extra edition/show/language words.
        let all_inter = ta.intersection(&tb).count();
        let all_min = ta.len().min(tb.len());
        if all_min >= 3 && all_inter == all_min {
            return true;
        }
        // Core song part match + shared artist/context token
        let core_a = canonical_song_tokens(&core_title_part(title_a));
        let core_b = canonical_song_tokens(&core_title_part(title_b));
        if !core_a.is_empty() && core_a == core_b {
            if all_inter > core_a.len() || core_a.len() >= 2 {
                return true;
            }
        }
        // Strong subset match only when both share the core song part (prevents matching two different songs by the same artist)
        if !core_a.is_empty() && !core_b.is_empty() {
            let core_inter = core_a.intersection(&core_b).count();
            let core_min = core_a.len().min(core_b.len());
            if core_inter == core_min && all_min >= 2 && all_inter * 4 >= all_min * 3 {
                return true;
            }
        }
        false
    }

    /// Fast static dictionary of generic YouTube SEO spam words ignored before tag mode calculation.
    pub fn is_seo_junk_tag(tag: &str) -> bool {
        matches!(
            tag,
            "music"
                | "musica"
                | "música"
                | "song"
                | "songs"
                | "cancion"
                | "canción"
                | "canciones"
                | "track"
                | "tracks"
                | "audio"
                | "video"
                | "videos"
                | "official"
                | "oficial"
                | "official video"
                | "official audio"
                | "official music video"
                | "official lyric video"
                | "official visualizer"
                | "music video"
                | "videoclip"
                | "video oficial"
                | "audio oficial"
                | "mv"
                | "lyric"
                | "lyrics"
                | "letra"
                | "letras"
                | "lyric video"
                | "lyrics video"
                | "hd"
                | "hq"
                | "4k"
                | "uhd"
                | "1080p"
                | "720p"
                | "full"
                | "full song"
                | "full audio"
                | "full album"
                | "album"
                | "álbum"
                | "single"
                | "ep"
                | "new"
                | "new music"
                | "new song"
                | "nuevo"
                | "nueva"
                | "best"
                | "best songs"
                | "top"
                | "top hits"
                | "hits"
                | "hit"
                | "popular"
                | "trending"
                | "viral"
                | "tiktok"
                | "tiktok song"
                | "tiktok music"
                | "shorts"
                | "reel"
                | "reels"
                | "playlist"
                | "mix"
                | "radio"
                | "live"
                | "en vivo"
                | "concert"
                | "concierto"
                | "cover"
                | "remix"
                | "version"
                | "versión"
                | "remaster"
                | "remastered"
                | "topic"
                | "tema"
                | "vevo"
                | "records"
                | "entertainment"
                | "s.l"
                | "s.l."
                | "s.a"
                | "s.a."
                | "s.r.l"
                | "llc"
                | "inc"
                | "ltd"
                | "gmbh"
                | "corp"
                | "universal music"
                | "universal music spain"
                | "sony music"
                | "warner music"
                | "columbia records"
                | "atlantic records"
                | "emi"
                | "bmg"
                | "polygram"
                | "youtube"
                | "youtube music"
                | "spotify"
                | "soundcloud"
                | "apple music"
                | "download"
                | "free"
                | "sub"
                | "subs"
                | "subtitulado"
                | "sub español"
                | "sub espanol"
                | "traducida"
                | "traduccion"
                | "traducción"
                | "feat"
                | "ft"
                | "prod"
                | "by"
                | "the"
                | "and"
                | "with"
                | "from"
                | "for"
                | "you"
                | "me"
                | "my"
                | "love"
                | "life"
                | "de"
                | "la"
                | "el"
                | "los"
                | "las"
                | "del"
                | "con"
                | "para"
                | "por"
                | "que"
                | "una"
                | "uno"
                | "suscribete"
                | "subscribe"
                | "channel"
                | "canal"
                | "performance"
                | "visualizer"
                | "choreography"
                | "dance practice"
                | "fancam"
                | "karaoke"
                | "reaction"
                | "review"
                | "tutorial"
                | "sped up"
                | "slowed"
                | "nightcore"
                | "8d"
                | "8d audio"
                | "high quality"
                | "good music"
                | "great music"
                | "listen"
                | "streaming"
                // Generic instrument / role noise (not music genres)
                | "band"
                | "drums"
                | "guitar"
                | "bass"
                | "piano"
                | "vocals"
                | "singer"
                | "artist"
                | "musician"
                | "group"
                | "gibson"
                | "fender"
                | "acoustic guitar"
                | "electric guitar"
                // Portuguese (PT / BR)
                | "clipe"
                | "clipe oficial"
                | "video clipe"
                | "vídeo clipe"
                | "videoclipe"
                | "ao vivo"
                | "legenda"
                | "legendado"
                | "traducao"
                | "tradução"
                | "musicas"
                | "músicas"
                | "lancamento"
                | "lançamento"
                | "sucesso"
                | "sucessos"
                | "inscreva-se"
                | "ouvir"
                // French (FR)
                | "musique"
                | "chansons"
                | "officiel"
                | "officielle"
                | "clip"
                | "clip officiel"
                | "clip video"
                | "clip vidéo"
                | "vidéo"
                | "vidéo officielle"
                | "audio officiel"
                | "paroles"
                | "parole"
                | "nouveau"
                | "nouvelle"
                | "nouveauté"
                | "nouveaute"
                | "meilleur"
                | "meilleure"
                | "meilleures"
                | "album complet"
                | "en direct"
                | "reprise"
                | "sous-titres"
                | "abonnez-vous"
                | "ecouter"
                | "écouter"
                // German (DE)
                | "musik"
                | "lied"
                | "lieder"
                | "offiziell"
                | "offizielles"
                | "offizielles video"
                | "offizielles musikvideo"
                | "musikvideo"
                | "songtext"
                | "songtexte"
                | "text"
                | "neu"
                | "neue"
                | "neues"
                | "vollversion"
                | "komplett"
                | "auftritt"
                | "konzert"
                | "abonnieren"
                | "anhören"
                | "anhoren"
                | "beste"
                // Italian (IT)
                | "canzone"
                | "canzoni"
                | "ufficiale"
                | "video ufficiale"
                | "audio ufficiale"
                | "testo"
                | "testi"
                | "nuovo"
                | "nuova"
                | "nuove"
                | "dal vivo"
                | "concerto"
                | "migliore"
                | "migliori"
                | "raccolta"
                | "iscriviti"
                | "ascolta"
                | "brano"
                // Japanese (JA)
                | "音楽"
                | "楽曲"
                | "名曲"
                | "神曲"
                | "公式"
                | "歌詞"
                | "歌詞付き"
                | "高音質"
                | "高画質"
                | "フル"
                | "フルバージョン"
                | "作業用"
                | "作業用bgm"
                | "メドレー"
                | "プレイリスト"
                | "ライブ"
                | "コンサート"
                | "カバー"
                | "歌ってみた"
                | "弾いてみた"
                | "カラオケ"
                | "ミュージックビデオ"
                | "音楽動画"
                | "新曲"
                | "人気曲"
                | "おすすめ"
                | "チャンネル登録"
                // Korean (KO)
                | "음악"
                | "노래"
                | "가사"
                | "가사영상"
                | "공식"
                | "뮤직비디오"
                | "뮤비"
                | "라이브"
                | "콘서트"
                | "커버"
                | "노래방"
                | "플레이리스트"
                | "플리"
                | "모음"
                | "듣기"
                | "연속듣기"
                | "고음질"
                | "신곡"
                | "인기곡"
                | "명곡"
                | "추천곡"
                | "구독"
                // Chinese (ZH - Simplified & Traditional)
                | "音乐"
                | "音樂"
                | "歌曲"
                | "歌词"
                | "歌詞版"
                | "动态歌词"
                | "動態歌詞"
                | "官方"
                | "官方mv"
                | "完整版"
                | "纯享版"
                | "純享版"
                | "高清"
                | "无损"
                | "無損"
                | "高音质"
                | "翻唱"
                | "现场"
                | "現場"
                | "演唱会"
                | "演唱會"
                | "歌单"
                | "歌單"
                | "串烧"
                | "串燒"
                | "合集"
                | "新歌"
                | "热门"
                | "熱門"
                | "抖音"
                | "订阅"
                | "訂閱"
                // Hindi (HI - Devanagari & common Romanized SEO)
                | "संगीत"
                | "गाना"
                | "गाने"
                | "गीत"
                | "आधिकारिक"
                | "लिरिक्स"
                | "वीडियो"
                | "ऑडियो"
                | "नया"
                | "नया गाना"
                | "नए गाने"
                | "हिट"
                | "हिट गाने"
                | "सुपरहिट"
                | "एल्बम"
                | "प्लेलिस्ट"
                | "कवर"
                | "कराओके"
                | "gaana"
                | "gane"
                | "geet"
                // Arabic (AR - with and without hamza)
                | "موسيقى"
                | "أغنية"
                | "اغنية"
                | "أغاني"
                | "اغاني"
                | "كلمات"
                | "بالكلمات"
                | "رسمي"
                | "الرسمي"
                | "فيديو كليب"
                | "كليب"
                | "جديد"
                | "جديدة"
                | "حصري"
                | "حصريا"
                | "حصرياً"
                | "حفلة"
                | "مباشر"
                | "ألبوم"
                | "البوم"
                | "اشترك"
                | "اشتراك"
                | "استماع"
        )
    }

    /// Computes statistical consensus ("mode") tags across sibling videos of the chosen seed track,
    /// stripping generic YouTube SEO spam and the seed's own artist/song names so real genre/era/region
    /// tags surface cleanly (e.g. `city pop`, `80s`, `japanese`, `nu metal`).
    pub fn extract_consensus_tags(
        seed_title: &str,
        seed_artist: &str,
        samples: &[TagSample],
        max_tags: usize,
    ) -> Vec<String> {
        if samples.is_empty() || max_tags == 0 {
            return Vec::new();
        }

        let seed_artist_clean = normalize_tag_text(strip_topic_suffix(seed_artist));
        let seed_title_clean = normalize_tag_text(&clean_music_title(seed_title));
        let seed_core_clean = normalize_tag_text(&core_title_part(seed_title));
        let seed_artist_keys = extract_artist_keys(seed_artist, seed_title);

        let mut distinct_channels: HashMap<String, HashSet<String>> = HashMap::new();
        let mut total_counts: HashMap<String, usize> = HashMap::new();
        let mut display_form: HashMap<String, String> = HashMap::new();

        for (idx, sample) in samples.iter().enumerate() {
            let ch_key = {
                let c = normalize_tag_text(strip_topic_suffix(&sample.channel));
                if c.is_empty() {
                    format!("__sample_{}", idx)
                } else {
                    c
                }
            };
            let mut seen_in_sample: HashSet<String> = HashSet::new();

            for raw_kw in &sample.keywords {
                let norm = normalize_tag_text(raw_kw);
                if norm.is_empty() {
                    continue;
                }
                let char_len = norm.chars().count();
                if !(2..=28).contains(&char_len) {
                    continue;
                }
                // Drop 2-letter ASCII abbreviations / dotted corporate initials ("id", "en", "s.l", "s.a", "tv")
                // while keeping 3+ char ASCII genres ("pop", "80s", "ska"), "r&b", and 2-char CJK words.
                let alnum_count = norm.chars().filter(|c| c.is_alphanumeric()).count();
                if norm.is_ascii() && alnum_count <= 2 && !norm.contains('&') {
                    continue;
                }
                if norm.split_whitespace().count() > 3 {
                    continue;
                }
                if Self::is_seo_junk_tag(&norm) {
                    continue;
                }
                // Drop pure numbers unless plausible musical years (1950..=2029)
                if norm.chars().all(|c| c.is_ascii_digit()) {
                    if let Ok(year) = norm.parse::<u32>() {
                        if !(1950..=2029).contains(&year) {
                            continue;
                        }
                    } else {
                        continue;
                    }
                }
                // Skip tags that are just repeating the seed's own title or artist
                if is_seed_self_tag(
                    &norm,
                    &seed_artist_clean,
                    &seed_title_clean,
                    &seed_core_clean,
                    &seed_artist_keys,
                ) {
                    continue;
                }

                // Merge spaced vs compact variants (e.g. "city pop" and "citypop") under one compact key
                let compact_key: String = norm
                    .chars()
                    .filter(|c| !c.is_whitespace() && *c != '-' && *c != '_')
                    .collect();
                if compact_key.chars().count() < 2 {
                    continue;
                }
                if !seen_in_sample.insert(compact_key.clone()) {
                    continue;
                }

                distinct_channels
                    .entry(compact_key.clone())
                    .or_default()
                    .insert(ch_key.clone());
                *total_counts.entry(compact_key.clone()).or_insert(0) += 1;

                // Prefer the cleaner spaced representation when merging (e.g. "city pop" over "citypop")
                display_form
                    .entry(compact_key)
                    .and_modify(|existing| {
                        let existing_spaces = existing.matches(' ').count();
                        let new_spaces = norm.matches(' ').count();
                        if new_spaces > existing_spaces {
                            *existing = norm.clone();
                        }
                    })
                    .or_insert(norm);
            }
        }

        if total_counts.is_empty() {
            return Vec::new();
        }

        let channels_with_tags = samples
            .iter()
            .filter(|s| !s.keywords.is_empty())
            .count();

        let mut ranked: Vec<(String, usize, usize)> = total_counts
            .into_iter()
            .map(|(k, tot)| {
                let ch_cnt = distinct_channels.get(&k).map(|s| s.len()).unwrap_or(0);
                (k, ch_cnt, tot)
            })
            .collect();

        ranked.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| b.2.cmp(&a.2))
                .then_with(|| a.0.len().cmp(&b.0.len()))
                .then_with(|| a.0.cmp(&b.0))
        });

        let min_channels = if channels_with_tags >= 2 { 2 } else { 1 };
        let mut chosen: Vec<String> = Vec::with_capacity(max_tags);

        for (k, ch_cnt, _) in &ranked {
            if *ch_cnt < min_channels {
                continue;
            }
            if let Some(label) = display_form.get(k) {
                if !chosen.iter().any(|c| c == label) {
                    chosen.push(label.clone());
                    if chosen.len() >= max_tags {
                        break;
                    }
                }
            }
        }

        // Gentle fallback if consensus >= 2 channels yielded fewer than 2 tags
        if chosen.len() < 2.min(max_tags) {
            for (k, _, _) in &ranked {
                if let Some(label) = display_form.get(k) {
                    if !chosen.iter().any(|c| c == label) {
                        chosen.push(label.clone());
                        if chosen.len() >= 3.min(max_tags) {
                            break;
                        }
                    }
                }
            }
        }

        chosen
    }

    /// Merges Mix + Sidebar hits, filters non-music junk, scores studio quality, popularity,
    /// strict-mode anchor/tag affinity & fast-skip avoidance, deduplicates alternate versions,
    /// and schedules tracks with a 2-song artist cooldown.
    #[allow(clippy::too_many_arguments)]
    pub fn curate(
        seed_id: &str,
        seed_duration: Option<f64>,
        recent_artists: &[String],
        exclude_ids: &HashSet<String>,
        exclude_titles: &[String],
        mix_hits: Vec<RelatedRawHit>,
        sidebar_hits: Vec<RelatedRawHit>,
        limit: usize,
        options: &DiscoverOptions<'_>,
    ) -> Vec<SearchResultItem> {
        let allow_long_form = seed_duration.map(|d| d > 600.0).unwrap_or(false);
        let min_dur = 90.0_f64;
        let max_dur = if allow_long_form {
            (seed_duration.unwrap_or(900.0) * 2.5).max(3600.0)
        } else {
            600.0_f64
        };

        let has_mix_or_tag_candidates = !mix_hits.is_empty();
        // Merge mix + sidebar hits by videoId (keeping Mix affinity + Anchor + Sidebar view counts/badges)
        let mut merged: HashMap<String, RelatedRawHit> = HashMap::new();
        for hit in mix_hits {
            if let Some(existing) = merged.get_mut(&hit.id) {
                existing.from_mix |= hit.from_mix;
                existing.from_anchor_mix |= hit.from_anchor_mix;
                existing.from_tag_search |= hit.from_tag_search;
                if hit.mix_rank < existing.mix_rank {
                    existing.mix_rank = hit.mix_rank;
                }
                if existing.view_count.is_none() {
                    existing.view_count = hit.view_count;
                }
                if hit.is_verified_artist {
                    existing.is_verified_artist = true;
                }
                if existing.duration.is_none() {
                    existing.duration = hit.duration;
                }
            } else {
                merged.insert(hit.id.clone(), hit);
            }
        }
        for hit in sidebar_hits {
            if let Some(existing) = merged.get_mut(&hit.id) {
                existing.from_sidebar = true;
                existing.from_anchor_mix |= hit.from_anchor_mix;
                existing.from_tag_search |= hit.from_tag_search;
                if existing.view_count.is_none() {
                    existing.view_count = hit.view_count;
                }
                if hit.is_verified_artist {
                    existing.is_verified_artist = true;
                }
                if existing.duration.is_none() {
                    existing.duration = hit.duration;
                }
            } else if !options.strict_mode || !has_mix_or_tag_candidates {
                // In Strict mode, anonymous watch-page sidebar (`compactVideoRenderer`) often injects
                // unrelated country-trending viral videos (e.g. regional pop/urban hits). Only enrich
                // existing Mix/Tag candidates unless Mix returned nothing at all.
                merged.insert(hit.id.clone(), hit);
            }
        }

        let active_tags: Vec<String> = options
            .tags
            .iter()
            .map(|t| normalize_tag_text(t))
            .filter(|t| t.chars().count() >= 2)
            .collect();

        let avoid_artist_windows: Vec<Vec<String>> = options
            .avoid_artists
            .iter()
            .map(|entry| {
                let (ch, ti) = entry.split_once("||").unwrap_or((entry.as_str(), ""));
                extract_artist_keys(ch, ti)
            })
            .filter(|keys| !keys.is_empty())
            .collect();

        let seed_script = detect_non_latin_script(
            options.seed_title.unwrap_or(""),
            options.seed_artist.unwrap_or(""),
        );

        let seed_title_low = options.seed_title.unwrap_or("").to_lowercase();
        let seed_wants_live_or_acoustic = seed_title_low.contains("live")
            || seed_title_low.contains("en vivo")
            || seed_title_low.contains("acoustic")
            || seed_title_low.contains("acústico")
            || seed_title_low.contains("acustico")
            || seed_title_low.contains("unplugged");

        let mut scored: Vec<(i32, RelatedRawHit)> = Vec::new();
        for hit in merged.into_values() {
            if hit.id == seed_id || exclude_ids.contains(&hit.id) {
                continue;
            }
            if hit.is_live {
                continue;
            }
            if Self::is_non_music_junk_title(&hit.title, allow_long_form)
                || Self::is_non_music_junk_channel(&hit.channel)
            {
                continue;
            }
            if let Some(dur) = hit.duration {
                if dur < min_dur || dur > max_dur {
                    continue;
                }
            }
            let hit_dedup_label = compose_dedup_label(&hit.title, &hit.channel);
            if exclude_titles
                .iter()
                .any(|ex| Self::are_duplicate_titles(&hit_dedup_label, ex))
            {
                continue;
            }

            let mut score: i32 = 0;
            if hit.from_mix {
                let mix_base = if options.strict_mode { 95 } else { 90 };
                score += mix_base - (hit.mix_rank.min(25) as i32) * 2;
            } else if hit.from_tag_search {
                let tag_base = if options.strict_mode {
                    if exclude_ids.len() >= 10 {
                        78
                    } else {
                        64
                    }
                } else {
                    42
                };
                score += tag_base;
            } else {
                score += if options.strict_mode { 24 } else { 40 };
            }
            if hit.from_anchor_mix && options.strict_mode {
                score += 26;
            }
            if hit.from_mix && hit.from_sidebar {
                score += 20;
            }
            if hit.is_topic_channel {
                score += 35;
            }
            if hit.is_verified_artist {
                score += 25;
            }
            let lower_t = hit.title.to_lowercase();
            let lower_ch = hit.channel.to_lowercase();
            if lower_t.contains("choreography")
                || lower_t.contains("dance practice")
                || lower_t.contains("official mv")
                || lower_t.contains("official music video")
            {
                score -= 14;
            }
            // Soft penalty (never hard block) for TV/radio fancams & fan-edited uploads so studio tracks rank first
            if !hit.is_topic_channel {
                let is_non_studio_tv_or_fan = lower_t.contains("fancam")
                    || lower_t.contains("직캠")
                    || lower_t.contains("아돌라캠")
                    || lower_t.contains("color coded")
                    || lower_t.contains("performance video")
                    || lower_t.contains("performance film")
                    || lower_t.contains("version ")
                    || lower_t.contains("versión ")
                    || lower_t.contains("cover")
                    || lower_ch.contains("radio")
                    || lower_ch.contains("kbs world")
                    || lower_ch.contains("mnet");
                if is_non_studio_tv_or_fan {
                    score -= 18;
                }
                if !hit.is_verified_artist && lower_t.contains("4k") {
                    score -= 10;
                }
            }
            // When the user started Discover from a studio song, strongly demote live/acoustic radio sessions
            if !seed_wants_live_or_acoustic {
                let is_live_or_session = lower_t.contains("(live")
                    || lower_t.contains("[live")
                    || lower_t.contains(" live ")
                    || lower_t.contains("live at ")
                    || lower_t.contains("en vivo")
                    || lower_t.contains("acoustic session")
                    || lower_t.contains("unplugged")
                    || lower_t.contains("radio session");
                if is_live_or_session {
                    score -= 52;
                }
            }
            if let Some(views) = hit.view_count {
                if views >= 1_000_000 {
                    // In strict mode, temper viral gravity so 100M mainstream sidebar hits don't hijack niche genres
                    score += if options.strict_mode { 10 } else { 22 };
                } else if views >= 100_000 {
                    score += if options.strict_mode { 8 } else { 12 };
                } else if views < 5_000 && !hit.is_topic_channel && !hit.is_verified_artist {
                    score -= 45;
                }
            }

            // Strict mode soft tag & script affinity bonuses (pure score boost, never rejects tracks without tags)
            if options.strict_mode {
                if !active_tags.is_empty() {
                    let haystack = format!("{} {}", lower_t, lower_ch);
                    let mut tag_bonus: i32 = 0;
                    for tag in &active_tags {
                        if tag_matches_text(&haystack, tag) {
                            tag_bonus += 18;
                        }
                    }
                    if hit.from_tag_search && tag_bonus == 0 {
                        tag_bonus += 14;
                    }
                    score += tag_bonus.min(45);
                }
                if let Some(expected_script) = seed_script {
                    if detect_non_latin_script(&hit.title, &hit.channel) == Some(expected_script) {
                        score += 14;
                    }
                }
            }

            // Negative reinforcement for artists the user quickly skipped in this Discover session
            if !avoid_artist_windows.is_empty() {
                let cand_keys = extract_artist_keys(&hit.channel, &hit.title);
                if avoid_artist_windows
                    .iter()
                    .any(|av| artists_overlap_with_title(av, &cand_keys, &lower_t))
                {
                    score -= 65;
                }
            }

            scored.push((score, hit));
        }

        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.mix_rank.cmp(&b.1.mix_rank)));

        // Deduplicate alternate versions of the same song within the current candidate batch
        let mut unique_pool: Vec<RelatedRawHit> = Vec::with_capacity(scored.len());
        for (_, hit) in scored {
            let hit_label = compose_dedup_label(&hit.title, &hit.channel);
            if unique_pool.iter().any(|kept| {
                let kept_label = compose_dedup_label(&kept.title, &kept.channel);
                Self::are_duplicate_titles(&kept_label, &hit_label)
            }) {
                continue;
            }
            unique_pool.push(hit);
        }

        // Artist cooldown scheduling: require at least 2 tracks by other artists before repeating an artist
        // (including the seed track, collaborator labels, and recent tracks already at the tail of Discover).
        let mut selected: Vec<SearchResultItem> = Vec::with_capacity(limit);
        let mut recent_window: Vec<Vec<String>> = recent_artists
            .iter()
            .map(|entry| {
                let (ch, ti) = entry.split_once("||").unwrap_or((entry.as_str(), ""));
                extract_artist_keys(ch, ti)
            })
            .filter(|keys| !keys.is_empty())
            .collect();
        if recent_window.len() > 2 {
            recent_window = recent_window.split_off(recent_window.len() - 2);
        }

        let push_item = |hit: &RelatedRawHit, out: &mut Vec<SearchResultItem>| {
            let is_official = !hit.is_live
                && (hit.is_topic_channel
                    || (hit.is_verified_artist && is_official_audio_title(&hit.title)));
            out.push(SearchResultItem {
                id: hit.id.clone(),
                title: clean_music_title(&hit.title),
                artist: hit.channel.clone(),
                duration: hit.duration,
                source: "remote".to_string(),
                target: format!("https://www.youtube.com/watch?v={}", hit.id),
                is_official_audio: is_official,
                is_live: hit.is_live,
            });
        };

        while selected.len() < limit && !unique_pool.is_empty() {
            // First try strict 2-song cooldown, then 1-song cooldown, then best remaining only if unavoidable
            let pick_idx = unique_pool
                .iter()
                .position(|h| {
                    let keys = extract_artist_keys(&h.channel, &h.title);
                    let title_low = h.title.to_lowercase();
                    !recent_window
                        .iter()
                        .any(|r| artists_overlap_with_title(r, &keys, &title_low))
                })
                .or_else(|| {
                    unique_pool.iter().position(|h| {
                        let keys = extract_artist_keys(&h.channel, &h.title);
                        let title_low = h.title.to_lowercase();
                        recent_window
                            .last()
                            .map(|last| !artists_overlap_with_title(last, &keys, &title_low))
                            .unwrap_or(true)
                    })
                })
                .unwrap_or(0);

            let chosen = unique_pool.remove(pick_idx);
            let keys = extract_artist_keys(&chosen.channel, &chosen.title);
            if !keys.is_empty() {
                recent_window.push(keys);
                if recent_window.len() > 2 {
                    recent_window.remove(0);
                }
            }
            push_item(&chosen, &mut selected);
        }

        selected
    }
}

/// Extracts canonical song tokens (stripping MV/Visualizer/Official/Choreography noise while
/// preserving numbers & percentages like "0%"), used to catch duplicate versions of the same song.
fn compose_dedup_label(title: &str, channel: &str) -> String {
    let t = title.trim();
    let low = t.to_lowercase();
    let has_sep = low.contains(" - ")
        || low.contains(" — ")
        || low.contains(" – ")
        || low.contains(" by ");
    let ch = strip_topic_suffix(channel).trim();
    if !has_sep
        && !ch.is_empty()
        && ch.to_lowercase() != "youtube"
        && !low.contains(&ch.to_lowercase())
    {
        format!("{} - {}", ch, t)
    } else {
        t.to_string()
    }
}

fn canonical_song_tokens(raw_title: &str) -> HashSet<String> {
    const NOISE: &[&str] = &[
        "official",
        "oficial",
        "mv",
        "music",
        "video",
        "videoclip",
        "visualizer",
        "visualiser",
        "debut",
        "audio",
        "lyric",
        "lyrics",
        "letra",
        "letras",
        "lirik",
        "terjemahan",
        "paroles",
        "testo",
        "testi",
        "songtext",
        "traduccion",
        "traducción",
        "traducao",
        "tradução",
        "legendado",
        "acoustic",
        "acustico",
        "acústico",
        "unplugged",
        "session",
        "sessions",
        "choreography",
        "performance",
        "dance",
        "practice",
        "ver",
        "version",
        "versión",
        "hd",
        "hq",
        "4k",
        "live",
        "teaser",
        "clip",
        "short",
        "full",
        "sub",
        "subs",
        "espanol",
        "español",
        "spanish",
        "english",
        "feat",
        "ft",
        "featuring",
        "prod",
        "remastered",
        "remaster",
        "the",
        "a",
        "an",
        "el",
        "la",
        "los",
        "las",
        "de",
        "del",
        "of",
        "by",
        "x",
        "y",
        "and",
    ];

    let cleaned = clean_music_title(raw_title).to_lowercase();
    let mut tokens = HashSet::new();
    let mut buf = String::new();

    let flush = |b: &mut String, out: &mut HashSet<String>| {
        let tok = b.trim_matches('%').to_string();
        let raw_tok = b.clone();
        b.clear();
        if tok.is_empty() {
            return;
        }
        // Keep tokens with >= 2 chars OR numeric/percentage titles like "0%" / "7"
        let has_digit = tok.chars().any(|c| c.is_ascii_digit());
        if !has_digit && tok.chars().count() < 2 {
            return;
        }
        if NOISE.contains(&tok.as_str()) {
            return;
        }
        if raw_tok.ends_with('%') && has_digit {
            out.insert(raw_tok);
        } else {
            out.insert(tok);
        }
    };

    for ch in cleaned.chars() {
        if ch.is_alphanumeric() || ch == '%' {
            buf.push(ch);
        } else {
            flush(&mut buf, &mut tokens);
        }
    }
    flush(&mut buf, &mut tokens);
    tokens
}

/// Extracts just the quoted or post-dash song name tokens when present, helping distinguish
/// "SANTOS BRAVOS - ORIGAMI" from "SANTOS BRAVOS - MHM" while matching "ORIGAMI" with "ORIGAMI OFFICIAL MV".
fn core_title_part(raw_title: &str) -> String {
    // Check quoted song title first (e.g. SANTOS BRAVOS "0%" DEBUT VISUALIZER -> 0%)
    for (open, close) in [('"', '"'), ('“', '”'), ('\'', '\''), ('‘', '’'), ('«', '»')] {
        if let Some(start) = raw_title.find(open) {
            let rest = &raw_title[start + open.len_utf8()..];
            if let Some(end) = rest.find(close) {
                let inside = rest[..end].trim();
                if !inside.is_empty() && inside.len() <= 60 {
                    return inside.to_string();
                }
            }
        }
    }
    // Otherwise prefer the part after " - " if present (Artist - Song)
    for sep in [" - ", " — ", " – "] {
        if let Some((_, right)) = raw_title.split_once(sep) {
            let trimmed = right.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    raw_title.to_string()
}

/// Extracts normalized artist/collaborator keys from BOTH channel (handling "HYBE LABELS y SANTOS BRAVOS",
/// "HYBE LABELS y 2 más", "- Topic") and title patterns (`[ARTIST] ...`, `ARTIST - Song`, `ARTIST "Song"`, `... | ARTIST`).
fn extract_artist_keys(channel: &str, title: &str) -> Vec<String> {
    const GENERIC_LABELS: &[&str] = &[
        "hybe labels",
        "smtown",
        "jyp entertainment",
        "yg entertainment",
        "1thek",
        "stone music entertainment",
        "starshiptv",
        "sony music",
        "warner music",
        "universal music",
        "youtube",
        "mv",
        "hd",
        "4k",
        "live",
        "audio",
        "lyrics",
        "teaser",
        "sub",
        "color coded",
    ];

    let mut keys: Vec<String> = Vec::new();
    let mut push_clean = |candidate: String| {
        let trimmed = candidate.trim().to_string();
        if trimmed.len() < 2
            || trimmed.ends_with(" más")
            || trimmed.ends_with(" mas")
            || trimmed.ends_with(" more")
            || trimmed
                .chars()
                .all(|c| c.is_ascii_digit() || c.is_whitespace())
            || GENERIC_LABELS.contains(&trimmed.as_str())
        {
            return;
        }
        if !keys.contains(&trimmed) {
            keys.push(trimmed);
        }
    };

    let mut push_key = |raw: &str| {
        let stripped = strip_topic_suffix(raw)
            .to_lowercase()
            .replace("vevo", "")
            .replace("official", "")
            .replace("oficial", "");
        // Strip wrapping/stray brackets, pipes & decorative symbols, collapsing whitespace
        let normalized: String = stripped
            .chars()
            .map(|c| {
                if matches!(
                    c,
                    '[' | ']' | '(' | ')' | '{' | '}' | '|' | '✨' | '★' | '•'
                ) {
                    ' '
                } else {
                    c
                }
            })
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");

        // If mixed Latin + CJK/Hangul (e.g. "santos bravos サントスブラボス 산토스브라보스"),
        // also push the clean Latin segment so it overlaps reliably with Latin-only uploads.
        let has_non_ascii_alpha = normalized
            .chars()
            .any(|c| !c.is_ascii() && c.is_alphabetic());
        if has_non_ascii_alpha {
            let latin_only: String = normalized
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '&' || c == '\'' || c.is_whitespace() {
                        c
                    } else {
                        ' '
                    }
                })
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if latin_only.len() >= 3 {
                push_clean(latin_only);
            }
        }

        push_clean(normalized);
    };

    // 1. Split YouTube collaborator channels ("HYBE LABELS y SANTOS BRAVOS", "Artist A & Artist B")
    let chan_norm = strip_topic_suffix(channel);
    let mut split_found = false;
    for sep in [" y ", " and ", " & ", ", ", " x ", " X "] {
        if chan_norm.contains(sep) {
            split_found = true;
            for part in chan_norm.split(sep) {
                push_key(part);
            }
        }
    }
    if !split_found {
        push_key(chan_norm);
    }

    // 2. Leading `[ARTIST]` prefix (e.g. `[SANTOS BRAVOS] 'Ella es el Hechizo...'`)
    let trimmed_title = title.trim_start();
    if let Some(rest) = trimmed_title.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            let inside = rest[..end].trim();
            if inside.len() >= 2 && inside.len() <= 45 {
                push_key(inside);
            }
        }
    }

    // 3. Title lead before " - " / " — " / " – " or before opening quote (e.g. `SANTOS BRAVOS "0%" ...`)
    let mut dash_found = false;
    for sep in [" - ", " — ", " – "] {
        if let Some((lead, _)) = title.split_once(sep) {
            dash_found = true;
            for csep in [" x ", " X ", " & ", " feat. ", " ft. "] {
                if lead.contains(csep) {
                    for part in lead.split(csep) {
                        push_key(part);
                    }
                }
            }
            push_key(lead);
            break;
        }
    }
    if !dash_found {
        for q in ['"', '“', '\'', '「', '【'] {
            if let Some(pos) = title.find(q) {
                let lead = title[..pos].trim();
                if lead.len() >= 2 && lead.len() <= 48 {
                    push_key(lead);
                }
                break;
            }
        }
    }
    // Also extract trailing artist when formatted as "Song - Artist" with non-ASCII artist name (e.g. "あまく危険な香り - 山下達郎")
    for sep in [" - ", " — ", " – "] {
        if let Some((_, tail)) = title.rsplit_once(sep) {
            let clean_tail = tail.trim();
            if clean_tail.chars().any(|c| !c.is_ascii() && c.is_alphabetic())
                && clean_tail.chars().count() >= 2
                && clean_tail.chars().count() <= 24
            {
                push_key(clean_tail);
            }
            break;
        }
    }

    // 4. Trailing `| ARTIST` suffix (e.g. `“Gabriela” Performance Video | KATSEYE`)
    if let Some((_, tail)) = title.rsplit_once('|') {
        let tail = tail.trim();
        if tail.len() >= 2 && tail.len() <= 40 {
            push_key(tail);
        }
    }

    keys
}

fn contains_whole_phrase_min(haystack_lower: &str, needle: &str, min_bytes: usize) -> bool {
    if needle.len() < min_bytes || haystack_lower.len() < needle.len() {
        return false;
    }
    let mut search_from = 0usize;
    while let Some(rel) = haystack_lower[search_from..].find(needle) {
        let start = search_from + rel;
        let end = start + needle.len();
        let left_ok = haystack_lower[..start]
            .chars()
            .next_back()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
        let right_ok = haystack_lower[end..]
            .chars()
            .next()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
        if left_ok && right_ok {
            return true;
        }
        if let Some(ch) = haystack_lower[start..].chars().next() {
            search_from = start + ch.len_utf8();
        } else {
            break;
        }
    }
    false
}

fn contains_whole_phrase(haystack_lower: &str, needle: &str) -> bool {
    contains_whole_phrase_min(haystack_lower, needle, 5)
}

fn artists_overlap(a: &[String], b: &[String]) -> bool {
    a.iter().any(|ka| {
        b.iter().any(|kb| {
            ka == kb
                || (ka.len() >= 4
                    && kb.len() >= 4
                    && (contains_whole_phrase(ka, kb) || contains_whole_phrase(kb, ka)))
        })
    })
}

fn normalize_tag_text(raw: &str) -> String {
    raw.trim()
        .trim_matches(|c: char| matches!(c, '#' | '"' | '\'' | '“' | '”' | '(' | ')' | '[' | ']' | ',' | '.' | '!' | '?' | '|' | '/' | '-' | '_'))
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn compact_alnum(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn is_seed_self_tag(
    tag: &str,
    seed_artist_clean: &str,
    seed_title_clean: &str,
    seed_core_clean: &str,
    seed_artist_keys: &[String],
) -> bool {
    let tag_compact = compact_alnum(tag);
    if !seed_artist_clean.is_empty() {
        let artist_compact = compact_alnum(seed_artist_clean);
        if tag == seed_artist_clean
            || (tag.len() >= 4 && seed_artist_clean.contains(tag))
            || (seed_artist_clean.len() >= 4 && tag.contains(seed_artist_clean))
            || (tag_compact.len() >= 4
                && !artist_compact.is_empty()
                && (tag_compact == artist_compact
                    || artist_compact.contains(&tag_compact)
                    || (artist_compact.len() >= 4 && tag_compact.contains(&artist_compact))))
        {
            return true;
        }
    }
    if !seed_title_clean.is_empty() {
        let title_compact = compact_alnum(seed_title_clean);
        if tag == seed_title_clean
            || (tag.len() >= 5 && seed_title_clean.contains(tag))
            || (seed_title_clean.len() >= 5 && tag.contains(seed_title_clean))
            || (tag_compact.len() >= 5
                && !title_compact.is_empty()
                && (tag_compact == title_compact
                    || title_compact.contains(&tag_compact)
                    || (title_compact.len() >= 5 && tag_compact.contains(&title_compact))))
        {
            return true;
        }
    }
    if !seed_core_clean.is_empty() {
        let core_compact = compact_alnum(seed_core_clean);
        if tag == seed_core_clean
            || (seed_core_clean.len() >= 4 && tag.contains(seed_core_clean))
            || (tag_compact.len() >= 4
                && !core_compact.is_empty()
                && (tag_compact == core_compact
                    || core_compact.contains(&tag_compact)
                    || (core_compact.len() >= 4 && tag_compact.contains(&core_compact))))
        {
            return true;
        }
    }
    seed_artist_keys.iter().any(|k| {
        let kc = compact_alnum(k);
        (k.len() >= 4 && (tag == k || tag.contains(k.as_str()) || k.contains(tag)))
            || (kc.len() >= 4 && !tag_compact.is_empty() && (tag_compact == kc || tag_compact.contains(&kc)))
    })
}

fn tag_matches_text(haystack_lower: &str, tag_lower: &str) -> bool {
    if contains_whole_phrase_min(haystack_lower, tag_lower, 2) {
        return true;
    }
    let compact_tag: String = tag_lower
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    if compact_tag.len() >= 4 && compact_tag != tag_lower && haystack_lower.contains(&compact_tag) {
        return true;
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NonLatinScript {
    Japanese,
    Korean,
    Cyrillic,
}

fn detect_non_latin_script(title: &str, channel: &str) -> Option<NonLatinScript> {
    let mut jp = 0usize;
    let mut kr = 0usize;
    let mut cy = 0usize;
    for ch in title.chars().chain(channel.chars()) {
        let code = ch as u32;
        if (0x3040..=0x30FF).contains(&code) {
            jp += 2;
        } else if (0x4E00..=0x9FFF).contains(&code) {
            jp += 1;
        } else if (0xAC00..=0xD7AF).contains(&code) || (0x1100..=0x11FF).contains(&code) {
            kr += 2;
        } else if (0x0400..=0x04FF).contains(&code) {
            cy += 2;
        }
    }
    if jp >= 2 && jp >= kr && jp >= cy {
        Some(NonLatinScript::Japanese)
    } else if kr >= 2 && kr > jp && kr >= cy {
        Some(NonLatinScript::Korean)
    } else if cy >= 2 && cy > jp && cy > kr {
        Some(NonLatinScript::Cyrillic)
    } else {
        None
    }
}

fn artists_overlap_with_title(
    recent_keys: &[String],
    cand_keys: &[String],
    cand_title_lower: &str,
) -> bool {
    if artists_overlap(recent_keys, cand_keys) {
        return true;
    }
    // Catch fan-uploads & TV/radio cams whose channel is unrelated (e.g. "Fer", "IDOL RADIO UNIVERSE")
    // while explicitly naming the recent artist in the title (`Gabriela (version santos bravos)`, `[아돌라캠 4K] SANTOS BRAVOS`).
    recent_keys
        .iter()
        .any(|rk| rk.len() >= 5 && contains_whole_phrase(cand_title_lower, rk))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_hit(
        id: &str,
        title: &str,
        channel: &str,
        duration: Option<f64>,
        is_topic: bool,
        is_verified: bool,
        views: Option<u64>,
        from_mix: bool,
        from_sidebar: bool,
        mix_rank: usize,
    ) -> RelatedRawHit {
        RelatedRawHit {
            id: id.into(),
            title: title.into(),
            channel: channel.into(),
            duration,
            is_live: false,
            is_topic_channel: is_topic,
            is_verified_artist: is_verified,
            view_count: views,
            from_mix,
            from_sidebar,
            from_anchor_mix: false,
            from_tag_search: false,
            mix_rank,
        }
    }

    #[test]
    fn filters_non_music_junk_and_enforces_discover_quality_and_diversity() {
        let mix = vec![
            make_hit("seed0000000", "Seed Song", "BandA - Topic", Some(220.0), true, false, None, true, false, 0),
            make_hit("junk1111111", "BandA - Song REACTION & Review", "ReactorGuy", Some(300.0), false, false, Some(500_000), true, false, 1),
            make_hit("long1111111", "1 Hour Classic Rock Mix", "MixChannel", Some(3600.0), false, false, Some(2_000_000), true, false, 2),
            make_hit("good1111111", "Great Song One (Lyrics)", "BandB - Topic", Some(240.0), true, false, None, true, false, 3),
            make_hit("good2222222", "Another Song By BandB", "BandB - Topic", Some(215.0), true, false, None, true, false, 4),
            make_hit("good4444444", "BandA Second Song", "BandA - Topic", Some(230.0), true, false, None, true, false, 1),
            make_hit("good3333333", "Great Song Two", "BandC - Topic", Some(250.0), true, false, None, true, false, 5),
        ];

        // Seed is BandA: BandA cannot reappear until at least 2 tracks by other artists (BandB, BandC)
        let recent = vec!["BandA - Topic||Seed Song".to_string()];
        let res = DiscoverRanker::curate(
            "seed0000000",
            Some(220.0),
            &recent,
            &HashSet::new(),
            &[],
            mix,
            vec![],
            4,
            &DiscoverOptions::default(),
        );
        assert_eq!(res.len(), 4);
        assert_eq!(res[0].id, "good1111111"); // BandB
        assert_eq!(res[1].id, "good3333333"); // BandC
        assert_eq!(res[2].id, "good4444444"); // BandA allowed now (2 songs after seed BandA!)
        assert_eq!(res[3].id, "good2222222"); // BandB allowed now (2 songs after res[0] BandB!)
    }

    #[test]
    fn extracts_consensus_tags_stripping_seo_spam_and_seed_name() {
        let samples = vec![
            TagSample {
                channel: "CityPopArchive".into(),
                keywords: vec![
                    "music".into(),
                    "official".into(),
                    "lyrics".into(),
                    "Tatsuro Yamashita".into(),
                    "Ride on Time".into(),
                    "city pop".into(),
                    "japanese".into(),
                    "80s".into(),
                    "funk".into(),
                ],
            },
            TagSample {
                channel: "TokyoVinyl80s".into(),
                keywords: vec![
                    "music".into(),
                    "hd".into(),
                    "audio".into(),
                    "citypop".into(),
                    "80s".into(),
                    "japanese".into(),
                    "rare one channel tag".into(),
                ],
            },
            TagSample {
                channel: "RetroGroove".into(),
                keywords: vec![
                    "music".into(),
                    "viral".into(),
                    "tiktok".into(),
                    "City Pop".into(),
                    "80s".into(),
                    "funk".into(),
                ],
            },
        ];

        let tags = DiscoverRanker::extract_consensus_tags(
            "Tatsuro Yamashita - Ride on Time",
            "Tatsuro Yamashita - Topic",
            &samples,
            4,
        );
        assert!(tags.contains(&"city pop".to_string()), "got {:?}", tags);
        assert!(tags.contains(&"80s".to_string()), "got {:?}", tags);
        assert!(tags.contains(&"japanese".to_string()), "got {:?}", tags);
        assert!(!tags.iter().any(|t| t == "music" || t == "official" || t == "viral" || t.contains("tatsuro")));

        // Spaceless hashtag of the seed song itself (e.g. #lavidaesunratico) must also be stripped
        let juanes_samples = vec![
            TagSample {
                channel: "Juanes".into(),
                keywords: vec!["lavidaesunratico".into(), "pop latino".into(), "rock en español".into()],
            },
            TagSample {
                channel: "LatinMix".into(),
                keywords: vec!["lavidaesunratico".into(), "pop latino".into(), "rock en español".into()],
            },
        ];
        let juanes_tags = DiscoverRanker::extract_consensus_tags(
            "Juanes - La Vida Es Un Ratico",
            "Juanes",
            &juanes_samples,
            4,
        );
        assert!(!juanes_tags.iter().any(|t| t == "lavidaesunratico"), "got {:?}", juanes_tags);
        assert!(juanes_tags.contains(&"pop latino".to_string()), "got {:?}", juanes_tags);
    }

    #[test]
    fn strict_mode_prevents_viral_western_drift_and_applies_soft_tag_and_skip_signals() {
        let mut citypop_anchor = make_hit(
            "jp111111111",
            "Mariya Takeuchi - Plastic Love",
            "CityPopVinyl",
            Some(295.0),
            false,
            false,
            Some(320_000),
            true,
            false,
            2,
        );
        citypop_anchor.from_anchor_mix = true;

        let mut citypop_topic = make_hit(
            "jp222222222",
            "Anri - Last Summer Whisper",
            "Anri - Topic",
            Some(301.0),
            true,
            false,
            None,
            true,
            false,
            4,
        );
        citypop_topic.from_anchor_mix = true;

        let mut skipped_artist_hit = make_hit(
            "jp333333333",
            "Miki Matsubara - Stay With Me (City Pop 80s)",
            "Miki Matsubara - Topic",
            Some(312.0),
            true,
            false,
            Some(2_000_000),
            true,
            false,
            1,
        );
        skipped_artist_hit.from_anchor_mix = true;

        let western_sidebar = make_hit(
            "us999999999",
            "Eric Carmen - Hungry Eyes (Official HD Video)",
            "Eric Carmen",
            Some(246.0),
            true,
            true,
            Some(120_000_000),
            false,
            true,
            999,
        );

        let tags = vec!["city pop".to_string(), "80s".to_string(), "japanese".to_string()];
        let avoid = vec!["Miki Matsubara - Topic||Stay With Me".to_string()];
        let opts = DiscoverOptions {
            strict_mode: true,
            tags: &tags,
            avoid_artists: &avoid,
            seed_title: Some("山下達郎 - Ride On Time"),
            seed_artist: Some("Tatsuro Yamashita"),
        };

        let res = DiscoverRanker::curate(
            "seed0000000",
            Some(260.0),
            &[],
            &HashSet::new(),
            &[],
            vec![citypop_anchor, citypop_topic, skipped_artist_hit],
            vec![western_sidebar],
            4,
            &opts,
        );

        // In Strict mode, unrelated sidebar-only viral hits (e.g. Hungry Eyes, regional trending pop)
        // must NOT enter the pool at all when Mix/Tag candidates exist!
        assert_eq!(res.len(), 3);
        assert!(!res.iter().any(|r| r.id == "us999999999"));
        assert!(res[0].id == "jp222222222" || res[0].id == "jp111111111");
        assert!(res[1].id == "jp222222222" || res[1].id == "jp111111111");
        // Skipped artist must be pushed behind unskipped anchor tracks
        assert_eq!(res[2].id, "jp333333333");

        // Verify short tags like "80s" match properly and Japanese bracketed titles overlap for cooldown
        assert!(tag_matches_text("tatsuro yamashita ride on time 80s", "80s"));
        let k_jp1 = extract_artist_keys("山下達郎 Tatsuro Yamashita", "山下達郎 「SPARKLE」 Music Video (2023)");
        let k_jp2 = extract_artist_keys("レトロポップ", "山下達郎 【GET BACK IN LOVE】");
        let k_jp3 = extract_artist_keys("Kenny.T - City Pop Track", "あまく危険な香り - 山下達郎");
        assert!(artists_overlap(&k_jp1, &k_jp2));
        assert!(artists_overlap(&k_jp1, &k_jp3));
    }

    #[test]
    fn catches_mv_visualizer_and_collab_duplicate_versions() {
        assert!(DiscoverRanker::are_duplicate_titles(
            "SANTOS BRAVOS \"0%\" DEBUT VISUALIZER",
            "SANTOS BRAVOS “0%” Official MV"
        ));
        assert!(DiscoverRanker::are_duplicate_titles(
            "SANTOS BRAVOS - ORIGAMI",
            "SANTOS BRAVOS x &TEAM - “ORIGAMI” OFFICIAL MV"
        ));
        // Distinct songs by the same artist MUST NOT be treated as duplicates
        assert!(!DiscoverRanker::are_duplicate_titles(
            "SANTOS BRAVOS - ORIGAMI",
            "SANTOS BRAVOS - \"MHM\""
        ));
        assert!(!DiscoverRanker::are_duplicate_titles(
            "SANTOS BRAVOS \"0%\" DEBUT VISUALIZER",
            "SANTOS BRAVOS - \"MHM\""
        ));
        // Collaborator channel "HYBE LABELS y SANTOS BRAVOS" overlaps with title artist "SANTOS BRAVOS - ORIGAMI"
        let k1 = extract_artist_keys(
            "HYBE LABELS y SANTOS BRAVOS",
            "SANTOS BRAVOS \"0%\" DEBUT VISUALIZER",
        );
        let k2 = extract_artist_keys("Amanecer", "SANTOS BRAVOS - ORIGAMI");
        assert!(artists_overlap(&k1, &k2));

        // Bracketed fan upload `[SANTOS BRAVOS]` overlaps with multi-script TV upload, fan version, and radio cam
        let k_br = extract_artist_keys(
            "dazzl1t",
            "[SANTOS BRAVOS] 'Ella es el Hechizo (From HEXED)' (Color Coded)",
        );
        let k_tv = extract_artist_keys(
            "KBS WORLD TV",
            "SANTOS BRAVOS サントスブラボス 산토스브라보스 - VELOCIDAD",
        );
        assert!(artists_overlap(&k_br, &k_tv));
        assert!(artists_overlap_with_title(
            &k_br,
            &extract_artist_keys("Fer", "Gabriela (version santos bravos)"),
            "gabriela (version santos bravos)"
        ));
        assert!(artists_overlap_with_title(
            &k_br,
            &extract_artist_keys(
                "IDOL RADIO UNIVERSE",
                "[아돌라캠 4K] ✨최초공개✨ SANTOS BRAVOS (산토스 브라보)"
            ),
            "[아돌라캠 4k] ✨최초공개✨ santos bravos (산토스 브라보)"
        ));

        // Two distinct artists under the same mega-label ("HYBE LABELS y SANTOS BRAVOS" vs "HYBE LABELS y CORTIS") MUST NOT collide
        let k_cortis = extract_artist_keys(
            "HYBE LABELS y CORTIS",
            "CORTIS (코르티스) 'REDRED' Conceptual Performance Film",
        );
        assert!(!artists_overlap(&k1, &k_cortis));
    }

    #[test]
    fn filters_multilingual_seo_junk_tags_while_preserving_real_genres() {
        let samples = vec![
            TagSample {
                channel: "ChannelJP1".to_string(),
                keywords: vec![
                    "高音質".to_string(),
                    "歌詞".to_string(),
                    "音楽".to_string(),
                    "city pop".to_string(),
                    "80s".to_string(),
                    "clip officiel".to_string(),
                    "musikvideo".to_string(),
                    "testo".to_string(),
                    "가사".to_string(),
                    "完整版".to_string(),
                    "गाना".to_string(),
                    "فيديو كليب".to_string(),
                    "clipe oficial".to_string(),
                ],
            },
            TagSample {
                channel: "ChannelJP2".to_string(),
                keywords: vec![
                    "高音質".to_string(),
                    "歌詞".to_string(),
                    "音楽".to_string(),
                    "city pop".to_string(),
                    "80s".to_string(),
                    "clip officiel".to_string(),
                    "musikvideo".to_string(),
                    "testo".to_string(),
                    "가사".to_string(),
                    "完整版".to_string(),
                    "गाना".to_string(),
                    "فيديو كليب".to_string(),
                    "clipe oficial".to_string(),
                ],
            },
        ];

        let tags = DiscoverRanker::extract_consensus_tags(
            "Tatsuro Yamashita - Sparkle",
            "Tatsuro Yamashita",
            &samples,
            5,
        );
        assert_eq!(tags, vec!["80s".to_string(), "city pop".to_string()]);

        // Real genre/regional tags must NEVER be blocked by the SEO dictionary
        for real_genre in [
            "jpop",
            "kpop",
            "cpop",
            "bollywood",
            "chanson",
            "bossa nova",
            "city pop",
            "arabic pop",
            "anime",
            "japan",
        ] {
            assert!(
                !DiscoverRanker::is_seo_junk_tag(real_genre),
                "genre tag `{}` must not be treated as SEO junk",
                real_genre
            );
        }
    }

    #[test]
    fn deduplicates_reversed_lirik_titles_blocks_talk_shows_and_karaoke_without_blocking_lyrics() {
        // Reversed title order with foreign lyrics marker ("Lirik") must match as duplicate
        assert!(DiscoverRanker::are_duplicate_titles(
            "Stand By Me (Lirik) - Oasis",
            "Oasis - Stand By Me"
        ));
        // Subset containment catches radio/acoustic session duplicates of the same track
        assert!(DiscoverRanker::are_duplicate_titles(
            "Noel Gallagher - Wonderwall",
            "Noel Gallagher “Wonderwall” Live on the Stern Show (1997)"
        ));
        // Whole-word comparison NEVER confuses anagrams ("amor" vs "roma") or distinct songs by same artist
        assert!(!DiscoverRanker::are_duplicate_titles(
            "Artista - Amor",
            "Artista - Roma"
        ));
        assert!(!DiscoverRanker::are_duplicate_titles(
            "Oasis - Stand By Me",
            "Oasis - Don't Go Away"
        ));
        // Lyrics / Letra / Lirik titles MUST NOT be rejected as junk (great for avoiding MVs!)
        assert!(!DiscoverRanker::is_non_music_junk_title(
            "Oasis - Stand By Me (Letra)",
            false
        ));
        assert!(!DiscoverRanker::is_non_music_junk_title(
            "Stand By Me (Lirik) - Oasis",
            false
        ));
        // Spoken talk-shows and karaoke channels/titles ARE rejected
        assert!(DiscoverRanker::is_non_music_junk_title(
            "Noel Gallagher “Wonderwall” Live on the Stern Show (1997)",
            false
        ));
        assert!(DiscoverRanker::is_non_music_junk_channel("The Howard Stern Show"));
        assert!(DiscoverRanker::is_non_music_junk_channel("Sing King Karaoke"));
        // Medleys / mashups blocked
        assert!(DiscoverRanker::is_non_music_junk_title(
            "Brit Pop - 4 Songs in 4 Minutes | Parklife, Wonderwall",
            false
        ));
        // Artist + Title dedup catches "Oasis - Wonderwall" vs official "Wonderwall (Remastered)" by channel "Oasis"
        assert!(DiscoverRanker::are_duplicate_titles(
            &compose_dedup_label("Oasis - Wonderwall", "MAYELEVRSE"),
            &compose_dedup_label("Wonderwall (Remastered)", "Oasis")
        ));
        // While distinct artists sharing a 1-word song title ("Time") are NEVER confused!
        assert!(!DiscoverRanker::are_duplicate_titles(
            &compose_dedup_label("Time", "Pink Floyd - Topic"),
            &compose_dedup_label("Time", "Hans Zimmer - Topic")
        ));
    }
}
