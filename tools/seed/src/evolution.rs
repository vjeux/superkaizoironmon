//! Evolution contents do not affect the later stat/ability loops in this
//! profile. They still matter: a singleton replacement consumes *no* draw.
use crate::data::{legendary, Species, N, SHEDINJA};
use crate::random::Random;
const EEVEE: usize = 133;

struct Pool {
    preferred: Vec<(u16, usize)>,
    fallback: Vec<(u16, usize)>,
}
pub struct Pools(Vec<Vec<Pool>>);

fn power(dex: &[Species], id: usize) -> u16 {
    if id == SHEDINJA {
        (dex[id].bst - 1) * 6 / 5
    } else {
        dex[id].bst
    }
}
impl Pools {
    pub fn new(dex: &[Species]) -> Self {
        let mut by_source = Vec::new();
        for (id, s) in dex.iter().enumerate() {
            let mut edges = Vec::new();
            for &target in &s.evolutions {
                let base = power(dex, target);
                let mut pool = Pool {
                    preferred: vec![],
                    fallback: vec![],
                };
                for i in 1..=N {
                    // The profile standardizes all nonlegendary curves to one
                    // value and legendary curves to slow. No legends evolve.
                    if i == id || legendary(i) || s.evolutions.contains(&i) {
                        continue;
                    }
                    let diff = base.abs_diff(power(dex, i));
                    let band = diff.saturating_sub(base / 10).div_ceil(base / 20);
                    let same = if id == EEVEE {
                        dex[i].types.contains(&dex[target].types[0])
                    } else {
                        s.types.iter().any(|t| dex[i].types.contains(t))
                    };
                    pool.fallback.push((band, i));
                    if same {
                        pool.preferred.push((band, i));
                    }
                }
                // Expanding BST windows append newly eligible species in dex order.
                pool.preferred.sort_unstable();
                pool.fallback.sort_unstable();
                edges.push(pool);
            }
            by_source.push(edges);
        }
        Self(by_source)
    }
    pub fn consume(&self, r: &mut Random) -> Option<usize> {
        let mut order: [usize; N] = std::array::from_fn(|i| i + 1);
        r.shuffle(&mut order);
        let mut graph = Graph::default();
        let mut draws = 0;
        for src in order {
            for pool in &self.0[src] {
                let (dst, drew) = self
                    .choose(r, &graph, src, &pool.preferred)
                    .or_else(|| self.choose(r, &graph, src, &pool.fallback))?;
                graph.link(src, dst);
                draws += usize::from(drew);
            }
        }
        Some(draws)
    }
    fn choose(
        &self,
        r: &mut Random,
        g: &Graph,
        src: usize,
        pool: &[(u16, usize)],
    ) -> Option<(usize, bool)> {
        let mut choices = [0u16; N];
        let (mut count, mut used) = (0, 0);
        let mut band = 0;
        let mut first_band = 0;
        for &(next, id) in pool {
            if next != band {
                // Check singleton after type filtering, *before* the strength
                // window. A lone in-window candidate may still cost nextInt(1).
                if count >= 3 || (count + used >= 2 && next > 2) {
                    break;
                }
                band = next;
            }
            if g.out(src).contains(&id) || !self.fits(g, id, src, g.depth[src] + 1) {
                continue;
            }
            if band > 2 && count + used == 1 {
                // Was this the first member of the same late band, or did we
                // already finish the window? See the scan below.
                if first_band < band {
                    r.index(1);
                    return Some((choices[if count == 0 { N - 1 } else { 0 }] as usize, true));
                }
            }
            if count + used == 0 {
                first_band = band;
            }
            // Put previously used destinations at the far end for emergency fallback.
            if g.depth[id] != 0 {
                used += 1;
                choices[N - used] = id as u16;
            } else {
                choices[count] = id as u16;
                count += 1;
            }
        }
        if count + used == 0 {
            return None;
        }
        let draw = count + used > 1;
        let relevant = if count == 0 { used } else { count };
        let i = if draw { r.index(relevant) } else { 0 };
        Some((
            choices[if count == 0 { N - 1 - i } else { i }] as usize,
            draw,
        ))
    }
    fn fits(&self, g: &Graph, id: usize, src: usize, depth: u8) -> bool {
        if id == src || depth >= 10 {
            return false;
        }
        if g.out(id).is_empty() {
            return depth < 9 || self.0[id].is_empty();
        }
        g.out(id)
            .iter()
            .all(|&child| self.fits(g, child, src, depth + 1))
    }
}
struct Graph {
    out: [[usize; 5]; N + 1],
    len: [u8; N + 1],
    depth: [u8; N + 1],
}
impl Default for Graph {
    fn default() -> Self {
        Self {
            out: [[0; 5]; N + 1],
            len: [0; N + 1],
            depth: [0; N + 1],
        }
    }
}
impl Graph {
    fn out(&self, i: usize) -> &[usize] {
        &self.out[i][..self.len[i] as usize]
    }
    fn link(&mut self, src: usize, dst: usize) {
        self.out[src][self.len[src] as usize] = dst;
        self.len[src] += 1;
        self.raise(dst, self.depth[src] + 1);
    }
    fn raise(&mut self, id: usize, depth: u8) {
        if depth <= self.depth[id] {
            return;
        }
        self.depth[id] = depth;
        for i in 0..self.len[id] as usize {
            self.raise(self.out[id][i], depth + 1);
        }
    }
}
