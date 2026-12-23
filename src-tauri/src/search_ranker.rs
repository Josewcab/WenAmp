use crate::youtube::{
    clean_music_title, is_official_audio_title, strip_topic_suffix, SearchResultItem,
};
use std::collections::{HashMap, HashSet};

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

    // Group into 5-second buckets and find the modal bucket (ties broken toward tighter/shorter clean duration)
    let mut buckets: HashMap<i64, Vec<f64>> = HashMap::new();
    for d in &durs {
        let key = (d / 5.0).round() as i64;
        buckets.entry(key).or_default().push(*d);
    }
    let best_bucket = buckets
        .into_iter()
        .max_by(|(ka, va), (kb, vb)| va.len().cmp(&vb.len()).then_with(|| kb.cmp(ka)))?;

    // Require at least 2 agreeing hits for a trustworthy mode
    if best_bucket.1.len() < 2 {
        return None;
    }
    let mut vals = best_bucket.1;
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(vals[vals.len() / 2])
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
}
