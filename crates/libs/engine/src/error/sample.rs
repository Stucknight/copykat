use thiserror::Error;

#[derive(Debug, Error)]
pub enum SampleError {
    #[error("failed to read audio file: {0}")]
    Io(#[from] std::io::Error),

    #[error("failed to decode audio file: {0}")]
    Decode(#[from] symphonia::core::errors::Error),

    #[error("file has no audio track")]
    NoAudioTrack,

    #[error("audio track has no {0}")]
    MissingTrackInfo(&'static str),

    #[error("audio must have at least one channel")]
    ZeroChannels,

    #[error("sample rate must be greater than zero")]
    ZeroSampleRate
}
