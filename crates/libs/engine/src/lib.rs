pub mod sample;

pub mod error;

#[cfg(test)]
mod tests {
    use crate::sample::Sample;
    use std::path::{Path, PathBuf};

    pub fn demo_wav_file() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("sample.wav")
    }

    pub fn demo_mp3_file() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("sample.mp3")
    }

    pub fn demo_ogg_file() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("sample.ogg")
    }

    #[test]
    fn load_demo_wav_file() {
        let clip = Sample::load(&demo_wav_file()).expect("failed to load sample.wav");

        assert_eq!(clip.sample_rate(), 44100);
        assert_eq!(clip.channels(), 2);
        assert_eq!(clip.frames(), 262094);
    }

    #[test]
    fn load_demo_mp3_file() {
        let clip = Sample::load(&demo_mp3_file()).expect("failed to load sample.wav");

        assert_eq!(clip.sample_rate(), 44100);
        assert_eq!(clip.channels(), 2);
        assert_eq!(clip.frames(), 2557062);
    }

    #[test]
    fn load_demo_ogg_file() {
        let clip = Sample::load(&demo_ogg_file()).expect("failed to load sample.wav");

        assert_eq!(clip.sample_rate(), 44100);
        assert_eq!(clip.channels(), 2);
        assert_eq!(clip.frames(), 3309167);
    }

    #[test]
    fn load_missing_file_fails() {
        assert!(Sample::load(Path::new("does_not_exist.wav")).is_err());
    }

    #[test]
    fn load_illegal_file_fails() {
        assert!(Sample::load(Path::new("Cargo.toml")).is_err());
    }
}
