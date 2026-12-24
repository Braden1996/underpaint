//! WAV files, the plain form of sound that every program reads.

use crate::mix::Stereo;
use crate::tool::RATE;

#[expect(clippy::cast_possible_truncation, reason = "the value is held to the range of 16 bits")]
fn sixteen(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * 32_767.0) as i16
}

impl Stereo {
    /// The sound as a WAV file.
    pub fn wav(&self) -> Vec<u8> {
        let bytes = u32::try_from(self.left.len() * 4).unwrap_or(u32::MAX);
        let mut file = Vec::with_capacity(44 + self.left.len() * 4);
        file.extend(b"RIFF");
        file.extend((bytes.saturating_add(36)).to_le_bytes());
        file.extend(b"WAVEfmt ");
        file.extend(16_u32.to_le_bytes());
        // Plain numbers, two channels.
        file.extend([1, 0, 2, 0]);
        file.extend(RATE.to_le_bytes());
        file.extend((RATE * 4).to_le_bytes());
        file.extend([4, 0, 16, 0]);
        file.extend(b"data");
        file.extend(bytes.to_le_bytes());
        for (left, right) in self.left.iter().zip(&self.right) {
            file.extend(sixteen(*left).to_le_bytes());
            file.extend(sixteen(*right).to_le_bytes());
        }
        file
    }
}

#[cfg(test)]
mod tests {
    use crate::mix::Stereo;

    #[test]
    fn a_file_says_how_long_it_is() {
        let file = Stereo { left: vec![0.0, 0.5, -2.0], right: vec![0.0; 3] }.wav();
        assert_eq!((file.len(), &file[40..44], &file[4..8]), (56, &[12, 0, 0, 0][..], &[48, 0, 0, 0][..]));
        assert_eq!(&file[52..54], &(-i16::MAX).to_le_bytes());
    }
}
