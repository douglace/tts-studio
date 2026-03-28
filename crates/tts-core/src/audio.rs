use crate::types::{AudioData, AudioFormat};
use anyhow::{Context, Result};
use std::path::Path;

impl AudioData {
    pub fn export(&self, target_format: AudioFormat, path: &Path) -> Result<()> {
        if self.format == target_format {
            std::fs::write(path, &self.bytes)
                .with_context(|| format!("Failed to write audio to {}", path.display()))?;
            return Ok(());
        }

        match target_format {
            AudioFormat::Wav => self.export_wav(path),
            AudioFormat::Mp3 => self.export_passthrough(path, "MP3"),
            AudioFormat::Ogg => self.export_passthrough(path, "OGG"),
            AudioFormat::Flac => self.export_passthrough(path, "FLAC"),
        }
    }

    fn export_wav(&self, path: &Path) -> Result<()> {
        if self.format == AudioFormat::Wav {
            std::fs::write(path, &self.bytes)?;
            return Ok(());
        }

        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: self.sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let mut writer = hound::WavWriter::create(path, spec)
            .with_context(|| format!("Failed to create WAV file at {}", path.display()))?;

        for chunk in self.bytes.chunks_exact(2) {
            let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
            writer.write_sample(sample)?;
        }

        writer.finalize()?;
        Ok(())
    }

    fn export_passthrough(&self, path: &Path, format_name: &str) -> Result<()> {
        if self.format == AudioFormat::Mp3 && format_name == "MP3" {
            std::fs::write(path, &self.bytes)?;
            return Ok(());
        }
        anyhow::bail!(
            "Conversion from {} to {} not yet implemented",
            self.format,
            format_name
        )
    }
}

pub fn format_from_path(path: &Path, default: AudioFormat) -> AudioFormat {
    path.extension()
        .and_then(|ext| ext.to_str())
        .and_then(AudioFormat::from_extension)
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use tempfile::NamedTempFile;

    #[test]
    fn test_export_same_format_copies_directly() {
        let data = AudioData {
            bytes: vec![1, 2, 3, 4, 5],
            format: AudioFormat::Mp3,
            sample_rate: 24000,
        };

        let tmp = NamedTempFile::new().unwrap();
        data.export(AudioFormat::Mp3, tmp.path()).unwrap();

        let mut result = Vec::new();
        std::fs::File::open(tmp.path())
            .unwrap()
            .read_to_end(&mut result)
            .unwrap();
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_format_from_path() {
        assert_eq!(
            format_from_path(Path::new("test.mp3"), AudioFormat::Wav),
            AudioFormat::Mp3
        );
        assert_eq!(
            format_from_path(Path::new("test.wav"), AudioFormat::Mp3),
            AudioFormat::Wav
        );
        assert_eq!(
            format_from_path(Path::new("test"), AudioFormat::Mp3),
            AudioFormat::Mp3
        );
    }

    #[test]
    fn test_export_wav_from_pcm() {
        let pcm: Vec<u8> = vec![0, 0, 0, 0, 0, 0, 0, 0];
        let data = AudioData {
            bytes: pcm,
            format: AudioFormat::Wav,
            sample_rate: 22050,
        };

        let tmp = NamedTempFile::with_suffix(".wav").unwrap();
        data.export(AudioFormat::Wav, tmp.path()).unwrap();
        assert!(tmp.path().exists());
        assert!(std::fs::metadata(tmp.path()).unwrap().len() > 0);
    }
}
