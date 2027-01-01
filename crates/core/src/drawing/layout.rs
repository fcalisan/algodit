//! Kutuları bağlantılarına göre katman katman dizer.
//!
//! Her kutu kendine gelenlerin altındaki katmandadır. Katman atlayan ok,
//! geçtiği katmanlarda boş bir yer tutar; böylece kutuların üstünden geçmez.

const GAP_X: f32 = 40.;
const GAP_Y: i32 = 60;
/// Katman atlayan okun tuttuğu yerin eni.
const LANE: f32 = 20.;
/// Birbirine bağlı olmayan grupların arası ve bir sıranın en uzun hâli.
const GAP_GROUP: i32 = 60;
const ROW: i32 = 900;
const SWEEPS: usize = 12;
const GRID: i32 = 10;

/// Kutuların sol üst köşeleri. En soldaki ve en üstteki 0'dadır.
pub(super) fn arrange(sizes: &[(i32, i32)], links: &[(usize, usize)]) -> Vec<[i32; 2]> {
    let mut places = vec![[0, 0]; sizes.len()];
    let (mut x, mut y, mut tallest) = (0, 0, 0);
    for group in groups(sizes.len(), links) {
        let (found, width, height) = Layers::new(&group, sizes, links).solve();
        if x > 0 && x + width > ROW {
            (x, y, tallest) = (0, y + tallest + GAP_GROUP, 0);
        }
        for (index, [left, top]) in group.iter().zip(found) {
            places[*index] = [x + left, y + top];
        }
        x += width + GAP_GROUP;
        tallest = tallest.max(height);
    }
    places
}

/// Birbirine bağlı kutular, ilk geldikleri sırayla.
fn groups(count: usize, links: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut group: Vec<usize> = (0..count).collect();
    for (a, b) in links {
        let (keep, drop) = (group[*a].min(group[*b]), group[*a].max(group[*b]));
        group
            .iter_mut()
            .filter(|g| **g == drop)
            .for_each(|g| *g = keep);
    }
    let all = |first: usize| (0..count).filter(|index| group[*index] == first).collect();
    (0..count)
        .filter(|index| group[*index] == *index)
        .map(all)
        .collect()
}

/// Katmanda yer tutan kutu ya da ok.
struct Slot {
    width: f32,
    layer: usize,
    /// Kutuların ortası.
    x: f32,
    up: Vec<usize>,
    down: Vec<usize>,
    /// Oksa, iki ucundaki kutular.
    lane: Option<(usize, usize)>,
}

struct Layers {
    slots: Vec<Slot>,
    layers: Vec<Vec<usize>>,
    heights: Vec<i32>,
    sizes: Vec<(i32, i32)>,
}

impl Layers {
    fn new(group: &[usize], sizes: &[(i32, i32)], links: &[(usize, usize)]) -> Self {
        let sizes: Vec<_> = group.iter().map(|index| sizes[*index]).collect();
        let local = |index: usize| group.iter().position(|known| *known == index);
        let links: Vec<(usize, usize)> = links
            .iter()
            .filter_map(|(a, b)| Some((local(*a)?, local(*b)?)))
            .filter(|(a, b)| a != b)
            .collect();
        let links = without_loops(sizes.len(), &links);
        let ranks = ranks(sizes.len(), &links);
        let slot = |width: f32, layer: usize| Slot {
            width,
            layer,
            x: 0.,
            up: Vec::new(),
            down: Vec::new(),
            lane: None,
        };
        let boxes = sizes.iter().zip(&ranks);
        let mut slots: Vec<Slot> = boxes.map(|((w, _), rank)| slot(*w as f32, *rank)).collect();
        for (a, b) in links {
            let mut above = a;
            for layer in ranks[a] + 1..ranks[b] {
                slots.push(Slot {
                    lane: Some((a, b)),
                    ..slot(LANE, layer)
                });
                let lane = slots.len() - 1;
                slots[above].down.push(lane);
                slots[lane].up.push(above);
                above = lane;
            }
            slots[above].down.push(b);
            slots[b].up.push(above);
        }
        let count = ranks.iter().max().map_or(0, |last| last + 1);
        let layers: Vec<Vec<usize>> = (0..count)
            .map(|layer| {
                (0..slots.len())
                    .filter(|s| slots[*s].layer == layer)
                    .collect()
            })
            .collect();
        let tallest = |layer: usize| {
            let boxes = sizes.iter().zip(&ranks).filter(|(_, rank)| **rank == layer);
            boxes.map(|((_, h), _)| *h).max().unwrap_or(0)
        };
        let heights = (0..count).map(tallest).collect();
        Self {
            slots,
            layers,
            heights,
            sizes,
        }
    }

    /// Yerler, en ve boy.
    fn solve(mut self) -> (Vec<[i32; 2]>, i32, i32) {
        for layer in 0..self.layers.len() {
            self.settle(layer, |_, _| 0.);
        }
        // Önce sıra, sonra yer: komşularının ortasına yaklaşan kutuların okları
        // daha az kesişir.
        for sweep in 0..SWEEPS {
            let down = sweep % 2 == 0;
            let order: Vec<usize> = if down {
                (1..self.layers.len()).collect()
            } else {
                (0..self.layers.len().saturating_sub(1)).rev().collect()
            };
            for layer in order {
                if sweep < SWEEPS / 2 {
                    self.sort(layer, down);
                }
                self.settle(layer, |this, slot| {
                    this.middle(slot, down).unwrap_or(this.slots[slot].x)
                });
            }
        }
        // Kutu kaçınca kendi oku da kayar, öteki katmanlara yeniden bakılır.
        for _ in 0..SWEEPS {
            for layer in 0..self.layers.len() {
                self.avoid_lines(layer);
            }
        }
        self.finish()
    }

    fn top(&self, layer: usize) -> i32 {
        self.heights[..layer]
            .iter()
            .map(|height| height + GAP_Y)
            .sum()
    }

    /// Katmandan geçen okun yeri ve kutuların ondan uzak duracağı mesafe.
    fn line(&self, slot: usize) -> Option<(f32, f32)> {
        let middle = |layer: usize| self.top(layer) as f32 + self.heights[layer] as f32 / 2.;
        let (a, b) = self.slots[slot].lane?;
        let (from, to) = (&self.slots[a], &self.slots[b]);
        // Kutunun altından çıkar, ötekinin üstüne girer.
        let top = middle(from.layer) + self.sizes[a].1 as f32 / 2.;
        let bottom = middle(to.layer) - self.sizes[b].1 as f32 / 2.;
        let slope = (to.x - from.x) / (bottom - top);
        let layer = self.slots[slot].layer;
        let clear = slope.abs() * self.heights[layer] as f32 / 2. + LANE;
        Some((from.x + slope * (middle(layer) - top), clear))
    }

    /// Katmandaki kutuları, oturdukları yere en yakın boş yere koyar.
    fn avoid_lines(&mut self, layer: usize) {
        let lines: Vec<(f32, f32)> = self.layers[layer]
            .iter()
            .filter_map(|slot| self.line(*slot))
            .collect();
        // Yerleşenlerin ortası ve yarı eni.
        let mut placed: Vec<(f32, f32)> = Vec::new();
        for slot in self.layers[layer].clone() {
            if self.slots[slot].lane.is_some() {
                continue;
            }
            let (x, half) = (self.slots[slot].x, self.slots[slot].width / 2.);
            let taken = lines.iter().map(|(at, clear)| (*at, clear + half));
            let taken = taken.chain(placed.iter().map(|(at, other)| (*at, other + half + GAP_X)));
            let taken: Vec<(f32, f32)> = taken.collect();
            let free = |x: &f32| taken.iter().all(|(at, far)| (x - at).abs() > far - 0.5);
            let beside = taken.iter().flat_map(|(at, far)| [at - far, at + far]);
            let nearest = std::iter::once(x).chain(beside).filter(free);
            let nearest = nearest.min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()));
            let x = nearest.unwrap_or(x);
            self.slots[slot].x = x;
            placed.push((x, half));
        }
    }

    fn middle(&self, slot: usize, down: bool) -> Option<f32> {
        let slot = &self.slots[slot];
        let near = if down { &slot.up } else { &slot.down };
        let sum: f32 = near.iter().map(|index| self.slots[*index].x).sum();
        (!near.is_empty()).then_some(sum / near.len() as f32)
    }

    fn sort(&mut self, layer: usize, down: bool) {
        let mut order = std::mem::take(&mut self.layers[layer]);
        let wanted = |slot: &usize| self.middle(*slot, down).unwrap_or(self.slots[*slot].x);
        order.sort_by(|a, b| wanted(a).total_cmp(&wanted(b)));
        self.layers[layer] = order;
    }

    /// Katmandakileri sıralarını bozmadan istedikleri yere en yakın koyar.
    fn settle(&mut self, layer: usize, wanted: impl Fn(&Self, usize) -> f32) {
        let order = &self.layers[layer];
        let mut offset = 0.;
        // Araları çıkarılınca sıra "azalmayan sayılar" olur: bozan komşular
        // ortalamalarında birleşir.
        let mut blocks: Vec<(f32, usize)> = Vec::new();
        let mut offsets = Vec::with_capacity(order.len());
        for (index, slot) in order.iter().enumerate() {
            if index > 0 {
                let before = &self.slots[order[index - 1]];
                let gap = if before.lane.is_some() || self.slots[*slot].lane.is_some() {
                    GAP_X / 2.
                } else {
                    GAP_X
                };
                offset += (before.width + self.slots[*slot].width) / 2. + gap;
            }
            offsets.push(offset);
            let target = self
                .line(*slot)
                .map_or_else(|| wanted(self, *slot), |(x, _)| x);
            blocks.push((target - offset, 1));
            while let [.., (a, n), (b, m)] = blocks[..]
                && a > b
            {
                blocks.truncate(blocks.len() - 2);
                let mean = (a * n as f32 + b * m as f32) / (n + m) as f32;
                blocks.push((mean, n + m));
            }
        }
        let places = blocks
            .iter()
            .flat_map(|(x, count)| std::iter::repeat_n(*x, *count));
        let places: Vec<f32> = places.zip(offsets).map(|(x, offset)| x + offset).collect();
        for (slot, x) in self.layers[layer].clone().into_iter().zip(places) {
            self.slots[slot].x = x;
        }
    }

    fn finish(self) -> (Vec<[i32; 2]>, i32, i32) {
        let lefts = self
            .sizes
            .iter()
            .zip(&self.slots)
            .map(|((w, _), slot)| slot.x - *w as f32 / 2.);
        let first = lefts.clone().fold(f32::MAX, f32::min);
        let snap = |x: f32| (x / GRID as f32).round() as i32 * GRID;
        let places: Vec<[i32; 2]> = lefts
            .zip(&self.slots)
            .zip(&self.sizes)
            .map(|((x, slot), (_, h))| {
                let free = self.heights[slot.layer] - h;
                [snap(x - first), self.top(slot.layer) + free / 2]
            })
            .collect();
        let rights = places.iter().zip(&self.sizes).map(|([x, _], (w, _))| x + w);
        let width = rights.max().unwrap_or(0);
        let height = (self.top(self.layers.len()) - GAP_Y).max(0);
        (places, width, height)
    }
}

/// Geri dönen oklar ters çevrilir: katman hesabı döngüde bitmezdi.
fn without_loops(count: usize, links: &[(usize, usize)]) -> Vec<(usize, usize)> {
    #[derive(Clone, Copy, PartialEq)]
    enum Seen {
        No,
        Open,
        Done,
    }
    let mut seen = vec![Seen::No; count];
    let mut straight = Vec::with_capacity(links.len());
    for start in 0..count {
        if seen[start] != Seen::No {
            continue;
        }
        seen[start] = Seen::Open;
        // Gezilen kutu ve sıradaki oku. Özyineleme uzun zincirde yığını taşırırdı.
        let mut path = vec![(start, 0)];
        while let Some((at, next)) = path.last_mut() {
            let at = *at;
            let link = links
                .iter()
                .enumerate()
                .skip(*next)
                .find(|(_, (from, _))| *from == at);
            let Some((index, (_, to))) = link else {
                seen[at] = Seen::Done;
                path.pop();
                continue;
            };
            *next = index + 1;
            match seen[*to] {
                Seen::Open => straight.push((*to, at)),
                Seen::Done => straight.push((at, *to)),
                Seen::No => {
                    straight.push((at, *to));
                    seen[*to] = Seen::Open;
                    path.push((*to, 0));
                }
            }
        }
    }
    straight.sort_unstable();
    straight.dedup();
    straight
}

/// Her kutunun katmanı: kendine gelen en uzun yolun boyu.
fn ranks(count: usize, links: &[(usize, usize)]) -> Vec<usize> {
    let mut ranks = vec![0; count];
    // Döngü yoktur: en çok kutu sayısı kadar turda durulur.
    for _ in 0..count {
        let mut moved = false;
        for (a, b) in links {
            if ranks[*b] <= ranks[*a] {
                ranks[*b] = ranks[*a] + 1;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    ranks
}
