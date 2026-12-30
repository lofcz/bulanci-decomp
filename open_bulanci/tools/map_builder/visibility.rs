use blake2::{Blake2s256, Digest};
use serde_json::Value;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

const INSET: i32 = 16;
const HEADROOM: i32 = 32;
const MAX_SPAN: i32 = 2048;
const MAX_SOUND_LEG: i32 = MAX_SPAN / 2;
const BUCKET: i32 = 256;

#[derive(Clone, Copy, Debug)]
struct Bounds {
    lo: [i32; 3],
    hi: [i32; 3],
}

fn number(value: &Value) -> i32 {
    value.as_i64().unwrap().try_into().unwrap()
}

fn point(value: &Value) -> [i32; 3] {
    std::array::from_fn(|i| number(&value[i]))
}

fn region(map: &Value, area: &Value) -> Bounds {
    let (low, high) = area[4].as_u64().map_or((0, 0), |id| {
        let solid = &map["solids"][id as usize];
        let top = number(&solid[1][2]);
        let base = if solid[2] == "Flat" {
            top
        } else {
            number(&solid[0][2])
        };
        (base, top)
    });
    Bounds {
        lo: [number(&area[0]) - INSET, number(&area[1]) - INSET, low + 1],
        hi: [
            number(&area[2]) + INSET,
            number(&area[3]) + INSET,
            high + HEADROOM,
        ],
    }
}

impl Bounds {
    fn center(self, axis: usize) -> i32 {
        (self.lo[axis] + self.hi[axis]) / 2
    }

    fn ear(self) -> Self {
        let p = std::array::from_fn(|i| self.center(i));
        Self { lo: p, hi: p }
    }

    fn connects(self, b: Self) -> bool {
        (0..3)
            .map(|i| (self.center(i) - b.center(i)).pow(2))
            .sum::<i32>()
            <= MAX_SOUND_LEG.pow(2)
    }

    fn near(self, b: Self) -> bool {
        let dx = (self.lo[0] - b.hi[0]).max(b.lo[0] - self.hi[0]).max(0);
        let dy = (self.lo[1] - b.hi[1]).max(b.lo[1] - self.hi[1]).max(0);
        dx * dx + dy * dy <= MAX_SPAN * MAX_SPAN
    }
}

fn through_wall(a: Bounds, b: Bounds, wall: Bounds, axis: usize) -> bool {
    let plane = wall.center(axis);
    let (a, b) = if a.lo[axis] <= b.lo[axis] {
        (a, b)
    } else {
        (b, a)
    };
    if a.hi[axis] >= plane
        || b.lo[axis] <= plane
        || wall.lo[axis] >= plane
        || wall.hi[axis] <= plane
    {
        return false;
    }
    for j in [(axis + 1) % 3, (axis + 2) % 3] {
        let lower = |ax: i32, bx: i32| {
            (a.lo[j] - wall.lo[j]) * (bx - plane) + (b.lo[j] - wall.lo[j]) * (plane - ax)
        };
        let upper = |ax: i32, bx: i32| {
            (a.hi[j] - wall.hi[j]) * (bx - plane) + (b.hi[j] - wall.hi[j]) * (plane - ax)
        };
        if lower(a.lo[axis], b.lo[axis]) <= 0
            || lower(a.hi[axis], b.hi[axis]) <= 0
            || upper(a.lo[axis], b.lo[axis]) >= 0
            || upper(a.hi[axis], b.hi[axis]) >= 0
        {
            return false;
        }
    }
    true
}

struct Grid {
    width: i32,
    bins: Vec<Vec<Bounds>>,
}

impl Grid {
    fn build(map: &Value) -> Self {
        let width = number(&map["width"]) / BUCKET + 1;
        let height = number(&map["height"]) / BUCKET + 1;
        let mut bins = vec![Vec::new(); (width * height) as usize];
        for solid in map["solids"].as_array().unwrap() {
            if solid[2] != "Flat" {
                continue;
            }
            let wall = Bounds {
                lo: point(&solid[0]),
                hi: point(&solid[1]),
            };
            for y in wall.lo[1] / BUCKET..=wall.hi[1] / BUCKET {
                for x in wall.lo[0] / BUCKET..=wall.hi[0] / BUCKET {
                    bins[(y * width + x) as usize].push(wall);
                }
            }
        }
        Self { width, bins }
    }

    fn blocked(&self, a: Bounds, b: Bounds) -> bool {
        let span = |axis| {
            let from = a.center(axis) / BUCKET;
            let to = b.center(axis) / BUCKET;
            from.min(to)..=from.max(to)
        };
        for y in span(1) {
            for x in span(0) {
                for &wall in &self.bins[(y * self.width + x) as usize] {
                    if through_wall(a, b, wall, 0)
                        || through_wall(a, b, wall, 1)
                        || through_wall(a, b, wall, 2)
                    {
                        return true;
                    }
                }
            }
        }
        false
    }
}

pub fn sets(map: &Value) -> Vec<u8> {
    let grid = Grid::build(map);
    let regions: Vec<_> = map["areas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|area| region(map, area))
        .collect();
    let n = regions.len();
    let words = n.div_ceil(64);
    let mut visible = vec![0u64; n * words];
    let mut openings = vec![0u64; n * words];
    for (i, &a) in regions.iter().enumerate() {
        for (j, &b) in regions.iter().take(i + 1).enumerate() {
            if a.near(b) && !grid.blocked(a, b) {
                visible[i * words + j / 64] |= 1 << (j % 64);
                visible[j * words + i / 64] |= 1 << (i % 64);
                if a.connects(b) && !grid.blocked(a.ear(), b.ear()) {
                    openings[i * words + j / 64] |= 1 << (j % 64);
                    openings[j * words + i / 64] |= 1 << (i % 64);
                }
            }
        }
    }
    let mut audible = visible.clone();
    for (i, row) in openings.chunks_exact(words).enumerate() {
        let out = &mut audible[i * words..(i + 1) * words];
        for (word, &mask) in row.iter().enumerate() {
            let mut selected = mask;
            while selected != 0 {
                let j = word * 64 + selected.trailing_zeros() as usize;
                selected &= selected - 1;
                let other = &openings[j * words..(j + 1) * words];
                for (result, &bits) in out.iter_mut().zip(other) {
                    *result |= bits;
                }
            }
        }
    }

    let mut output = Vec::new();
    for bounds in regions {
        for value in bounds.lo.into_iter().chain(bounds.hi) {
            output.extend(value.to_le_bytes());
        }
    }
    for mask in visible.into_iter().chain(audible) {
        output.extend(mask.to_le_bytes());
    }
    output
}

fn bake(file: &Path, output: &Path) -> (usize, PathBuf) {
    let source = fs::read(file).unwrap();
    let mut parts = source.split(|b| *b == 0);
    assert_eq!(parts.next().unwrap(), b"OBAR\x01");
    let geometry = parts.next().unwrap();
    let map: Value = serde_json::from_slice(geometry).unwrap();
    let id = map["id"].as_u64().unwrap() as usize;
    let mut digest = Blake2s256::new();
    digest.update(geometry);
    digest.update(include_bytes!("visibility.rs"));
    let stamp = digest.finalize();
    let path = output.join(format!("arena-{id}.vis"));
    let key = path.with_extension("stamp");
    if !path.is_file() || fs::read(&key).as_deref().ok() != Some(&stamp[..]) {
        let bytes = sets(&map);
        fs::write(&path, zstd::encode_all(bytes.as_slice(), 5).unwrap()).unwrap();
        fs::write(key, stamp).unwrap();
    }
    (id, path)
}

pub fn compile(dir: &Path, output: &Path) {
    let mut archives: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|file| file.extension().is_some_and(|s| s == "arena"))
        .map(|file| bake(&file, output))
        .collect();
    archives.sort();
    let mut manifest = format!("const MAX_SPAN:i32={MAX_SPAN};\nconst SETS:&[&[u8]]=&[\n");
    for (index, (id, path)) in archives.iter().enumerate() {
        assert_eq!(index, *id);
        writeln!(manifest, "include_bytes!({path:?}),").unwrap();
    }
    manifest.push_str("];\n");
    fs::write(output.join("visibility.rs"), manifest).unwrap();
}
