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
    pub mix_rank: usize,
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
            "how to play",
            "guitar lesson",
            "piano lesson",
            "drum lesson",
            "vocal coach",
            "behind the scenes",
            "making of",
            "interview",
            "entrevista",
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

    /// Detects duplicate alternate versions of the same song
    /// (e.g. `SANTOS BRAVOS "0%" DEBUT VISUALIZER` vs `SANTOS BRAVOS “0%” Official MV`,
    /// `SANTOS BRAVOS - ORIGAMI` vs `SANTOS BRAVOS x &TEAM - “ORIGAMI” OFFICIAL MV`).
    pub fn are_duplicate_titles(title_a: &str, title_b: &str) -> bool {
        let ta = canonical_song_tokens(title_a);
        let tb = canonical_song_tokens(title_b);
        if ta.is_empty() || tb.is_empty() {
            return false;
        }
        // Exact canonical token equality
        if ta == tb {
            return true;
        }
        // Core song part match + shared artist/context token
        let core_a = canonical_song_tokens(&core_title_part(title_a));
        let core_b = canonical_song_tokens(&core_title_part(title_b));
        if !core_a.is_empty() && core_a == core_b {
            let shared_all = ta.intersection(&tb).count();
            if shared_all > core_a.len() || core_a.len() >= 2 {
                return true;
            }
        }
        // Strong subset match only when both share the core song part (prevents matching two different songs by the same artist)
        if !core_a.is_empty() && !core_b.is_empty() {
            let core_inter = core_a.intersection(&core_b).count();
            let core_min = core_a.len().min(core_b.len());
            if core_inter == core_min {
                let all_inter = ta.intersection(&tb).count();
                let all_min = ta.len().min(tb.len());
                if all_min >= 2 && all_inter * 4 >= all_min * 3 {
                    return true;
                }
            }
        }
        false
    }

    /// Merges Mix + Sidebar hits, filters non-music junk, scores studio quality & popularity,
    /// deduplicates alternate versions, and schedules tracks with a 2-song artist cooldown.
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
    ) -> Vec<SearchResultItem> {
        let allow_long_form = seed_duration.map(|d| d > 600.0).unwrap_or(false);
        let min_dur = 90.0_f64;
        let max_dur = if allow_long_form {
            (seed_duration.unwrap_or(900.0) * 2.5).max(3600.0)
        } else {
            600.0_f64
        };

        // Merge mix + sidebar hits by videoId (keeping Mix affinity + Sidebar view counts/badges)
        let mut merged: HashMap<String, RelatedRawHit> = HashMap::new();
        for hit in mix_hits {
            merged.entry(hit.id.clone()).or_insert(hit);
        }
        for hit in sidebar_hits {
            if let Some(existing) = merged.get_mut(&hit.id) {
                existing.from_sidebar = true;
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

        let mut scored: Vec<(i32, RelatedRawHit)> = Vec::new();
        for hit in merged.into_values() {
            if hit.id == seed_id || exclude_ids.contains(&hit.id) {
                continue;
            }
            if hit.is_live {
                continue;
            }
            if Self::is_non_music_junk_title(&hit.title, allow_long_form) {
                continue;
            }
            if let Some(dur) = hit.duration {
                if dur < min_dur || dur > max_dur {
                    continue;
                }
            }
            if exclude_titles
                .iter()
                .any(|ex| Self::are_duplicate_titles(&hit.title, ex))
            {
                continue;
            }

            let mut score: i32 = 0;
            if hit.from_mix {
                score += 90 - (hit.mix_rank.min(25) as i32) * 2;
            } else {
                score += 40;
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
            if let Some(views) = hit.view_count {
                if views >= 1_000_000 {
                    score += 22;
                } else if views >= 100_000 {
                    score += 12;
                } else if views < 5_000 && !hit.is_topic_channel && !hit.is_verified_artist {
                    score -= 45;
                }
            }
            scored.push((score, hit));
        }

        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.mix_rank.cmp(&b.1.mix_rank)));

        // Deduplicate alternate versions of the same song within the current candidate batch
        let mut unique_pool: Vec<RelatedRawHit> = Vec::with_capacity(scored.len());
        for (_, hit) in scored {
            if unique_pool
                .iter()
                .any(|kept| Self::are_duplicate_titles(&kept.title, &hit.title))
            {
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
        for q in ['"', '“', '\''] {
            if let Some(pos) = title.find(q) {
                let lead = title[..pos].trim();
                if lead.len() >= 2 && lead.len() <= 48 {
                    push_key(lead);
                }
                break;
            }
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

fn contains_whole_phrase(haystack_lower: &str, needle: &str) -> bool {
    if needle.len() < 5 || haystack_lower.len() < needle.len() {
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

    #[test]
    fn filters_non_music_junk_and_enforces_discover_quality_and_diversity() {
        let mix = vec![
            RelatedRawHit {
                id: "seed0000000".into(),
                title: "Seed Song".into(),
                channel: "BandA - Topic".into(),
                duration: Some(220.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 0,
            },
            RelatedRawHit {
                id: "junk1111111".into(),
                title: "BandA - Song REACTION & Review".into(),
                channel: "ReactorGuy".into(),
                duration: Some(300.0),
                is_live: false,
                is_topic_channel: false,
                is_verified_artist: false,
                view_count: Some(500_000),
                from_mix: true,
                from_sidebar: false,
                mix_rank: 1,
            },
            RelatedRawHit {
                id: "long1111111".into(),
                title: "1 Hour Classic Rock Mix".into(),
                channel: "MixChannel".into(),
                duration: Some(3600.0),
                is_live: false,
                is_topic_channel: false,
                is_verified_artist: false,
                view_count: Some(2_000_000),
                from_mix: true,
                from_sidebar: false,
                mix_rank: 2,
            },
            RelatedRawHit {
                id: "good1111111".into(),
                title: "Great Song One (Lyrics)".into(),
                channel: "BandB - Topic".into(),
                duration: Some(240.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 3,
            },
            RelatedRawHit {
                id: "good2222222".into(),
                title: "Another Song By BandB".into(),
                channel: "BandB - Topic".into(),
                duration: Some(215.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 4,
            },
            RelatedRawHit {
                id: "good4444444".into(),
                title: "BandA Second Song".into(),
                channel: "BandA - Topic".into(),
                duration: Some(230.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 1,
            },
            RelatedRawHit {
                id: "good3333333".into(),
                title: "Great Song Two".into(),
                channel: "BandC - Topic".into(),
                duration: Some(250.0),
                is_live: false,
                is_topic_channel: true,
                is_verified_artist: false,
                view_count: None,
                from_mix: true,
                from_sidebar: false,
                mix_rank: 5,
            },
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
        );
        assert_eq!(res.len(), 4);
        assert_eq!(res[0].id, "good1111111"); // BandB
        assert_eq!(res[1].id, "good3333333"); // BandC
        assert_eq!(res[2].id, "good4444444"); // BandA allowed now (2 songs after seed BandA!)
        assert_eq!(res[3].id, "good2222222"); // BandB allowed now (2 songs after res[0] BandB!)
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
}
