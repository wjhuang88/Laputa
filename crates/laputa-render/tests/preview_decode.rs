#![cfg(unix)]

use std::{fs, path::PathBuf, thread};

use anyhow::Result;
use laputa_render::{FfmpegPreviewDecoder, PreviewDecodeRequest};
use tempfile::tempdir;

#[test]
fn decoder_reads_raw_frames_and_uses_requested_seek_window() -> Result<()> {
    let temp = tempdir()?;
    let input = temp.path().join("preview.mp4");
    fs::write(&input, b"proxy")?;
    let log = temp.path().join("ffmpeg.log");
    let ffmpeg = fixture("fake-ffmpeg.sh");

    let mut session = FfmpegPreviewDecoder::new(&ffmpeg).open(PreviewDecodeRequest {
        input_path: input,
        start_ms: 1_500,
        end_ms: 2_500,
        width: 2,
        height: 1,
        fps: 2,
    })?;

    let first = session.read_frame()?.expect("first raw frame");
    let second = session.read_frame()?.expect("second raw frame");
    assert!(session.read_frame()?.is_none());

    assert_eq!(first.timeline_ms, 1_500);
    assert_eq!(second.timeline_ms, 2_000);
    assert_eq!(first.rgba, vec![1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(second.rgba, vec![9, 10, 11, 12, 13, 14, 15, 16]);

    let arguments = fs::read_to_string(log)?;
    assert!(arguments.contains("-ss 1.500"));
    assert!(arguments.contains("-t 1.000"));
    assert!(arguments.contains("-f rawvideo"));
    assert!(arguments.contains("-pix_fmt rgba"));
    Ok(())
}

#[test]
fn decoder_surfaces_ffmpeg_failure_after_stdout_closes() -> Result<()> {
    let temp = tempdir()?;
    let input = temp.path().join("preview.mp4");
    fs::write(&input, b"proxy")?;
    let ffmpeg = fixture("fake-ffmpeg-failure.sh");

    let mut session = FfmpegPreviewDecoder::new(&ffmpeg).open(PreviewDecodeRequest {
        input_path: input,
        start_ms: 0,
        end_ms: 1_000,
        width: 1,
        height: 1,
        fps: 1,
    })?;

    let error = session
        .read_frame()
        .expect_err("non-zero ffmpeg exit must remain explicit");
    assert!(error.to_string().contains("fixture decode failure"));
    Ok(())
}

#[test]
fn decoder_fixtures_are_reliable_under_parallel_execution() -> Result<()> {
    let workers: Vec<_> = (0..4)
        .map(|_| {
            thread::spawn(|| -> Result<()> {
                for _ in 0..8 {
                    decoder_reads_raw_frames_and_uses_requested_seek_window()?;
                    decoder_surfaces_ffmpeg_failure_after_stdout_closes()?;
                }
                Ok(())
            })
        })
        .collect();

    for worker in workers {
        worker.join().expect("decoder fixture worker panicked")?;
    }
    Ok(())
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}
