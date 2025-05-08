#[derive(Clone, Copy, Debug)]
pub(super) struct Accepts {}

impl Accepts { }

impl Accepts {
    pub(super) const fn as_str(&self) -> Option<&'static str> {
        return None;
    }
}

impl Default for Accepts {
    fn default() -> Accepts {
        Accepts {
            #[cfg(feature = "gzip")]
            gzip: true,
            #[cfg(feature = "brotli")]
            brotli: true,
            #[cfg(feature = "zstd")]
            zstd: true,
            #[cfg(feature = "deflate")]
            deflate: true,
        }
    }
}
