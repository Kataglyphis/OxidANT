//! Colour lookup tables from `.cube` files: a grade made in another program, laid over the finished picture.

use anyhow::Context as _;

/// Colours along each axis: Adobe's format names 2 to 256, and no renderer needs more than this many texels.
const SIZES: std::ops::RangeInclusive<u32> = 2..=128;

/// A cube of `size` colours a side, each what the display shows in place of the colour at its corner.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorLut {
    pub size: u32,
    /// Display-encoded RGB with 1 in alpha; red runs fastest, then green, then blue, as in a 3D texture.
    pub texels: Vec<[f32; 4]>,
}

impl ColorLut {
    /// Reads the text of a `.cube` file with a 3D table over 0 to 1, Adobe's Cube LUT Specification 1.0.
    pub fn parse(text: &str) -> anyhow::Result<Self> {
        let mut size = None;
        let mut texels = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            let mut words = line.split_whitespace();
            let Some(first) = words.next().filter(|word| !word.starts_with('#')) else {
                continue;
            };
            let row = || format!("line {}", index + 1);
            match first {
                "TITLE" => {}
                "LUT_3D_SIZE" => size = Some(edge(words.next()).with_context(row)?),
                "LUT_1D_SIZE" => anyhow::bail!("a 1D table, which grades no colour as a whole"),
                "DOMAIN_MIN" => domain(words, 0.0).with_context(row)?,
                "DOMAIN_MAX" => domain(words, 1.0).with_context(row)?,
                "LUT_3D_INPUT_RANGE" => input_range(words).with_context(row)?,
                _ => {
                    let edge =
                        size.with_context(|| format!("{}: a colour before LUT_3D_SIZE", row()))?;
                    let [r, g, b] = triple(line.split_whitespace()).with_context(row)?;
                    texels.push([r, g, b, 1.0]);
                    anyhow::ensure!(
                        texels.len() <= cube(edge),
                        "more than {edge} x {edge} x {edge} colours"
                    );
                }
            }
        }
        let size = size.context("no LUT_3D_SIZE")?;
        anyhow::ensure!(
            texels.len() == cube(size),
            "{} colours where {size} x {size} x {size} belong",
            texels.len()
        );
        Ok(Self { size, texels })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(path: &std::path::Path) -> anyhow::Result<Self> {
        let named = || format!("colour table {}", path.display());
        crate::files::require_regular_file(path).with_context(named)?;
        let text = std::fs::read_to_string(path).with_context(named)?;
        Self::parse(&text).with_context(named)
    }
}

fn cube(size: u32) -> usize {
    (size as usize).pow(3)
}

fn edge(word: Option<&str>) -> anyhow::Result<u32> {
    let size: u32 = word.context("no size")?.parse().context("not a size")?;
    anyhow::ensure!(
        SIZES.contains(&size),
        "{size} colours a side, not {} to {}",
        SIZES.start(),
        SIZES.end()
    );
    Ok(size)
}

fn triple<'a>(words: impl Iterator<Item = &'a str>) -> anyhow::Result<[f32; 3]> {
    let numbers: Vec<f32> = words
        .map(|word| {
            word.parse()
                .with_context(|| format!("{word:?} is no number"))
        })
        .collect::<anyhow::Result<_>>()?;
    let numbers: [f32; 3] = numbers
        .try_into()
        .map_err(|found: Vec<f32>| anyhow::anyhow!("{} numbers, not three", found.len()))?;
    anyhow::ensure!(
        numbers.iter().all(|number| number.is_finite()),
        "not finite"
    );
    Ok(numbers)
}

/// A picture's colours run from 0 to 1, so a table over another range was made for something else.
fn domain<'a>(words: impl Iterator<Item = &'a str>, expected: f32) -> anyhow::Result<()> {
    let ends = triple(words)?;
    anyhow::ensure!(
        ends == [expected; 3],
        "a table over {ends:?}, not from 0 to 1"
    );
    Ok(())
}

/// The same in the one line that DaVinci Resolve writes for it.
fn input_range<'a>(words: impl Iterator<Item = &'a str>) -> anyhow::Result<()> {
    let ends: Vec<&str> = words.collect();
    let ends: Vec<f32> = ends
        .iter()
        .map(|word| {
            word.parse()
                .with_context(|| format!("{word:?} is no number"))
        })
        .collect::<anyhow::Result<_>>()?;
    anyhow::ensure!(ends == [0.0, 1.0], "a table over {ends:?}, not from 0 to 1");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SWAPPED: &str = "# red and blue change places\nTITLE \"swap\"\n\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 1.0 1.0 1.0\n\
                           LUT_3D_SIZE 2\n0 0 0\n0 0 1\n0 1 0\n0 1 1\n1 0 0\n1 0 1\n1 1 0\n1 1 1\n";

    #[test]
    fn a_cube_file_gives_its_colours_with_red_fastest() {
        let lut = ColorLut::parse(SWAPPED).expect("a 2x2x2 table");
        assert_eq!((lut.size, lut.texels.len()), (2, 8));
        assert_eq!(lut.texels[1], [0.0, 0.0, 1.0, 1.0], "full red turns blue");
        assert_eq!(lut.texels[2], [0.0, 1.0, 0.0, 1.0], "green comes second");
        assert_eq!(lut.texels[4], [1.0, 0.0, 0.0, 1.0], "and blue last");
        let windows = ColorLut::parse(&SWAPPED.replace('\n', "\r\n")).expect("CRLF lines");
        assert_eq!(windows, lut);
        let resolve = SWAPPED.replace(
            "DOMAIN_MIN 0 0 0\nDOMAIN_MAX 1.0 1.0 1.0",
            "LUT_3D_INPUT_RANGE 0.0 1.0",
        );
        assert_eq!(ColorLut::parse(&resolve).expect("Resolve's lines"), lut);
    }

    #[test]
    fn a_file_that_is_no_such_table_says_why() {
        let cases = [
            ("", "no LUT_3D_SIZE"),
            ("0 0 0\n", "line 1: a colour before LUT_3D_SIZE"),
            ("LUT_1D_SIZE 2\n0 0 0\n1 1 1\n", "a 1D table"),
            ("LUT_3D_SIZE\n", "no size"),
            ("LUT_3D_SIZE two\n", "not a size"),
            ("LUT_3D_SIZE 1\n0 0 0\n", "1 colours a side"),
            ("LUT_3D_SIZE 4000000000\n", "4000000000 colours a side"),
            ("LUT_3D_SIZE 2\n0 0 0\n", "1 colours where 2 x 2 x 2 belong"),
            ("LUT_3D_SIZE 2\n0 0\n", "2 numbers, not three"),
            ("LUT_3D_SIZE 2\n0 0 red\n", "\"red\" is no number"),
            ("LUT_3D_SIZE 2\n0 0 inf\n", "not finite"),
            ("DOMAIN_MAX 4 4 4\n", "a table over [4.0, 4.0, 4.0]"),
            ("DOMAIN_MIN -1 0 0\n", "not from 0 to 1"),
            ("LUT_3D_INPUT_RANGE 0 4\n", "a table over [0.0, 4.0]"),
            ("LUT_3D_INPUT_RANGE 0\n", "a table over [0.0]"),
        ];
        for (text, reason) in cases {
            let error = format!("{:#}", ColorLut::parse(text).expect_err(text));
            assert!(error.contains(reason), "{text:?}: {error}");
        }
        let longer = format!("{SWAPPED}1 1 1\n");
        let error = ColorLut::parse(&longer).unwrap_err().to_string();
        assert!(error.contains("more than 2 x 2 x 2"), "{error}");
    }

    #[test]
    fn a_file_is_named_in_its_error() {
        let path = std::env::temp_dir().join(format!("color-lut-{}.cube", std::process::id()));
        let missing = format!("{:#}", ColorLut::load(&path).unwrap_err());
        assert!(missing.contains("color-lut-"), "{missing}");
        std::fs::write(&path, SWAPPED).expect("written");
        assert_eq!(ColorLut::load(&path).expect("read").size, 2);
        std::fs::remove_file(&path).ok();
        // As a FIFO or a device, whose end never comes.
        let folder = format!("{:#}", ColorLut::load(&std::env::temp_dir()).unwrap_err());
        assert!(folder.contains("not a regular file"), "{folder}");
    }
}
