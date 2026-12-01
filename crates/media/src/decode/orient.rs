//! Display-matrix orientation and upright RGBA blitting for decoded frames.

use ffmpeg_next as ffmpeg;

/// How a picture is shown upright: mirrored left to right when `mirror`,
/// then turned `turns` quarter turns clockwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Orientation {
    pub(crate) turns: u8,
    pub(crate) mirror: bool,
}

impl Orientation {
    /// Copy a scaled RGBA frame (`data`, row stride `stride`) into tightly
    /// packed upright RGBA bytes (`width` x `height`).
    pub(crate) fn copy_rgba(
        self,
        data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        buffer: &mut Vec<u8>,
    ) {
        buffer.resize(width * height * 4, 0);
        if self == Orientation::default() {
            for row in 0..height {
                let src = row * stride;
                let dst = row * width * 4;
                buffer[dst..dst + width * 4].copy_from_slice(&data[src..src + width * 4]);
            }
            return;
        }
        // Output pixel (x, y) reads this scaled pixel. The scaled picture is
        // width x height, or height x width (transposed) for a quarter turn.
        let scaled_w = if self.turns % 2 == 1 { height } else { width };
        for y in 0..height {
            for x in 0..width {
                let (sx, sy) = match self.turns {
                    1 => (y, width - 1 - x),
                    2 => (width - 1 - x, height - 1 - y),
                    3 => (height - 1 - y, x),
                    _ => (x, y),
                };
                // The mirror comes before the turn.
                let sx = if self.mirror { scaled_w - 1 - sx } else { sx };
                let src = sy * stride + sx * 4;
                let dst = (y * width + x) * 4;
                buffer[dst..dst + 4].copy_from_slice(&data[src..src + 4]);
            }
        }
    }
}

/// How `stream` is shown upright, from its display matrix.
pub(crate) fn display_orientation(stream: &ffmpeg::format::stream::Stream) -> Orientation {
    stream
        .side_data()
        .find(|data| {
            data.kind() == ffmpeg::codec::packet::side_data::Type::DisplayMatrix
                && data.data().len() >= 36
        })
        // SAFETY: a display matrix is nine i32 values in an
        // av_malloc-aligned side-data buffer owned by the stream.
        .map_or_else(Orientation::default, |data| unsafe {
            matrix_orientation(data.data().as_ptr().cast())
        })
}

/// How a picture is shown upright, from a display matrix, as the FFmpeg
/// CLI's autorotate shows it (quarter turns only). A mirrored matrix (EXIF
/// orientations 2, 4, 5 and 7, HEIF's `imir`) has a negative determinant,
/// and `av_display_rotation_get` reads it as a vertical flip and a turn:
/// a left-to-right mirror and half a turn more.
///
/// # Safety
/// `matrix` points at nine aligned i32 values.
pub(crate) unsafe fn matrix_orientation(matrix: *const i32) -> Orientation {
    // SAFETY: as the caller promises.
    let (degrees, m) = unsafe {
        (
            ffmpeg::ffi::av_display_rotation_get(matrix),
            std::slice::from_raw_parts(matrix, 9),
        )
    };
    let mirror = i64::from(m[0]) * i64::from(m[4]) < i64::from(m[1]) * i64::from(m[3]);
    // Counterclockwise degrees, as ffprobe reports them.
    let turns = if degrees.is_finite() {
        (-degrees / 90.0).round().rem_euclid(4.0) as u8
    } else {
        0
    };
    Orientation {
        turns: (turns + if mirror { 2 } else { 0 }) % 4,
        mirror,
    }
}
