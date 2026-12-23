//! A tree of boxes: finds what a ray may meet without asking everything.
use crate::math::*;
#[repr(C, align(32))]
#[derive(Clone, Copy)]
pub struct Nw {
    p: [[f32; W]; 6],
    c: [u32; W],
}
/// how many children a node has
const W: usize = 8;
const LEAF: u32 = 1 << 31;
const NONE: u32 = u32::MAX;
#[derive(Clone, Copy)]
pub struct Bx {
    pub lo: V3,
    pub hi: V3,
}
impl Bx {
    pub const E: Bx = Bx { lo: v(f32::MAX, f32::MAX, f32::MAX), hi: v(f32::MIN, f32::MIN, f32::MIN) };
    #[inline(always)]
    pub fn add(&mut self, p: V3) {
        self.lo = self.lo.min(p);
        self.hi = self.hi.max(p)
    }
    #[inline(always)]
    pub fn join(&mut self, b: &Bx) {
        self.lo = self.lo.min(b.lo);
        self.hi = self.hi.max(b.hi)
    }
    #[inline(always)]
    fn area(&self) -> f32 {
        let d = self.hi - self.lo;
        if d.x < 0. {
            0.
        } else {
            d.x * d.y + d.y * d.z + d.z * d.x
        }
    }
}
struct N2 {
    b: Bx,
    l: u32,
    r: u32,
    s: u32,
    n: u32,
}
pub struct Bvh {
    pub nodes: Vec<Nw>,
    pub prims: Vec<u32>,
}
pub fn build(bx: &[Bx], leaf: u32) -> Bvh {
    let mut prims: Vec<u32> = (0..bx.len() as u32).collect();
    if bx.is_empty() {
        return Bvh { nodes: vec![], prims };
    }
    let cen: Vec<V3> = bx.iter().map(|b| (b.lo + b.hi) * 0.5).collect();
    let mut ns: Vec<N2> = Vec::with_capacity(bx.len() * 2);
    fn rec(ns: &mut Vec<N2>, prims: &mut [u32], s: u32, bx: &[Bx], cen: &[V3], leaf: u32) -> u32 {
        let (mut b, mut cb) = (Bx::E, Bx::E);
        for &p in prims.iter() {
            b.join(&bx[p as usize]);
            cb.add(cen[p as usize]);
        }
        let me = ns.len() as u32;
        let n = prims.len();
        ns.push(N2 { b, l: 0, r: 0, s, n: n as u32 });
        if n <= 1 {
            return me;
        }
        const B: usize = 16;
        let e = cb.hi - cb.lo;
        let mut best = (f32::MAX, 0usize, 0usize);
        for ax in 0..3 {
            let w = e.get(ax);
            if w < 1e-9 {
                continue;
            }
            let (lo, k) = (cb.lo.get(ax), B as f32 * 0.9999 / w);
            let mut bb = [Bx::E; B];
            let mut cn = [0u32; B];
            for &p in prims.iter() {
                let i = ((cen[p as usize].get(ax) - lo) * k) as usize;
                bb[i].join(&bx[p as usize]);
                cn[i] += 1;
            }
            let mut ra = [0f32; B];
            let (mut r, mut c) = (Bx::E, 0);
            for i in (1..B).rev() {
                r.join(&bb[i]);
                c += cn[i];
                ra[i] = r.area() * c as f32;
            }
            let (mut l, mut c) = (Bx::E, 0);
            for i in 0..B - 1 {
                l.join(&bb[i]);
                c += cn[i];
                let q = l.area() * c as f32 + ra[i + 1];
                if c > 0 && (c as usize) < n && q < best.0 {
                    best = (q, ax, i)
                }
            }
        }
        let mid = if best.0 == f32::MAX {
            if n <= leaf as usize {
                return me;
            }
            n / 2
        } else {
            if n <= leaf as usize && best.0 + 0.7 * b.area() >= b.area() * n as f32 {
                return me;
            }
            let (lo, k) = (cb.lo.get(best.1), B as f32 * 0.9999 / e.get(best.1));
            let mut i = 0;
            for j in 0..n {
                if ((cen[prims[j] as usize].get(best.1) - lo) * k) as usize <= best.2 {
                    prims.swap(i, j);
                    i += 1
                }
            }
            i
        };
        let (a, c) = prims.split_at_mut(mid);
        let l = rec(ns, a, s, bx, cen, leaf);
        let r = rec(ns, c, s + mid as u32, bx, cen, leaf);
        ns[me as usize].l = l;
        ns[me as usize].r = r;
        ns[me as usize].n = 0;
        me
    }
    rec(&mut ns, &mut prims, 0, bx, &cen, leaf);
    let mut out = Vec::with_capacity(ns.len() / 2);
    fn wide(ns: &[N2], i: u32, out: &mut Vec<Nw>) -> u32 {
        let me = out.len();
        out.push(Nw { p: [[f32::MAX; W], [f32::MIN; W], [f32::MAX; W], [f32::MIN; W], [f32::MAX; W], [f32::MIN; W]], c: [NONE; W] });
        let mut k: Vec<u32> = if ns[i as usize].n > 0 { vec![i] } else { vec![ns[i as usize].l, ns[i as usize].r] };
        while k.len() < W {
            let mut b = (0., usize::MAX);
            for (j, &x) in k.iter().enumerate() {
                let a = ns[x as usize].b.area();
                if ns[x as usize].n == 0 && a >= b.0 {
                    b = (a, j)
                }
            }
            if b.1 == usize::MAX {
                break;
            }
            let x = k.swap_remove(b.1);
            k.push(ns[x as usize].l);
            k.push(ns[x as usize].r);
        }
        for (j, &x) in k.iter().enumerate() {
            let n = &ns[x as usize];
            let c = if n.n > 0 { LEAF | (n.n - 1) << 27 | n.s } else { wide(ns, x, out) };
            let o = &mut out[me];
            for (q, x) in [n.b.lo.x, n.b.hi.x, n.b.lo.y, n.b.hi.y, n.b.lo.z, n.b.hi.z].iter().enumerate() {
                o.p[q][j] = *x
            }
            o.c[j] = c;
        }
        me as u32
    }
    wide(&ns, 0, &mut out);
    Bvh { nodes: out, prims }
}
impl Bvh {
    /// numbers the leaves: from now on each stands for one thing; gives what was in them
    pub fn blocks(&mut self) -> Vec<Vec<u32>> {
        let mut o: Vec<Vec<u32>> = vec![];
        for n in &mut self.nodes {
            for c in &mut n.c {
                if *c != NONE && *c & LEAF != 0 {
                    let (s, k) = ((*c & 0x7ff_ffff) as usize, ((*c >> 27) & 15) as usize + 1);
                    o.push(self.prims[s..s + k].to_vec());
                    *c = LEAF | (o.len() - 1) as u32
                }
            }
        }
        self.prims = (0..o.len() as u32).collect();
        o
    }
    /// calls f with each thing the ray may meet before `t`, near ones first; f shortens t, or returns true to stop
    #[inline(always)]
    pub fn walk<F: FnMut(u32, &mut f32) -> bool>(&self, o: V3, d: V3, t: &mut f32, mut f: F) -> bool {
        if self.nodes.is_empty() {
            return false;
        }
        let fix = |x: f32| {
            if x.abs() < 1e-9 {
                if x < 0. {
                    -1e9
                } else {
                    1e9
                }
            } else {
                1. / x
            }
        };
        let inv = v(fix(d.x), fix(d.y), fix(d.z));
        // (which side of a box the ray meets first)
        let side = [(inv.x < 0.) as usize, (inv.y < 0.) as usize, (inv.z < 0.) as usize];
        let mut st = [std::mem::MaybeUninit::<(u32, f32)>::uninit(); 160];
        let (mut sp, mut cur) = (0usize, 0u32);
        // (safe: only what was written below `sp` is read, and the numbers in a node point into the tree that made them)
        unsafe {
            loop {
                if cur & LEAF != 0 {
                    let (s, n) = ((cur & 0x7ff_ffff) as usize, ((cur >> 27) & 15) as usize + 1);
                    for k in s..s + n {
                        if f(*self.prims.get_unchecked(k), t) {
                            return true;
                        }
                    }
                } else {
                    let n = self.nodes.get_unchecked(cur as usize);
                    let mut ts = [0f32; W];
                    let mut m = boxes(n, o, inv, side, *t, &mut ts);
                    let base = sp;
                    while m != 0 {
                        let j = m.trailing_zeros() as usize;
                        m &= m - 1;
                        let c = n.c[j];
                        if c == NONE {
                            continue;
                        }
                        // (kept sorted, the nearest on top)
                        let mut k = sp;
                        while k > base && st[k - 1].assume_init().1 < ts[j] {
                            st[k] = st[k - 1];
                            k -= 1;
                        }
                        st[k].write((c, ts[j]));
                        sp += 1;
                    }
                }
                loop {
                    if sp == 0 {
                        return false;
                    }
                    sp -= 1;
                    let (c, near) = st[sp].assume_init();
                    if near <= *t {
                        cur = c;
                        break;
                    }
                }
            }
        }
    }
}
/// how far away a ray meets each of a node's eight boxes, and which of them it meets before t (a bit each)
#[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "fma"))]
#[inline(always)]
fn boxes(n: &Nw, o: V3, i: V3, s: [usize; 3], t: f32, ts: &mut [f32; W]) -> u32 {
    use std::arch::x86_64::*;
    unsafe {
        let l = |a: usize, o: f32, i: f32| _mm256_mul_ps(_mm256_sub_ps(_mm256_load_ps(n.p[a].as_ptr()), _mm256_set1_ps(o)), _mm256_set1_ps(i));
        let near = _mm256_max_ps(_mm256_max_ps(l(s[0], o.x, i.x), l(2 + s[1], o.y, i.y)), _mm256_max_ps(l(4 + s[2], o.z, i.z), _mm256_setzero_ps()));
        let far = _mm256_min_ps(_mm256_min_ps(l(1 - s[0], o.x, i.x), l(3 - s[1], o.y, i.y)), l(5 - s[2], o.z, i.z));
        let far = _mm256_min_ps(_mm256_mul_ps(far, _mm256_set1_ps(1.000001)), _mm256_set1_ps(t));
        _mm256_storeu_ps(ts.as_mut_ptr(), near);
        _mm256_movemask_ps(_mm256_cmp_ps::<_CMP_LE_OQ>(near, far)) as u32
    }
}
#[cfg(not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "fma")))]
#[inline(always)]
fn boxes(n: &Nw, o: V3, i: V3, s: [usize; 3], t: f32, ts: &mut [f32; W]) -> u32 {
    let l = |a: usize, j: usize, o: f32, i: f32| (n.p[a][j] - o) * i;
    let mut m = 0;
    for j in 0..W {
        let near = l(s[0], j, o.x, i.x).max(l(2 + s[1], j, o.y, i.y)).max(l(4 + s[2], j, o.z, i.z)).max(0.);
        let far = l(1 - s[0], j, o.x, i.x).min(l(3 - s[1], j, o.y, i.y)).min(l(5 - s[2], j, o.z, i.z));
        ts[j] = near;
        m |= ((near <= (far * 1.000001).min(t)) as u32) << j;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    /// where a ray meets a box, asked without the tree
    fn meet(b: &Bx, o: V3, d: V3) -> Option<f32> {
        let (mut a, mut z) = (0f32, f32::MAX);
        for k in 0..3 {
            let (l, h) = ((b.lo.get(k) - o.get(k)) / d.get(k), (b.hi.get(k) - o.get(k)) / d.get(k));
            a = a.max(l.min(h));
            z = z.min(l.max(h));
        }
        (a <= z).then_some(a)
    }
    #[test]
    fn the_tree_finds_what_asking_every_box_finds() {
        let all: Vec<Bx> = (0..700)
            .map(|i| {
                let (c, r) = (hv(i) * 4., 0.02 + 0.3 * hf2(i, 9));
                Bx { lo: c - V3::ONE * r, hi: c + V3::ONE * r }
            })
            .collect();
        let tree = build(&all, 4);
        let mut met = 0;
        for i in 0..2000 {
            let (o, d) = (hv(i + 5000) * 6., hv(i + 9000).norm());
            let slow = all.iter().filter_map(|b| meet(b, o, d)).fold(f32::MAX, f32::min);
            let mut t = f32::MAX;
            tree.walk(o, d, &mut t, |k, t| {
                if let Some(x) = meet(&all[k as usize], o, d) {
                    *t = t.min(x)
                }
                false
            });
            assert_eq!(slow, t, "ray {i}");
            met += (t < f32::MAX) as u32;
        }
        assert!((200..1900).contains(&met), "{met} of 2000 rays met something");
    }
}
