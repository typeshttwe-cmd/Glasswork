//! Now-playing information and transport controls through the Global System
//! Media Transport Controls (the same source as the Windows volume flyout).
//! Works with Spotify, browsers, the Media Player app and anything else that
//! publishes a media session.

use crate::{data_url, Ctx, Res};
use serde::Serialize;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::DataReader;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub source: String,
    pub playing: bool,
    /// Seconds.
    pub position: f64,
    pub duration: f64,
    pub can_next: bool,
    pub can_previous: bool,
    pub can_seek: bool,
    /// Changes whenever the track changes; the art is sent separately.
    pub track_key: String,
}

pub struct Media {
    mgr: Manager,
    art_key: String,
    art: Option<String>,
}

fn now_universal() -> i64 {
    // 100 ns ticks since 1601-01-01, the WinRT DateTime epoch.
    let unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    (unix.as_nanos() / 100) as i64 + 116_444_736_000_000_000
}

fn friendly_source(app_id: &str) -> String {
    let lower = app_id.to_lowercase();
    for (needle, name) in [
        ("spotify", "Spotify"),
        ("msedge", "Microsoft Edge"),
        ("chrome", "Google Chrome"),
        ("firefox", "Firefox"),
        ("zunemusic", "Media Player"),
        ("zunevideo", "Movies & TV"),
        ("vlc", "VLC"),
        ("brave", "Brave"),
        ("opera", "Opera"),
        ("applemusic", "Apple Music"),
        ("itunes", "iTunes"),
        ("tidal", "TIDAL"),
        ("deezer", "Deezer"),
    ] {
        if lower.contains(needle) {
            return name.into();
        }
    }
    app_id
        .rsplit(['\\', '!'])
        .next()
        .unwrap_or(app_id)
        .trim_end_matches(".exe")
        .to_string()
}

impl Media {
    pub fn new() -> Res<Self> {
        let mgr = Manager::RequestAsync()
            .ctx("media manager")?
            .join()
            .ctx("media manager")?;
        Ok(Self {
            mgr,
            art_key: String::new(),
            art: None,
        })
    }

    fn session(&self) -> Option<Session> {
        self.mgr.GetCurrentSession().ok()
    }

    /// Reads the current session. Returns the info and, when the track
    /// changed, its artwork as a data URL (`Some(None)` = track has no art).
    pub fn snapshot(&mut self) -> Option<(MediaInfo, Option<Option<String>>)> {
        let s = self.session()?;
        let props = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let title = props.Title().map(|t| t.to_string()).unwrap_or_default();
        let artist = props.Artist().map(|t| t.to_string()).unwrap_or_default();
        let album = props
            .AlbumTitle()
            .map(|t| t.to_string())
            .unwrap_or_default();
        if title.is_empty() && artist.is_empty() {
            return None;
        }
        let source = friendly_source(
            &s.SourceAppUserModelId()
                .map(|t| t.to_string())
                .unwrap_or_default(),
        );
        let info = s.GetPlaybackInfo().ok()?;
        let playing = info
            .PlaybackStatus()
            .map(|p| p == Status::Playing)
            .unwrap_or(false);
        let (can_next, can_previous, can_seek) = info
            .Controls()
            .map(|c| {
                (
                    c.IsNextEnabled().unwrap_or(false),
                    c.IsPreviousEnabled().unwrap_or(false),
                    c.IsPlaybackPositionEnabled().unwrap_or(false),
                )
            })
            .unwrap_or((false, false, false));
        let (mut position, duration) = s
            .GetTimelineProperties()
            .map(|t| {
                let pos = t.Position().map(|p| p.Duration).unwrap_or(0) as f64 / 1e7;
                let end = t.EndTime().map(|p| p.Duration).unwrap_or(0) as f64 / 1e7;
                let start = t.StartTime().map(|p| p.Duration).unwrap_or(0) as f64 / 1e7;
                let updated = t.LastUpdatedTime().map(|d| d.UniversalTime).unwrap_or(0);
                let mut pos = pos - start;
                if playing && updated > 0 {
                    pos += ((now_universal() - updated) as f64 / 1e7).max(0.0);
                }
                (pos, end - start)
            })
            .unwrap_or((0.0, 0.0));
        if duration > 0.0 {
            position = position.clamp(0.0, duration);
        }
        let track_key = format!("{title}\u{1}{artist}\u{1}{album}\u{1}{source}");
        let mut art_update = None;
        if track_key != self.art_key {
            self.art_key = track_key.clone();
            self.art = props.Thumbnail().ok().and_then(|r| read_stream(&r).ok());
            art_update = Some(self.art.clone());
        }
        Some((
            MediaInfo {
                title,
                artist,
                album,
                source,
                playing,
                position,
                duration,
                can_next,
                can_previous,
                can_seek,
                track_key,
            },
            art_update,
        ))
    }

    pub fn art(&self) -> Option<String> {
        self.art.clone()
    }

    pub fn command(&self, action: &str, value: f64) -> Res<()> {
        let s = self.session().ok_or("Nothing is playing")?;
        let ok = match action {
            "toggle" => s.TryTogglePlayPauseAsync().ctx("toggle")?.join(),
            "play" => s.TryPlayAsync().ctx("play")?.join(),
            "pause" => s.TryPauseAsync().ctx("pause")?.join(),
            "next" => s.TrySkipNextAsync().ctx("next")?.join(),
            "previous" => s.TrySkipPreviousAsync().ctx("previous")?.join(),
            "seek" => s
                .TryChangePlaybackPositionAsync((value.max(0.0) * 1e7) as i64)
                .ctx("seek")?
                .join(),
            other => return Err(format!("unknown media action {other}")),
        };
        match ok {
            Ok(true) => Ok(()),
            Ok(false) => Err("The player declined the request".into()),
            Err(e) => Err(e.to_string()),
        }
    }
}

fn read_stream(r: &windows::Storage::Streams::IRandomAccessStreamReference) -> Res<String> {
    let stream = r.OpenReadAsync().ctx("art")?.join().ctx("art")?;
    let size = stream.Size().ctx("art size")? as u32;
    if size == 0 || size > 8 * 1024 * 1024 {
        return Err("art size".into());
    }
    let mime = stream
        .ContentType()
        .map(|t| t.to_string())
        .unwrap_or_default();
    let reader =
        DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ctx("art")?).ctx("art")?;
    reader.LoadAsync(size).ctx("art")?.join().ctx("art")?;
    let mut buf = vec![0u8; size as usize];
    reader.ReadBytes(&mut buf).ctx("art")?;
    let mime = if mime.starts_with("image/") {
        mime
    } else if buf.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png".into()
    } else {
        "image/jpeg".into()
    };
    Ok(data_url(&mime, &buf))
}
