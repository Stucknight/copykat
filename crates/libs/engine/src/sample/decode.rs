use std::{fs::File, path::Path};
use symphonia::core::{
    codecs::audio::{AudioDecoder, AudioDecoderOptions},
    errors::Error,
    formats::{FormatOptions, FormatReader, TrackType, probe::Hint},
    io::MediaSourceStream,
    meta::MetadataOptions
};

use crate::{error::SampleError, sample::Sample};

impl Sample {
    pub fn load(path: &Path) -> Result<Self, SampleError> {
        let file = Box::new(File::open(path)?);
        let mss = MediaSourceStream::new(file, Default::default());

        let mut hint = Hint::new();

        if let Some(extension) = path.extension()
            && let Some(extension_str) = extension.to_str()
        {
            hint.with_extension(extension_str);
        }

        let fmt_opts: FormatOptions = Default::default();
        let meta_opts: MetadataOptions = Default::default();

        let format = symphonia::default::get_probe().probe(&hint, mss, fmt_opts, meta_opts)?;

        let track = format
            .default_track(TrackType::Audio)
            .ok_or(SampleError::NoAudioTrack)?;

        let track_id = track.id;

        let audio_params = track
            .codec_params
            .as_ref()
            .ok_or(SampleError::MissingTrackInfo("codec parameters"))?
            .audio()
            .ok_or(SampleError::MissingTrackInfo("audio parameters"))?;

        let sample_rate = audio_params
            .sample_rate
            .ok_or(SampleError::MissingTrackInfo("sample rate"))?;

        let channels = audio_params
            .channels
            .as_ref()
            .ok_or(SampleError::MissingTrackInfo("channels"))?
            .count();

        let dec_opts: AudioDecoderOptions = Default::default();

        let decoder =
            symphonia::default::get_codecs().make_audio_decoder(audio_params, &dec_opts)?;

        let samples = decode(format, decoder, track_id)?;

        if channels == 0 {
            return Err(SampleError::ZeroChannels);
        }

        if sample_rate == 0 {
            return Err(SampleError::ZeroSampleRate);
        }

        Ok(Self {
            samples: samples.into_boxed_slice(),
            sample_rate,
            channels
        })
    }
}

fn decode(
    mut reader: Box<dyn FormatReader>,
    mut decoder: Box<dyn AudioDecoder>,
    track_id: u32
) -> Result<Vec<f32>, SampleError> {
    let mut samples: Vec<f32> = Default::default();

    while let Some(packet) = reader.next_packet()? {
        if packet.track_id != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(decoded) => {
                let start = samples.len();
                samples.resize(start + decoded.samples_interleaved(), 0f32);
                decoded.copy_to_slice_interleaved(&mut samples[start..]);
            }
            Err(Error::DecodeError(_)) => continue,
            Err(Error::ResetRequired) => decoder.reset(),
            Err(error) => return Err(SampleError::Decode(error))
        }
    }

    Ok(samples)
}
