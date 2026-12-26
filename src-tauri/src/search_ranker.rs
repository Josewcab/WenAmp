use crate::youtube::{
    clean_music_title, is_official_audio_title, strip_topic_suffix, SearchResultItem,
};
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct RawSearchHit {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub duration: Option<f64>,
    pub view_count: Option<u64>,
    pub is_live: bool,
    pub is_topic_channel: bool,
    pub is_verified_artist: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanAudioReason {
    OfficialAudio,
    LyricsClean,
}

#[derive(Debug, Clone)]
pub struct CleanAudioChoice {
    pub item: SearchResultItem,
    pub reason: CleanAudioReason,
}

/// Dedicated ranking & composition engine for normal YouTube search results.
/// Completely decoupled from HTTP transport (`youtube.rs`) and Discover radio curation (`discover_ranker.rs`).
pub struct SearchRanker;

impl SearchRanker {
    /// Composes the curated music-first result list:
    /// - Artist search (2+ distinct Official Audio songs found):
    ///   up to 3 distinct Official Audio songs + 1 lyrics + 1 letra + 1 raw (all tagged accurately).
    /// - Song / homonymous / general search:
    ///   [Optional 1 Official Audio] + [up to 2 duration & views-ranked lyrics] +
    ///   [up to 2 duration & views-ranked letra] + [1 raw unaltered], strictly deduplicated by videoId.
    pub fn compose_curated(
        audio_hits: &[RawSearchHit],
        lyrics_hits: &[RawSearchHit],
        letra_hits: &[RawSearchHit],
        raw_hits: &[RawSearchHit],
    ) -> Vec<SearchResultItem> {
        let mut out = Vec::with_capacity(6);
        let mut seen: HashSet<String> = HashSet::new();

        let mut all_pool: Vec<&RawSearchHit> = Vec::new();
        let mut pool_ids: HashSet<&str> = HashSet::new();
        for hit in audio_hits
            .iter()
            .chain(lyrics_hits.iter())
            .chain(letra_hits.iter())
            .chain(raw_hits.iter())
        {
            if pool_ids.insert(hit.id.as_str()) {
                all_pool.push(hit);
            }
        }

        // Collect distinct Official Audio songs (prefer Topic channels first, then verified artist audio)
        let mut distinct_officials: Vec<&RawSearchHit> = Vec::new();
        for hit in audio_hits
            .iter()
            .filter(|h| !h.is_live && h.is_topic_channel)
            .chain(raw_hits.iter().filter(|h| !h.is_live && h.is_topic_channel))
            .chain(audio_hits.iter().filter(|h| is_strict_official_audio(h)))
            .chain(raw_hits.iter().filter(|h| is_strict_official_audio(h)))
        {
            if distinct_officials
                .iter()
                .any(|existing| are_same_song(existing, hit))
            {
                continue;
            }
            distinct_officials.push(hit);
            if distinct_officials.len() >= 3 {
                break;
            }
        }

        let ranked_lyrics = rank_candidates_by_duration_and_views(lyrics_hits, &all_pool);
        let ranked_letra = rank_candidates_by_duration_and_views(letra_hits, &all_pool);

        if distinct_officials.len() >= 2 {
            // Artist-style search: surface up to 3 distinct Official Audio tracks first,
            // then 1 lyrics + 1 letra + 1 raw for breadth & discovery.
            for hit in distinct_officials {
                if seen.insert(hit.id.clone()) {
                    out.push(hit_to_result(hit, true, true));
                }
            }
            for hit in ranked_lyrics {
                if !hit.is_live && seen.insert(hit.id.clone()) {
                    out.push(hit_to_result(hit, is_strict_official_audio(hit), true));
                    break;
                }
            }
            for hit in ranked_letra {
                if !hit.is_live && seen.insert(hit.id.clone()) {
                    out.push(hit_to_result(hit, is_strict_official_audio(hit), true));
                    break;
                }
            }
            for hit in raw_hits {
                if out.len() >= 6 {
                    break;
                }
                if seen.insert(hit.id.clone()) {
                    out.push(hit_to_result(hit, is_strict_official_audio(hit), false));
                    break;
                }
            }
            return out;
        }

        // Standard song / homonymous / podcast search:
        // 1. Official Audio (0 or 1)
        if let Some(hit) = distinct_officials.into_iter().next() {
            if seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, true, true));
            }
        }

        // 2. Up to 2 duration & views-ranked "lyrics" results
        let mut lyrics_added = 0usize;
        for hit in ranked_lyrics {
            if lyrics_added >= 2 {
                break;
            }
            if hit.is_live {
                continue;
            }
            if seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, is_strict_official_audio(hit), true));
                lyrics_added += 1;
            }
        }

        // 3. Up to 2 duration & views-ranked "letra" results
        let mut letra_added = 0usize;
        for hit in ranked_letra {
            if letra_added >= 2 {
                break;
            }
            if hit.is_live {
                continue;
            }
            if seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, is_strict_official_audio(hit), true));
                letra_added += 1;
            }
        }

        // 4. 1 raw unaltered result (ideal for podcasts, speeches, interviews, or original upload)
        for hit in raw_hits {
            if seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, is_strict_official_audio(hit), false));
                break;
            }
        }

        out
    }

    /// Composes direct search results when the user supplied an explicit modifier
    /// (e.g. `live`, `remix`, `podcast`, `lyrics`, `cover`), surfacing authentic Official Audio first.
    pub fn compose_direct(raw_hits: &[RawSearchHit], max_items: usize) -> Vec<SearchResultItem> {
        let mut out = Vec::with_capacity(max_items);
        let mut seen: HashSet<String> = HashSet::new();

        // Surface any authentic Official Audio hits first (can be multiple for artist queries!)
        for hit in raw_hits
            .iter()
            .filter(|h| !h.is_live && h.is_topic_channel)
            .chain(raw_hits.iter().filter(|h| is_strict_official_audio(h)))
        {
            if out.len() >= max_items {
                break;
            }
            if seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, true, true));
            }
        }

        for hit in raw_hits {
            if out.len() >= max_items {
                break;
            }
            if seen.insert(hit.id.clone()) {
                out.push(hit_to_result(hit, is_strict_official_audio(hit), false));
            }
        }

        out
    }

    /// Fast-path check after the first `"<query> audio"` lookup:
    /// returns an exact-song `- Topic` / verified `Official Audio` match immediately so the caller
    /// can skip the second lyrics lookup completely.
    pub fn pick_official_audio_fast(
        original: &RawSearchHit,
        audio_hits: &[RawSearchHit],
    ) -> Option<CleanAudioChoice> {
        if original.is_live || is_strict_official_audio(original) {
            return None;
        }
        let mut pool: Vec<&RawSearchHit> = vec![original];
        for h in audio_hits {
            if h.id != original.id {
                pool.push(h);
            }
        }
        pick_best_official_audio(original, audio_hits, &pool)
    }

    /// Selects a cleaner audio version (1. Official `- Topic` / `Official Audio`, 2. duration-modal
    /// & views-ranked clean lyrics/letra upload when the original is a Music Video or has intro/outro
    /// padding) for a Discover-recommended track, strictly preserving song identity and rejecting
    /// covers, karaoke, remixes, live versions or sped-up edits.
    /// Returns `None` when the original track should be kept as-is (safe fallback).
    pub fn pick_clean_audio_replacement(
        original: &RawSearchHit,
        audio_hits: &[RawSearchHit],
        lyrics_hits: &[RawSearchHit],
    ) -> Option<CleanAudioChoice> {
        if original.is_live || is_strict_official_audio(original) {
            return None;
        }

        let mut all_pool: Vec<&RawSearchHit> = vec![original];
        let mut seen_ids: HashSet<&str> = HashSet::new();
        seen_ids.insert(original.id.as_str());
        for hit in audio_hits.iter().chain(lyrics_hits.iter()) {
            if seen_ids.insert(hit.id.as_str()) {
                all_pool.push(hit);
            }
        }

        // Priority 1: Exact-song Official Audio (`- Topic` or verified Official Audio)
        let combined_refs: Vec<RawSearchHit> = audio_hits
            .iter()
            .chain(lyrics_hits.iter())
            .cloned()
            .collect();
        if let Some(official) = pick_best_official_audio(original, &combined_refs, &all_pool) {
            return Some(official);
        }

        // Priority 2: Clean Lyrics / Letra upload ranked with the same duration-mode + views logic
        // used by normal search — only when the original is a Music Video OR exceeds the modal
        // duration by >= 10s (signaling MV intro/outro padding even when unlabeled).
        let same_song_non_mv: Vec<&RawSearchHit> = all_pool
            .iter()
            .copied()
            .filter(|h| {
                h.id != original.id
                    && !h.is_live
                    && is_strict_same_song_for_upgrade(original, h)
                    && !has_version_variant_mismatch(&original.title, &h.title)
                    && !is_music_video_like(&h.title, &h.channel)
            })
            .collect();

        if same_song_non_mv.is_empty() {
            return None;
        }

        let modal_dur = cluster_reference_duration(&same_song_non_mv);
        let orig_is_mv = is_music_video_like(&original.title, &original.channel);
        let orig_has_extra_padding = match (original.duration, modal_dur) {
            (Some(od), Some(md)) => od - md >= 10.0,
            _ => false,
        };

        if !orig_is_mv && !orig_has_extra_padding {
            return None;
        }

        // Build candidate list prioritizing lyrics_hits first, then clean non-MV audio_hits
        let mut eligible: Vec<RawSearchHit> = Vec::new();
        let mut elig_seen: HashSet<&str> = HashSet::new();
        for hit in lyrics_hits.iter().chain(audio_hits.iter()) {
            if hit.id == original.id || hit.is_live || !elig_seen.insert(hit.id.as_str()) {
                continue;
            }
            if !is_strict_same_song_for_upgrade(original, hit) {
                continue;
            }
            if has_version_variant_mismatch(&original.title, &hit.title) {
                continue;
            }
            if is_music_video_like(&hit.title, &hit.channel) {
                continue;
            }
            if !is_plausible_clean_duration(original.duration, hit.duration, false) {
                continue;
            }
            // Guard against tiny zero-view fan reuploads when view count is reported
            if let Some(views) = hit.view_count {
                if views < 5_000 {
                    continue;
                }
            }
            // If we have a trustworthy modal duration, require candidate to match it closely
            if let (Some(md), Some(cd)) = (modal_dur, hit.duration) {
                if (cd - md).abs() > 12.0 {
                    continue;
                }
            }
            // If we're upgrading specifically because original was longer than the modal duration,
            // ensure the replacement actually trims the padding.
            if orig_has_extra_padding && !orig_is_mv {
                if let (Some(od), Some(cd)) = (original.duration, hit.duration) {
                    if cd > od - 5.0 {
                        continue;
                    }
                }
            }
            eligible.push(hit.clone());
        }

        if eligible.is_empty() {
            return None;
        }

        // Rank with the same modal-duration & view-count scorer as normal search
        let ranked = rank_candidates_by_duration_and_views(&eligible, &same_song_non_mv);
        let winner = ranked.into_iter().next()?;
        let mut item = hit_to_result(winner, false, true);
        // Preserve the recognizable clean title/artist formatting when the lyrics uploader used a fan channel name
        if item.title.is_empty() {
            item.title = clean_music_title(&original.title);
        }
        Some(CleanAudioChoice {
            item,
            reason: CleanAudioReason::LyricsClean,
        })
    }
}

fn is_strict_official_audio(hit: &RawSearchHit) -> bool {
    if hit.is_live {
        return false;
    }
    if hit.is_topic_channel {
        return true;
    }
    hit.is_verified_artist && is_official_audio_title(&hit.title)
}

pub fn is_music_video_like(title: &str, channel: &str) -> bool {
    let lower = title.to_lowercase();
    if is_official_audio_title(&lower) {
        return false;
    }
    let has_mv_marker = lower.contains("official video")
        || lower.contains("official music video")
        || lower.contains("music video")
        || lower.contains("video oficial")
        || lower.contains("video musical")
        || lower.contains("videoclip")
        || lower.contains("official mv")
        || lower.contains("(mv)")
        || lower.contains("[mv]")
        || lower.contains(" m/v")
        || lower.contains("short film")
        || lower.contains("official film");
    if has_mv_marker {
        return true;
    }
    let ch_lower = channel.trim().to_lowercase();
    let has_lyric_marker = lower.contains("lyric") || lower.contains("letra");
    ch_lower.ends_with("vevo") && !has_lyric_marker
}

fn contains_word_or_phrase(haystack_lower: &str, needle: &str) -> bool {
    let words: Vec<&str> = haystack_lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let needle_words: Vec<&str> = needle
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if needle_words.is_empty() || words.len() < needle_words.len() {
        return false;
    }
    words
        .windows(needle_words.len())
        .any(|win| win == needle_words.as_slice())
}

fn has_version_variant_mismatch(orig_title: &str, cand_title: &str) -> bool {
    const VERSION_MODIFIERS: &[&str] = &[
        "cover",
        "karaoke",
        "instrumental",
        "remix",
        "live",
        "directo",
        "concierto",
        "concert",
        "en vivo",
        "acoustic",
        "acustico",
        "acústico",
        "unplugged",
        "sped up",
        "speed up",
        "slowed",
        "reverb",
        "nightcore",
        "8d",
        "mashup",
        "reaction",
        "reacción",
        "tutorial",
        "choreography",
        "dance practice",
        "teaser",
        "trailer",
        "parody",
        "parodia",
        "piano cover",
        "guitar cover",
        "drum cover",
        "bass boosted",
        "extended",
        "1 hour",
        "10 hours",
        "loop",
    ];
    let orig_low = orig_title.to_lowercase();
    let cand_low = cand_title.to_lowercase();

    for &m in VERSION_MODIFIERS {
        let orig_has = contains_word_or_phrase(&orig_low, m);
        let cand_has = contains_word_or_phrase(&cand_low, m);
        // Reject if candidate introduces any modifier not present in original
        if cand_has && !orig_has {
            return true;
        }
        // Reject if original explicitly was live/acoustic/remix/instrumental/cover and candidate drops it
        if orig_has
            && !cand_has
            && matches!(
                m,
                "live"
                    | "directo"
                    | "en vivo"
                    | "acoustic"
                    | "acustico"
                    | "acústico"
                    | "unplugged"
                    | "remix"
                    | "instrumental"
                    | "cover"
            )
        {
            return true;
        }
    }
    false
}

fn is_plausible_clean_duration(
    orig_dur: Option<f64>,
    cand_dur: Option<f64>,
    is_official_audio: bool,
) -> bool {
    let Some(cd) = cand_dur else {
        return is_official_audio;
    };
    if cd < 50.0 {
        return false;
    }
    let Some(od) = orig_dur else {
        return cd <= 900.0;
    };
    // Avoid replacements notably longer than original (outros / loops / extended mixes)
    if cd > od + 12.0 {
        return false;
    }
    // Avoid truncated snippets / previews, while allowing cinematic MVs (e.g. 7-min MV -> 4-min master)
    let min_ratio = if is_official_audio { 0.40 } else { 0.55 };
    if od > 0.0 && cd < (od * min_ratio).max(60.0) {
        return false;
    }
    true
}

fn is_strict_same_song_for_upgrade(original: &RawSearchHit, cand: &RawSearchHit) -> bool {
    if are_same_song(original, cand) {
        return true;
    }
    // Mix renderers often omit `ownerBadges`, so `original.is_verified_artist` may be false even
    // when `original.channel` is the real artist (e.g. title="Hello", channel="Adele").
    // Retry matching with `original` treated as an artist-channel item when title lacks a separator.
    let title_low = original.title.to_lowercase();
    let has_sep = title_low.contains(" - ")
        || title_low.contains(" — ")
        || title_low.contains(" – ")
        || title_low.contains(" by ");
    if !has_sep && !original.channel.trim().is_empty() && original.channel != "YouTube" {
        let mut enriched = original.clone();
        enriched.is_verified_artist = true;
        return are_same_song(&enriched, cand);
    }
    false
}

fn pick_best_official_audio(
    original: &RawSearchHit,
    candidates: &[RawSearchHit],
    all_pool: &[&RawSearchHit],
) -> Option<CleanAudioChoice> {
    let mut best: Option<(i32, u64, &RawSearchHit)> = None;
    let mut seen: HashSet<&str> = HashSet::new();

    for cand in candidates {
        if cand.id == original.id || !seen.insert(cand.id.as_str()) {
            continue;
        }
        if !is_strict_official_audio(cand) {
            continue;
        }
        if !is_strict_same_song_for_upgrade(original, cand) {
            continue;
        }
        if has_version_variant_mismatch(&original.title, &cand.title) {
            continue;
        }
        if !is_plausible_clean_duration(original.duration, cand.duration, true) {
            continue;
        }

        let mut score: i32 = if cand.is_topic_channel { 100 } else { 80 };
        if let (Some(od), Some(cd)) = (original.duration, cand.duration) {
            // Slight bonus when official audio trims MV intro/outro cleanly
            if od - cd >= 8.0 && od - cd <= 120.0 {
                score += 12;
            }
        }
        let cluster: Vec<&RawSearchHit> = all_pool
            .iter()
            .copied()
            .filter(|other| is_strict_same_song_for_upgrade(cand, other))
            .collect();
        if let (Some(ref_dur), Some(cd)) = (cluster_reference_duration(&cluster), cand.duration) {
            if (cd - ref_dur).abs() <= 6.0 {
                score += 10;
            }
        }
        let views = cand.view_count.unwrap_or(0);
        if best
            .as_ref()
            .map(|(bs, bv, _)| (score, views) > (*bs, *bv))
            .unwrap_or(true)
        {
            best = Some((score, views, cand));
        }
    }

    let (_, _, winner) = best?;
    let mut item = hit_to_result(winner, true, true);
    // Keep clean artist name without " - Topic" suffix when presenting Official Audio
    item.artist = strip_topic_suffix(&item.artist).to_string();
    Some(CleanAudioChoice {
        item,
        reason: CleanAudioReason::OfficialAudio,
    })
}

fn hit_to_result(
    hit: &RawSearchHit,
    is_official_audio: bool,
    clean_title: bool,
) -> SearchResultItem {
    let title = if clean_title {
        clean_music_title(&hit.title)
    } else {
        hit.title.trim().to_string()
    };
    SearchResultItem {
        id: hit.id.clone(),
        title,
        artist: hit.channel.clone(),
        duration: hit.duration,
        source: "remote".to_string(),
        target: format!("https://www.youtube.com/watch?v={}", hit.id),
        is_official_audio,
        is_live: hit.is_live,
    }
}

fn song_identity_tokens(hit: &RawSearchHit) -> HashSet<String> {
    const STOP: &[&str] = &[
        "the", "a", "an", "of", "to", "in", "on", "at", "by", "for", "and", "or", "el", "la",
        "los", "las", "de", "del", "en", "y", "con", "por", "para", "official", "oficial",
        "video", "music", "audio", "lyrics", "lyric", "letra", "letras", "hd", "hq", "4k",
        "vevo", "topic", "tema", "records", "channel", "tv", "mv", "visualizer",
    ];
    let clean_t = clean_music_title(&hit.title);
    let clean_c = strip_topic_suffix(&hit.channel);
    // Include channel tokens only for Topic/Artist channels so random fan channels ("7clouds")
    // don't pollute song identity matching.
    let combined = if hit.is_topic_channel || hit.is_verified_artist {
        format!("{} {}", clean_t, clean_c)
    } else {
        clean_t
    };

    combined
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2 && !STOP.contains(w))
        .map(|w| w.to_string())
        .collect()
}

fn title_only_tokens(hit: &RawSearchHit) -> HashSet<String> {
    const STOP: &[&str] = &[
        "the", "a", "an", "of", "to", "in", "on", "at", "by", "for", "and", "or", "el", "la",
        "los", "las", "de", "del", "en", "y", "con", "por", "para", "official", "oficial",
        "video", "music", "audio", "lyrics", "lyric", "letra", "letras", "hd", "hq", "4k",
        "vevo", "topic", "tema", "records", "channel", "tv", "mv", "visualizer",
    ];
    clean_music_title(&hit.title)
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2 && !STOP.contains(w))
        .map(|w| w.to_string())
        .collect()
}

fn are_same_song(a: &RawSearchHit, b: &RawSearchHit) -> bool {
    if a.id == b.id {
        return true;
    }
    let ta = song_identity_tokens(a);
    let tb = song_identity_tokens(b);
    if ta.is_empty() || tb.is_empty() {
        return false;
    }
    let inter = ta.intersection(&tb).count();
    let min_len = ta.len().min(tb.len());
    if min_len >= 2 && inter * 4 >= min_len * 3 {
        return true;
    }
    // Single-word song titles (e.g. "Hello" by Adele - Topic vs "Adele - Hello" by 7clouds)
    let title_a = title_only_tokens(a);
    let title_b = title_only_tokens(b);
    if title_a.len() == 1 && !title_b.is_empty() {
        let only = title_a.iter().next().unwrap();
        if title_b.contains(only) {
            let chan_a: HashSet<String> = strip_topic_suffix(&a.channel)
                .to_lowercase()
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| w.chars().count() >= 2)
                .map(|w| w.to_string())
                .collect();
            if chan_a.iter().any(|cw| tb.contains(cw)) {
                return true;
            }
        }
    }
    if title_b.len() == 1 && !title_a.is_empty() {
        let only = title_b.iter().next().unwrap();
        if title_a.contains(only) {
            let chan_b: HashSet<String> = strip_topic_suffix(&b.channel)
                .to_lowercase()
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| w.chars().count() >= 2)
                .map(|w| w.to_string())
                .collect();
            if chan_b.iter().any(|cw| ta.contains(cw)) {
                return true;
            }
        }
    }
    false
}

/// Computes reference duration for a song cluster:
/// 1. Official Audio (- Topic / Verified Artist Official Audio) duration if present (exact master).
/// 2. Otherwise mode in 5-second buckets among non-live cluster members (immune to +20s outros & loops).
fn cluster_reference_duration(members: &[&RawSearchHit]) -> Option<f64> {
    if let Some(d) = members
        .iter()
        .find(|h| is_strict_official_audio(h) && h.duration.is_some())
        .and_then(|h| h.duration)
    {
        return Some(d);
    }

    let durs: Vec<f64> = members
        .iter()
        .filter(|h| !h.is_live)
        .filter_map(|h| h.duration)
        .filter(|&d| d >= 30.0)
        .collect();
    if durs.len() < 2 {
        return None;
    }

    // Sliding-window mode (±4s neighborhood, immune to fixed bucket boundary splits like 337s vs 338s;
    // ties broken toward the tighter/shorter clean duration).
    let mut best_cluster: Vec<f64> = Vec::new();
    let mut best_median = f64::INFINITY;
    for &center in &durs {
        let mut neighbors: Vec<f64> = durs
            .iter()
            .copied()
            .filter(|&x| (x - center).abs() <= 4.0)
            .collect();
        if neighbors.len() < 2 {
            continue;
        }
        neighbors.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median = neighbors[neighbors.len() / 2];
        let is_better = neighbors.len() > best_cluster.len()
            || (neighbors.len() == best_cluster.len() && median < best_median);
        if is_better {
            best_cluster = neighbors;
            best_median = median;
        }
    }

    if best_cluster.len() < 2 {
        return None;
    }
    Some(best_median)
}

/// Ranks candidates within a lyrics/letra bucket using:
/// 1. YouTube natural relevance baseline
/// 2. Duration closeness to that song's Official Audio or 5s modal cluster (blocks +20s outros & sped-up edits
///    without penalizing distinct homonymous songs like Limp Bizkit "Rollin'" vs Adele "Rolling in the Deep")
/// 3. View-count quality signal (promotes established high-view uploads, demotes tiny non-official reuploads)
fn rank_candidates_by_duration_and_views<'a>(
    candidates: &'a [RawSearchHit],
    all_pool: &[&RawSearchHit],
) -> Vec<&'a RawSearchHit> {
    let mut scored: Vec<(i32, usize, &'a RawSearchHit)> = candidates
        .iter()
        .enumerate()
        .map(|(idx, hit)| {
            // Preserve YouTube's natural relevance ordering as baseline
            let mut score: i32 = 100 - (idx as i32) * 8;
            if let Some(dur) = hit.duration {
                let cluster: Vec<&RawSearchHit> = all_pool
                    .iter()
                    .copied()
                    .filter(|other| are_same_song(hit, other))
                    .collect();
                if let Some(ref_dur) = cluster_reference_duration(&cluster) {
                    let delta = dur - ref_dur;
                    let abs_delta = delta.abs();
                    if abs_delta <= 6.0 {
                        score += 40;
                    } else if abs_delta <= 12.0 {
                        score += 15;
                    } else if delta > 25.0 {
                        // Strong signal of long outro ("subscribe!") or music-video intro
                        score -= 45;
                    } else if delta > 12.0 {
                        score -= 25;
                    } else if delta < -12.0 {
                        // Likely sped-up or cut version
                        score -= 35;
                    }
                }
            }
            if let Some(views) = hit.view_count {
                if views >= 1_000_000 {
                    score += 16;
                } else if views >= 100_000 {
                    score += 8;
                } else if views < 5_000 && !hit.is_topic_channel && !hit.is_verified_artist {
                    score -= 20;
                }
            }
            if is_strict_official_audio(hit) {
                score += 20;
            }
            (score, idx, hit)
        })
        .collect();

    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.2.view_count.unwrap_or(0).cmp(&a.2.view_count.unwrap_or(0)))
            .then_with(|| a.1.cmp(&b.1))
    });
    scored.into_iter().map(|(_, _, h)| h).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_hit(
        id: &str,
        title: &str,
        channel: &str,
        dur: Option<f64>,
        topic: bool,
        verified_artist: bool,
        views: Option<u64>,
    ) -> RawSearchHit {
        RawSearchHit {
            id: id.to_string(),
            title: title.to_string(),
            channel: channel.to_string(),
            duration: dur,
            view_count: views,
            is_live: false,
            is_topic_channel: topic,
            is_verified_artist: verified_artist,
        }
    }

    #[test]
    fn composes_official_plus_2_lyrics_plus_2_letra_plus_1_raw_deduped() {
        let audio = vec![mk_hit(
            "off11111111",
            "Time",
            "Pink Floyd - Topic",
            Some(413.0),
            true,
            false,
            Some(25_000_000),
        )];
        let lyrics = vec![
            mk_hit(
                "off11111111",
                "Time",
                "Pink Floyd - Topic",
                Some(413.0),
                true,
                false,
                Some(25_000_000),
            ),
            mk_hit(
                "lyr11111111",
                "Pink Floyd - Time (Lyrics)",
                "7clouds",
                Some(414.0),
                false,
                false,
                Some(4_000_000),
            ),
            mk_hit(
                "lyr22222222",
                "Time [Official Lyric Video]",
                "LyricVibes",
                Some(410.0),
                false,
                false,
                Some(500_000),
            ),
        ];
        let letra = vec![
            mk_hit(
                "lyr11111111",
                "Pink Floyd - Time (Lyrics)",
                "7clouds",
                Some(414.0),
                false,
                false,
                Some(4_000_000),
            ),
            mk_hit(
                "let11111111",
                "Pink Floyd - Time (Letra)",
                "SubEsp",
                Some(412.0),
                false,
                false,
                Some(800_000),
            ),
            mk_hit(
                "let22222222",
                "Time | Letra Español",
                "MusicaLetras",
                Some(415.0),
                false,
                false,
                Some(200_000),
            ),
        ];
        let raw = vec![
            mk_hit(
                "off11111111",
                "Time",
                "Pink Floyd - Topic",
                Some(413.0),
                true,
                false,
                Some(25_000_000),
            ),
            mk_hit(
                "raw11111111",
                "Pink Floyd - Time (Official Music Video)",
                "Pink Floyd",
                Some(425.0),
                false,
                true,
                Some(90_000_000),
            ),
        ];

        let res = SearchRanker::compose_curated(&audio, &lyrics, &letra, &raw);
        assert_eq!(res.len(), 6);
        assert_eq!(res[0].id, "off11111111");
        assert!(res[0].is_official_audio);
        assert_eq!(res[1].id, "lyr11111111");
        assert_eq!(res[1].title, "Pink Floyd - Time");
        assert_eq!(res[2].id, "lyr22222222");
        assert_eq!(res[2].title, "Time");
        assert_eq!(res[3].id, "let11111111");
        assert_eq!(res[4].id, "let22222222");
        assert_eq!(res[5].id, "raw11111111");
        assert_eq!(res[5].title, "Pink Floyd - Time (Official Music Video)");
    }

    #[test]
    fn omits_official_slot_when_none_present() {
        let audio = vec![mk_hit(
            "fan11111111",
            "Some Podcast Ep 1",
            "PodcastChannel",
            Some(3600.0),
            false,
            false,
            Some(120_000),
        )];
        let lyrics = vec![mk_hit(
            "lyr11111111",
            "Podcast Clip (Lyrics)",
            "ClipChan",
            Some(120.0),
            false,
            false,
            Some(10_000),
        )];
        let letra = vec![];
        let raw = vec![mk_hit(
            "raw11111111",
            "Some Podcast Full Episode",
            "PodcastChannel",
            Some(3600.0),
            false,
            false,
            Some(120_000),
        )];

        let res = SearchRanker::compose_curated(&audio, &lyrics, &letra, &raw);
        assert_eq!(res.len(), 2);
        assert!(!res[0].is_official_audio);
        assert_eq!(res[0].id, "lyr11111111");
        assert_eq!(res[1].id, "raw11111111");
    }

    #[test]
    fn artist_search_tags_multiple_official_audio_tracks() {
        let audio = vec![
            mk_hit("ade11111111", "Hello", "Adele - Topic", Some(295.0), true, false, Some(50_000_000)),
            mk_hit("ade22222222", "Rolling in the Deep", "Adele - Topic", Some(228.0), true, false, Some(40_000_000)),
            mk_hit("ade33333333", "Someone Like You", "Adele - Topic", Some(285.0), true, false, Some(30_000_000)),
        ];
        let lyrics = vec![mk_hit(
            "lyr11111111",
            "Adele - Set Fire to the Rain (Lyrics)",
            "7clouds",
            Some(242.0),
            false,
            false,
            Some(10_000_000),
        )];
        let letra = vec![mk_hit(
            "let11111111",
            "Adele - Easy On Me (Letra)",
            "SubEsp",
            Some(224.0),
            false,
            false,
            Some(2_000_000),
        )];
        let raw = vec![mk_hit(
            "raw11111111",
            "Adele - Hello (Official Music Video)",
            "Adele",
            Some(366.0),
            false,
            true,
            Some(3_000_000_000),
        )];

        let res = SearchRanker::compose_curated(&audio, &lyrics, &letra, &raw);
        assert_eq!(res.len(), 6);
        assert!(res[0].is_official_audio);
        assert!(res[1].is_official_audio);
        assert!(res[2].is_official_audio);
        assert!(!res[3].is_official_audio);
        assert!(!res[4].is_official_audio);
        assert!(!res[5].is_official_audio);
    }

    #[test]
    fn ranks_clean_lyrics_above_outro_padded_uploads_without_hurting_homonyms() {
        // Adele - Rolling in the Deep master is 228s; lyrics[0] has +28s subscribe outro, lyrics[2] is clean 229s.
        // Limp Bizkit - Rollin' (213s) is a distinct homonymous song and must NOT be penalized against Adele!
        let audio = vec![mk_hit(
            "ade11111111",
            "Rolling in the Deep",
            "Adele - Topic",
            Some(228.0),
            true,
            false,
            Some(50_000_000),
        )];
        let lyrics = vec![
            mk_hit("outro111111", "Adele - Rolling in the Deep (Lyrics)", "OutroChannel", Some(256.0), false, false, Some(200_000)),
            mk_hit("limp1111111", "Limp Bizkit - Rollin' (Lyrics)", "RockLyrics", Some(213.0), false, false, Some(1_500_000)),
            mk_hit("clean111111", "Adele - Rolling in the Deep (Lyrics)", "CleanLyrics", Some(229.0), false, false, Some(5_000_000)),
        ];
        let letra = vec![];
        let raw = vec![];

        let res = SearchRanker::compose_curated(&audio, &lyrics, &letra, &raw);
        assert_eq!(res.len(), 3);
        assert_eq!(res[0].id, "ade11111111");
        // Clean Adele (229s) and distinct Limp Bizkit (213s) beat the +28s outro upload (256s)!
        let picked_ids: Vec<&str> = res[1..].iter().map(|r| r.id.as_str()).collect();
        assert!(picked_ids.contains(&"clean111111"));
        assert!(picked_ids.contains(&"limp1111111"));
        assert!(!picked_ids.contains(&"outro111111"));
    }

    #[test]
    fn prefers_popular_clean_lyrics_over_tiny_reuploads_without_penalizing_topic() {
        // Among equally clean duration uploads, a 2M-view upload outranks a 400-view reupload;
        // meanwhile a low-view Official "- Topic" track (new indie release) still keeps slot 0!
        let audio = vec![mk_hit(
            "indie_topic",
            "Midnight Echo",
            "IndieBand - Topic",
            Some(210.0),
            true,
            false,
            Some(900),
        )];
        let lyrics = vec![
            mk_hit("tiny_reup11", "IndieBand - Midnight Echo (Lyrics)", "RandomReup", Some(211.0), false, false, Some(400)),
            mk_hit("mid_views11", "IndieBand - Midnight Echo (Lyrics)", "GoodChannel", Some(210.0), false, false, Some(250_000)),
            mk_hit("big_views11", "IndieBand - Midnight Echo (Lyrics)", "7clouds", Some(210.0), false, false, Some(3_400_000)),
        ];

        let res = SearchRanker::compose_curated(&audio, &lyrics, &[], &[]);
        assert_eq!(res.len(), 3);
        assert_eq!(res[0].id, "indie_topic");
        assert!(res[0].is_official_audio);
        assert_eq!(res[1].id, "big_views11");
        assert_eq!(res[2].id, "mid_views11");
    }

    #[test]
    fn upgrades_music_video_to_topic_official_audio() {
        let orig = mk_hit(
            "mv111111111",
            "Juanes - La Vida Es Un Ratico (Official Music Video)",
            "JuanesVEVO",
            Some(292.0),
            false,
            true,
            Some(85_000_000),
        );
        let audio = vec![mk_hit(
            "top11111111",
            "La Vida Es Un Ratico",
            "Juanes - Topic",
            Some(244.0),
            true,
            false,
            Some(12_000_000),
        )];
        let fast = SearchRanker::pick_official_audio_fast(&orig, &audio)
            .expect("should immediately upgrade MV to Topic audio");
        assert_eq!(fast.item.id, "top11111111");
        assert_eq!(fast.reason, CleanAudioReason::OfficialAudio);
        assert_eq!(fast.item.artist, "Juanes");
        assert!(fast.item.is_official_audio);
    }

    #[test]
    fn upgrades_music_video_to_modal_lyrics_when_no_topic_exists() {
        let orig = mk_hit(
            "mv222222222",
            "El Canto del Loco - Besos (Official Video)",
            "El Canto del Loco",
            Some(265.0), // +50s intro/outro
            false,
            true,
            Some(40_000_000),
        );
        let lyrics = vec![
            mk_hit("outro222222", "El Canto del Loco - Besos (Letra)", "OutroSubs", Some(248.0), false, false, Some(300_000)),
            mk_hit("clean222222", "El Canto del Loco - Besos (Letra)", "MusicaLetras", Some(215.0), false, false, Some(2_400_000)),
            mk_hit("clean222223", "El Canto del Loco - Besos (Lyrics)", "PopEsp", Some(214.0), false, false, Some(900_000)),
        ];
        let picked = SearchRanker::pick_clean_audio_replacement(&orig, &[], &lyrics)
            .expect("should upgrade MV to clean modal-duration lyrics");
        assert_eq!(picked.item.id, "clean222222");
        assert_eq!(picked.reason, CleanAudioReason::LyricsClean);
    }

    #[test]
    fn upgrades_unlabeled_padded_video_via_modal_duration() {
        // Many official MVs omit "(Official Video)" in their title, but have a 45s intro
        let orig = mk_hit(
            "mv333333333",
            "Daft Punk - Instant Crush",
            "Daft Punk",
            Some(375.0),
            false,
            false,
            Some(600_000_000),
        );
        let lyrics = vec![
            mk_hit("lyr33333331", "Daft Punk - Instant Crush (Lyrics)", "7clouds", Some(337.0), false, false, Some(8_000_000)),
            mk_hit("lyr33333332", "Daft Punk - Instant Crush (Letra)", "SubEsp", Some(338.0), false, false, Some(1_200_000)),
        ];
        let picked = SearchRanker::pick_clean_audio_replacement(&orig, &[], &lyrics)
            .expect("should detect +37s padding via duration mode and pick clean lyrics");
        assert_eq!(picked.item.id, "lyr33333331");
        assert_eq!(picked.reason, CleanAudioReason::LyricsClean);
    }

    #[test]
    fn keeps_clean_fan_upload_when_no_topic_and_no_padding() {
        let orig = mk_hit(
            "jp111111111",
            "Tatsuro Yamashita - Magic Ways",
            "rimo_p",
            Some(286.0),
            false,
            false,
            Some(1_200_000),
        );
        let lyrics = vec![
            mk_hit("jp222222222", "Tatsuro Yamashita - Magic Ways (Lyrics)", "RandomFan", Some(286.0), false, false, Some(80_000)),
        ];
        assert!(SearchRanker::pick_clean_audio_replacement(&orig, &[], &lyrics).is_none());
    }

    #[test]
    fn rejects_covers_karaoke_sped_up_and_live_substitutes() {
        let orig = mk_hit(
            "mv444444444",
            "Coldplay - Yellow (Official Video)",
            "Coldplay",
            Some(273.0),
            false,
            true,
            Some(900_000_000),
        );
        let bad = vec![
            mk_hit("cov11111111", "Coldplay - Yellow (Acoustic Cover)", "Singer", Some(265.0), false, false, Some(5_000_000)),
            mk_hit("kar11111111", "Coldplay - Yellow (Karaoke)", "SingKing", Some(268.0), false, false, Some(4_000_000)),
            mk_hit("spd11111111", "Coldplay - Yellow (Sped Up Lyrics)", "TikTokEdits", Some(210.0), false, false, Some(3_000_000)),
            mk_hit("liv11111111", "Coldplay - Yellow (Live in Buenos Aires)", "Coldplay", Some(270.0), false, true, Some(10_000_000)),
        ];
        assert!(SearchRanker::pick_clean_audio_replacement(&orig, &bad, &bad).is_none());
    }

    #[test]
    fn skips_already_official_topic_track() {
        let orig = mk_hit(
            "top99999999",
            "Sparkle",
            "Tatsuro Yamashita - Topic",
            Some(255.0),
            true,
            false,
            Some(10_000_000),
        );
        let other = vec![mk_hit(
            "lyr99999999",
            "Tatsuro Yamashita - Sparkle (Lyrics)",
            "CityPopFan",
            Some(254.0),
            false,
            false,
            Some(2_000_000),
        )];
        assert!(SearchRanker::pick_clean_audio_replacement(&orig, &other, &other).is_none());
    }
}
