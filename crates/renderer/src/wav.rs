use std::{
    fs::File,
    io::{self, BufWriter, Seek, SeekFrom, Write},
};

const HEADER: u32 = 44;
const FRAME: u32 = 6;

/// 24-bit stereo PCM. The sizes are filled in by [`Writer::finish`].
pub struct Writer {
    file: BufWriter<File>,
    frames: u32,
    rate: u32,
}

impl Writer {
    pub fn create(path: &str, rate: u32) -> io::Result<Self> {
        let mut w = Self { file: BufWriter::new(File::create(path)?), frames: 0, rate };
        w.header()?;
        Ok(w)
    }

    fn header(&mut self) -> io::Result<()> {
        let data = self.frames * FRAME;
        self.file.write_all(b"RIFF")?;
        self.file.write_all(&(data + HEADER - 8).to_le_bytes())?;
        self.file.write_all(b"WAVEfmt ")?;
        self.file.write_all(&16u32.to_le_bytes())?;
        for v in [1u16, 2] {
            self.file.write_all(&v.to_le_bytes())?;
        }
        for v in [self.rate, self.rate * FRAME] {
            self.file.write_all(&v.to_le_bytes())?;
        }
        for v in [FRAME as u16, 24] {
            self.file.write_all(&v.to_le_bytes())?;
        }
        self.file.write_all(b"data")?;
        self.file.write_all(&data.to_le_bytes())
    }

    pub fn write(&mut self, left: &[f32], right: &[f32]) -> io::Result<()> {
        for (l, r) in left.iter().zip(right) {
            for x in [l, r] {
                let v = (x.clamp(-1.0, 1.0) * 8_388_607.0) as i32;
                self.file.write_all(&v.to_le_bytes()[..3])?;
            }
            self.frames = self
                .frames
                .checked_add(1)
                .filter(|n| *n < (u32::MAX - HEADER) / FRAME)
                .ok_or(io::Error::other("a WAV file cannot exceed 4 GB"))?;
        }
        Ok(())
    }

    pub fn finish(mut self) -> io::Result<()> {
        self.file.seek(SeekFrom::Start(0))?;
        self.header()?;
        self.file.flush()
    }
}
