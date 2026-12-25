//! macOS-specific (`WKWebView` / `AVFoundation` / `CoreMedia`) audio streaming compatibility layer.
//!
//! Kept strictly separate from Windows (`WebView2` / Chromium) and Linux (`WebKitGTK` / GStreamer)
//! so platform-specific media engine quirks never cross-contaminate each other.
//!
//! Compiled into the production binary ONLY on `#[cfg(target_os = "macos")]` (and also compiled
//! under `#[cfg(test)]` so all unit tests run on every OS in CI and local dev).

use axum::body::Bytes;
use futures_util::{stream, Stream, StreamExt};
use url::Url;

/// On macOS, `WKWebView`'s WebM reader stops after receiving a 1 MB `206` response to an open-ended
/// `Range: bytes=0-` request. Bounding open-ended googlevideo ranges up to 16 MB satisfies
/// googlevideo's bounded-range requirement while delivering full songs without cutting them off.
pub const MACOS_GOOGLEVIDEO_MAX_CHUNK_BYTES: u64 = 16 * 1024 * 1024;

/// Maximum header bytes buffered while scanning for `ftyp` + `moov` at the start of an `audio/mp4`
/// stream. YouTube `itag 140` headers are typically ~700–1500 bytes (fits in the first TCP packet).
pub const MAX_MP4_HEADER_SCAN_BYTES: usize = 64 * 1024;

/// Format preference bonus for macOS `AVFoundation` / CoreAudio:
/// strongly prefer native AAC in MP4 (`m4a` / `itag 140`) over `webm` (`251`), falling back to
/// `webm` only when no playable `m4a` format exists.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn ext_format_bonus(ext: &str) -> f64 {
    match ext {
        "m4a" => 100.0,
        "mp4" => 80.0,
        "webm" | "opus" => 0.0,
        _ => 0.0,
    }
}

/// Bounds open-ended `Range: bytes=START-` (or missing `Range`) requests on `googlevideo.com`
/// for macOS `WKWebView` without chopping tracks down to 1 MB.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn bound_googlevideo_range(
    url: &Url,
    range: Option<String>,
    total_len: Option<u64>,
) -> Option<String> {
    let host = url.host_str().unwrap_or("").to_ascii_lowercase();
    if !host.ends_with(".googlevideo.com") && host != "googlevideo.com" {
        return range;
    }

    let max_end = total_len.filter(|&t| t > 0).map(|t| t - 1);
    let make_bounded = |start: u64| -> String {
        let mut end = start.saturating_add(MACOS_GOOGLEVIDEO_MAX_CHUNK_BYTES - 1);
        if let Some(m) = max_end {
            end = end.min(m);
        }
        format!("bytes={}-{}", start, end)
    };

    match range {
        Some(r) => {
            if let Some(start_s) = r.strip_prefix("bytes=").and_then(|s| s.strip_suffix('-')) {
                if let Ok(start) = start_s.parse::<u64>() {
                    return Some(make_bounded(start));
                }
            }
            Some(r)
        }
        None => Some(make_bounded(0)),
    }
}

/// Status of scanning a buffered prefix of an MP4 stream for a complete `moov` box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoovScanState {
    /// We haven't received the full `moov` box yet; keep buffering (up to `MAX_MP4_HEADER_SCAN_BYTES`).
    NeedMoreBytes,
    /// Complete `moov` box is present inside `buf[0..buf.len()]` and ready for inspection/patching.
    Ready,
    /// Not a patchable MP4 prefix (non-MP4 data, `moov` exceeds cap, or `mdat`/`moof` came first).
    Skip,
}

/// Inspects `buf` (starting at byte offset 0 of an `audio/mp4` stream) to determine whether the
/// entire `moov` box has arrived so we can inspect/patch it before yielding bytes to `AVFoundation`.
pub fn check_mp4_moov_ready(buf: &[u8]) -> MoovScanState {
    let mut pos = 0usize;
    let mut saw_ftyp = false;

    while pos < buf.len() {
        if pos + 8 > buf.len() {
            return if buf.len() >= MAX_MP4_HEADER_SCAN_BYTES {
                MoovScanState::Skip
            } else {
                MoovScanState::NeedMoreBytes
            };
        }

        let Some((box_size, header_len, box_type)) = read_box_header(buf, pos) else {
            return MoovScanState::Skip;
        };

        if pos == 0 && &box_type != b"ftyp" {
            return MoovScanState::Skip;
        }
        if &box_type == b"ftyp" {
            saw_ftyp = true;
        }

        let end = match pos.checked_add(box_size) {
            Some(e) if box_size >= header_len => e,
            _ => return MoovScanState::Skip,
        };

        if &box_type == b"moov" {
            if end <= buf.len() {
                return MoovScanState::Ready;
            }
            return if end > MAX_MP4_HEADER_SCAN_BYTES {
                MoovScanState::Skip
            } else {
                MoovScanState::NeedMoreBytes
            };
        }

        // If media payload starts before `moov`, stop buffering immediately
        if &box_type == b"mdat" || &box_type == b"moof" {
            return MoovScanState::Skip;
        }

        if end > buf.len() {
            return if end > MAX_MP4_HEADER_SCAN_BYTES || !saw_ftyp {
                MoovScanState::Skip
            } else {
                MoovScanState::NeedMoreBytes
            };
        }

        pos = end;
    }

    if buf.len() >= MAX_MP4_HEADER_SCAN_BYTES {
        MoovScanState::Skip
    } else {
        MoovScanState::NeedMoreBytes
    }
}

/// Fixes YouTube DASH fragmented MP4 (`fMP4`, e.g. `itag 140`) duration headers in-place for
/// Apple `AVFoundation` / `CoreMedia`.
///
/// Per ISO/IEC 14496-12, a fragmented MP4 whose `moov` contains `mvex` and zero samples
/// (`stsz.sample_count == 0`) must declare `duration = 0` in `mvhd`, `tkhd`, and `mdhd` because
/// actual sample durations live in the trailing `moof`/`mdat` fragments. YouTube writes the full
/// song duration `T` into `mvhd`/`tkhd`/`mdhd` anyway, which causes `AVFoundation` on macOS to
/// sum `moov (T) + moof (T) = 2×T` (playing real audio for `T` followed by silence until `2×T`).
///
/// This patch zeros those fixed-width integer fields **in-place** ONLY when:
/// 1. `moov` contains `mvex` (fragmented MP4), AND
/// 2. Every track inside `moov` has `stsz.sample_count == 0` (never touches normal `.m4a` files).
///
/// File length, `Content-Length`, and every byte offset (`sidx`, `moof`, `mdat`) stay 100% identical.
/// Returns `true` if at least one non-zero duration field was zeroed.
pub fn patch_fmp4_moov_durations_in_place(buf: &mut [u8]) -> bool {
    let mut pos = 0usize;
    let mut moov_range: Option<(usize, usize)> = None;

    while pos + 8 <= buf.len() {
        let Some((box_size, header_len, box_type)) = read_box_header(buf, pos) else {
            return false;
        };
        let Some(end) = pos.checked_add(box_size) else {
            return false;
        };
        if box_size < header_len || end > buf.len() {
            return false;
        }
        if &box_type == b"moov" {
            moov_range = Some((pos + header_len, end));
            break;
        }
        if &box_type == b"mdat" || &box_type == b"moof" {
            return false;
        }
        pos = end;
    }

    let Some((moov_body_start, moov_end)) = moov_range else {
        return false;
    };

    // First pass (read-only): verify `mvex` exists and every `stsz` has `sample_count == 0`,
    // and collect exact byte ranges of `mvhd`, `tkhd`, and `mdhd` duration fields.
    let mut has_mvex = false;
    let mut stsz_count = 0usize;
    let mut any_non_zero_stsz = false;
    let mut duration_slices: Vec<(usize, usize)> = Vec::new();

    scan_moov_children(
        buf,
        moov_body_start,
        moov_end,
        0,
        &mut has_mvex,
        &mut stsz_count,
        &mut any_non_zero_stsz,
        &mut duration_slices,
    );

    if !has_mvex || stsz_count == 0 || any_non_zero_stsz || duration_slices.is_empty() {
        return false;
    }

    // Second pass: zero out non-zero duration fields in-place
    let mut patched = false;
    for (start, end) in duration_slices {
        if end <= buf.len() && buf[start..end].iter().any(|&b| b != 0) {
            for byte in &mut buf[start..end] {
                *byte = 0;
            }
            patched = true;
        }
    }

    patched
}

#[allow(clippy::too_many_arguments)]
fn scan_moov_children(
    buf: &[u8],
    start: usize,
    end: usize,
    depth: usize,
    has_mvex: &mut bool,
    stsz_count: &mut usize,
    any_non_zero_stsz: &mut bool,
    duration_slices: &mut Vec<(usize, usize)>,
) {
    if depth > 8 {
        return;
    }
    let mut pos = start;
    while pos + 8 <= end {
        let Some((box_size, header_len, box_type)) = read_box_header(buf, pos) else {
            return;
        };
        let Some(box_end) = pos.checked_add(box_size) else {
            return;
        };
        if box_size < header_len || box_end > end {
            return;
        }
        let body = pos + header_len;

        match &box_type {
            b"mvex" => {
                *has_mvex = true;
            }
            b"mvhd" | b"mdhd" => {
                // FullBox: version (1) + flags (3)
                // ver 0: creation(4) + mod(4) + timescale(4) + duration(4) -> duration at body + 16..20
                // ver 1: creation(8) + mod(8) + timescale(4) + duration(8) -> duration at body + 24..32
                if body < box_end {
                    let ver = buf[body];
                    if ver == 0 && body + 20 <= box_end {
                        duration_slices.push((body + 16, body + 20));
                    } else if ver == 1 && body + 32 <= box_end {
                        duration_slices.push((body + 24, body + 32));
                    }
                }
            }
            b"tkhd" => {
                // FullBox: version (1) + flags (3)
                // ver 0: creation(4) + mod(4) + track_id(4) + reserved(4) + duration(4) -> body + 20..24
                // ver 1: creation(8) + mod(8) + track_id(4) + reserved(4) + duration(8) -> body + 28..36
                if body < box_end {
                    let ver = buf[body];
                    if ver == 0 && body + 24 <= box_end {
                        duration_slices.push((body + 20, body + 24));
                    } else if ver == 1 && body + 36 <= box_end {
                        duration_slices.push((body + 28, body + 36));
                    }
                }
            }
            b"stsz" => {
                // FullBox: version(1) + flags(3) + sample_size(4) + sample_count(4) -> body + 8..12
                if body + 12 <= box_end {
                    *stsz_count += 1;
                    let sample_count = u32::from_be_bytes([
                        buf[body + 8],
                        buf[body + 9],
                        buf[body + 10],
                        buf[body + 11],
                    ]);
                    if sample_count != 0 {
                        *any_non_zero_stsz = true;
                    }
                }
            }
            b"trak" | b"mdia" | b"minf" | b"stbl" => {
                scan_moov_children(
                    buf,
                    body,
                    box_end,
                    depth + 1,
                    has_mvex,
                    stsz_count,
                    any_non_zero_stsz,
                    duration_slices,
                );
            }
            _ => {}
        }

        pos = box_end;
    }
}

/// Returns `true` when an HTTP stream response is an MP4 starting at byte offset 0 with enough
/// bytes to contain a `moov` header (skips 2-byte `bytes=0-1` probe responses).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn should_patch_mp4_response(
    status_code: u16,
    content_type: &str,
    content_range: Option<&str>,
    content_length: Option<u64>,
) -> bool {
    let ct_low = content_type.to_ascii_lowercase();
    let is_mp4 = ct_low.starts_with("audio/mp4") || ct_low.starts_with("video/mp4");
    if !is_mp4 {
        return false;
    }
    if let Some(len) = content_length {
        if len < 64 {
            return false;
        }
    }
    if status_code == 200 {
        return true;
    }
    if status_code == 206 {
        return content_range
            .map(|cr| cr.trim_start().starts_with("bytes 0-"))
            .unwrap_or(false);
    }
    false
}

/// Buffers only the initial MP4 header prefix (typically ~723 bytes on the very first TCP chunk,
/// capped at `MAX_MP4_HEADER_SCAN_BYTES`), applies `patch_fmp4_moov_durations_in_place`, and
/// returns `(was_patched, combined_stream)` with identical total byte length and zero buffering
/// for the remainder of the audio stream.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub async fn patch_mp4_byte_stream<S>(
    upstream: S,
) -> (
    bool,
    impl Stream<Item = Result<Bytes, std::io::Error>> + Send + 'static,
)
where
    S: Stream<Item = Result<Bytes, std::io::Error>> + Send + 'static,
{
    let mut upstream = Box::pin(upstream);
    let mut prefix: Vec<u8> = Vec::with_capacity(4096);
    let mut scan_state = MoovScanState::NeedMoreBytes;

    let mut head_items: Vec<Result<Bytes, std::io::Error>> = Vec::with_capacity(2);
    let mut patched = false;

    while scan_state == MoovScanState::NeedMoreBytes {
        match upstream.next().await {
            Some(Ok(chunk)) => {
                prefix.extend_from_slice(&chunk);
                scan_state = check_mp4_moov_ready(&prefix);
            }
            Some(Err(err)) => {
                if !prefix.is_empty() {
                    head_items.push(Ok(Bytes::from(prefix)));
                }
                head_items.push(Err(err));
                return (false, stream::iter(head_items).chain(upstream));
            }
            None => break,
        }
    }

    if scan_state == MoovScanState::Ready {
        patched = patch_fmp4_moov_durations_in_place(&mut prefix);
    }
    if !prefix.is_empty() {
        head_items.push(Ok(Bytes::from(prefix)));
    }

    (patched, stream::iter(head_items).chain(upstream))
}

fn read_box_header(buf: &[u8], pos: usize) -> Option<(usize, usize, [u8; 4])> {
    if pos + 8 > buf.len() {
        return None;
    }
    let size32 = u32::from_be_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]]);
    let box_type = [buf[pos + 4], buf[pos + 5], buf[pos + 6], buf[pos + 7]];
    if size32 == 1 {
        if pos + 16 > buf.len() {
            return None;
        }
        let size64 = u64::from_be_bytes([
            buf[pos + 8],
            buf[pos + 9],
            buf[pos + 10],
            buf[pos + 11],
            buf[pos + 12],
            buf[pos + 13],
            buf[pos + 14],
            buf[pos + 15],
        ]);
        let sz = usize::try_from(size64).ok()?;
        Some((sz, 16, box_type))
    } else if size32 == 0 {
        None
    } else {
        Some((size32 as usize, 8, box_type))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_box(ty: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let total = (8 + payload.len()) as u32;
        let mut out = Vec::with_capacity(total as usize);
        out.extend_from_slice(&total.to_be_bytes());
        out.extend_from_slice(ty);
        out.extend_from_slice(payload);
        out
    }

    fn make_mvhd_v0(timescale: u32, duration: u32) -> Vec<u8> {
        let mut body = vec![0u8; 100];
        body[12..16].copy_from_slice(&timescale.to_be_bytes());
        body[16..20].copy_from_slice(&duration.to_be_bytes());
        make_box(b"mvhd", &body)
    }

    fn make_tkhd_v0(duration: u32) -> Vec<u8> {
        let mut body = vec![0u8; 84];
        body[12..16].copy_from_slice(&1u32.to_be_bytes()); // track_id = 1
        body[20..24].copy_from_slice(&duration.to_be_bytes());
        make_box(b"tkhd", &body)
    }

    fn make_mdhd_v0(timescale: u32, duration: u32) -> Vec<u8> {
        let mut body = vec![0u8; 24];
        body[12..16].copy_from_slice(&timescale.to_be_bytes());
        body[16..20].copy_from_slice(&duration.to_be_bytes());
        make_box(b"mdhd", &body)
    }

    fn make_stsz(sample_count: u32) -> Vec<u8> {
        let mut body = vec![0u8; 12];
        body[8..12].copy_from_slice(&sample_count.to_be_bytes());
        make_box(b"stsz", &body)
    }

    fn build_sample_mp4(include_mvex: bool, stsz_samples: u32, duration: u32) -> Vec<u8> {
        let ftyp = make_box(b"ftyp", b"dash\0\0\0\0iso6mp41");
        let mvhd = make_mvhd_v0(44_100, duration);
        let mvex = if include_mvex {
            make_box(b"mvex", &make_box(b"trex", &[0u8; 24]))
        } else {
            Vec::new()
        };
        let stbl = make_box(b"stbl", &make_stsz(stsz_samples));
        let minf = make_box(b"minf", &stbl);
        let mut mdia_payload = make_mdhd_v0(44_100, duration);
        mdia_payload.extend_from_slice(&minf);
        let mdia = make_box(b"mdia", &mdia_payload);
        let mut trak_payload = make_tkhd_v0(duration);
        trak_payload.extend_from_slice(&mdia);
        let trak = make_box(b"trak", &trak_payload);

        let mut moov_payload = Vec::new();
        moov_payload.extend_from_slice(&mvhd);
        moov_payload.extend_from_slice(&mvex);
        moov_payload.extend_from_slice(&trak);
        let moov = make_box(b"moov", &moov_payload);
        let moof = make_box(b"moof", &[0u8; 32]);

        let mut file = Vec::new();
        file.extend_from_slice(&ftyp);
        file.extend_from_slice(&moov);
        file.extend_from_slice(&moof);
        file
    }

    #[test]
    fn patches_youtube_fmp4_moov_durations_in_place_without_changing_length() {
        let mut data = build_sample_mp4(true, 0, 8_722_432);
        let orig_len = data.len();

        // Partial prefix before full moov arrives must ask for more bytes
        assert_eq!(check_mp4_moov_ready(&data[..40]), MoovScanState::NeedMoreBytes);
        assert_eq!(check_mp4_moov_ready(&data), MoovScanState::Ready);

        // First patch zeros mvhd/tkhd/mdhd durations in place
        assert!(patch_fmp4_moov_durations_in_place(&mut data));
        assert_eq!(data.len(), orig_len);

        // Second patch is a no-op (all three durations are now 0)
        assert!(!patch_fmp4_moov_durations_in_place(&mut data));

        // Verify exact mvhd fields (ftyp=24, moov header=8, mvhd header=8; timescale at +12..16 untouched, dur at +16..20 zeroed)
        let mvhd_body_off = 24 + 8 + 8;
        assert_eq!(
            &data[mvhd_body_off + 12..mvhd_body_off + 16],
            &44_100u32.to_be_bytes()
        );
        assert_eq!(&data[mvhd_body_off + 16..mvhd_body_off + 20], &[0, 0, 0, 0]);
    }

    #[test]
    fn never_touches_regular_non_fragmented_m4a_files() {
        // Regular non-fragmented m4a (no mvex, non-zero stsz samples)
        let mut regular = build_sample_mp4(false, 8_500, 8_722_432);
        let snap = regular.clone();
        assert!(!patch_fmp4_moov_durations_in_place(&mut regular));
        assert_eq!(regular, snap);

        // Hybrid file with mvex AND non-zero stsz samples must also be left untouched
        let mut hybrid = build_sample_mp4(true, 100, 8_722_432);
        let snap_h = hybrid.clone();
        assert!(!patch_fmp4_moov_durations_in_place(&mut hybrid));
        assert_eq!(hybrid, snap_h);
    }

    #[test]
    fn macos_range_bounding_delivers_full_songs_without_1mb_truncation() {
        let url = Url::parse("https://rr1---sn.googlevideo.com/videoplayback?id=1").unwrap();
        assert_eq!(
            bound_googlevideo_range(&url, Some("bytes=0-".to_string()), Some(4_116_723)),
            Some("bytes=0-4116722".to_string())
        );
        assert_eq!(
            bound_googlevideo_range(&url, None, Some(4_116_723)),
            Some("bytes=0-4116722".to_string())
        );
        // Explicit small probe ranges stay intact
        assert_eq!(
            bound_googlevideo_range(&url, Some("bytes=0-1".to_string()), Some(4_116_723)),
            Some("bytes=0-1".to_string())
        );
        // Very long (>16 MB) streams cap safely at 16 MB
        assert_eq!(
            bound_googlevideo_range(&url, Some("bytes=0-".to_string()), Some(50_000_000)),
            Some(format!("bytes=0-{}", MACOS_GOOGLEVIDEO_MAX_CHUNK_BYTES - 1))
        );
    }

    #[test]
    fn should_patch_only_full_or_zero_offset_mp4_responses() {
        assert!(should_patch_mp4_response(
            206,
            "audio/mp4",
            Some("bytes 0-3202092/3202093"),
            Some(3_202_093)
        ));
        assert!(should_patch_mp4_response(200, "audio/mp4", None, Some(3_202_093)));
        // 2-byte initial probe MUST NOT be buffered/patched
        assert!(!should_patch_mp4_response(
            206,
            "audio/mp4",
            Some("bytes 0-1/3202093"),
            Some(2)
        ));
        // Mid-file seek MUST NOT be patched
        assert!(!should_patch_mp4_response(
            206,
            "audio/mp4",
            Some("bytes 1048576-2097151/3202093"),
            Some(1_048_576)
        ));
        // WebM MUST NOT be patched
        assert!(!should_patch_mp4_response(
            206,
            "audio/webm",
            Some("bytes 0-4116722/4116723"),
            Some(4_116_723)
        ));
    }

    #[tokio::test]
    async fn streams_patched_fmp4_across_small_tcp_chunks_preserving_exact_byte_length() {
        let orig = build_sample_mp4(true, 0, 8_722_432);
        // Simulate tiny 32-byte TCP chunks splitting `ftyp` + `moov` across multiple packets
        let chunks: Vec<Result<Bytes, std::io::Error>> = orig
            .chunks(32)
            .map(|c| Ok(Bytes::copy_from_slice(c)))
            .collect();
        let (patched, mut out_stream) = patch_mp4_byte_stream(stream::iter(chunks)).await;
        assert!(patched);

        let mut collected = Vec::new();
        while let Some(item) = out_stream.next().await {
            collected.extend_from_slice(&item.unwrap());
        }
        assert_eq!(collected.len(), orig.len());
        // Verify mvhd timescale is untouched & duration is zeroed while trailing moof bytes are 100% preserved
        let mvhd_body_off = 24 + 8 + 8;
        assert_eq!(
            &collected[mvhd_body_off + 12..mvhd_body_off + 16],
            &44_100u32.to_be_bytes()
        );
        assert_eq!(
            &collected[mvhd_body_off + 16..mvhd_body_off + 20],
            &[0, 0, 0, 0]
        );
        assert_eq!(&collected[collected.len() - 40..], &orig[orig.len() - 40..]);
    }
}
