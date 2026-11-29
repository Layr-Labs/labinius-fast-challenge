//! Exhaust alternatives below the same strict gap budget as the facet bound.
use super::{pair, solve, Move, P, POWERS, Q, SITES, UNITS, N};

const CAP: usize = 1024;

#[derive(Clone, Copy)]
struct Atom {
    cost: i32,
    side: [i32; 2],
    site: usize,
    unit: usize,
}

struct Search {
    atoms: Vec<Atom>,
    order: [[i16; 6]; SITES],
    prefix: [i32; SITES * 6 + 1],
    nodes: usize,
    cap: usize,
}

impl Search {
    fn lower(&self, from: usize, count: usize) -> i32 {
        if from + count > self.atoms.len() {
            return i32::MAX;
        }
        self.prefix[from + count] - self.prefix[from]
    }

    fn close(&self, from: usize, mut budget: i32, need: usize, [s, t]: [i32; 2], used: u128) -> bool {
        let Some((moves, weight)) = solve(s, t) else { return false };
        if weight < need {
            return false;
        }
        for m in moves.into_iter().filter(|m| m.site != SITES) {
            let Some(unit) = UNITS.iter().position(|&(a,b)| a == m.a && b == m.b) else { return false };
            let at = self.order[m.site][unit];
            if used >> m.site & 1 != 0 || i32::from(at) < from as i32 {
                return false;
            }
            budget -= self.atoms[at as usize].cost;
        }
        budget >= 0
    }

    // Some(false) excludes all rivals. Some(true) finds one. None is the work limit.
    fn visit(&mut self, from: usize, budget: i32, need: usize, side: [i32; 2], used: u128) -> Option<bool> {
        if self.nodes == self.cap {
            return None;
        }
        self.nodes += 1;
        if need == 0 && side == [0, 0] {
            return Some(true);
        }
        if self.lower(from, need) > budget {
            return Some(false);
        }
        if self.lower(from, 3) > budget {
            return Some(self.close(from, budget, need, side, used));
        }
        let next_need = need.saturating_sub(1);
        for i in from..self.atoms.len() {
            let atom = self.atoms[i];
            let left = budget - atom.cost;
            if left < 0 || self.lower(i + 1, next_need) > left {
                break;
            }
            let bit = 1u128 << atom.site;
            if used & bit != 0 {
                continue;
            }
            let residual = [(side[0] - atom.side[0]).rem_euclid(Q), (side[1] - atom.side[1]).rem_euclid(Q)];
            if self.visit(i + 1, left, next_need, residual, used | bit)? {
                return Some(true);
            }
        }
        Some(false)
    }
}

fn run<const LIMIT: usize>(r: &[[i16; 8]; N], class: usize, lane: usize, locked: &[Move; 2],
                           budget: i32, need: usize, side: [i32; 2]) -> Option<bool> {
    let mut atoms = Vec::new();
    for site in 0..SITES {
        if locked.iter().any(|m| m.site == site) {
            continue;
        }
        let (a, b) = pair(r, class, lane, site);
        let (x, y) = (2 * a + b, a + 2 * b);
        let form = [x, y, y - x, -x, -y, x - y];
        for (unit, ((u, v), linear)) in UNITS.into_iter().zip(form).enumerate() {
            let cost = P + linear;
            debug_assert!(cost >= 0);
            if cost <= budget {
                let side = core::array::from_fn(|h| {
                    (u * i32::from(POWERS[site][h]) + v * i32::from(POWERS[site + SITES][h])).rem_euclid(Q)
                });
                atoms.push(Atom { cost, side, site, unit });
            }
        }
    }
    if atoms.len() < need {
        return Some(false);
    }
    atoms.sort_unstable_by_key(|x| x.cost);
    let mut run = Search { atoms, order: [[-1; 6]; SITES], prefix: [0; SITES * 6 + 1], nodes: 0, cap: LIMIT };
    for (i,a) in run.atoms.iter().enumerate() {
        run.order[a.site][a.unit] = i as i16;
        run.prefix[i + 1] = run.prefix[i] + a.cost;
    }
    if run.lower(0, need) > budget {
        return Some(false);
    }
    run.visit(0, budget, need, side, 0)
}

/// Mean-centered hex representatives make every local energy increment nonnegative.
/// Below p² a rival can contain only single units. A distinct rival contains at least
/// 5 - weight units, by the distance of the two-root checks.
#[cold]
#[inline(never)]
pub(super) fn excludes(r: &[[i16; 8]; N], class: usize, lane: usize, locked: &[Move; 2],
                       cost: i64, weight: usize, side: [i32; 2]) -> bool {
    let budget = (super::MARGIN_SCALE * cost + super::MARGIN) / (super::MARGIN_SCALE * i64::from(P));
    budget < i64::from(P) && run::<CAP>(r, class, lane, locked, budget as i32, 5 - weight, side) == Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::NONE;

    fn brute(r: &[[i16; 8]; N], upto: usize, site: usize, cost: i32, need: usize, side: [i32;2]) -> bool {
        if cost < 0 {
            return false;
        }
        if site == upto {
            return need == 0 && side == [0,0];
        }
        if brute(r, upto, site+1, cost, need, side) {
            return true;
        }
        let (a,b)=pair(r,0,0,site);
        let original = a*a+a*b+b*b;
        for u in -2i32..=2 {
            for v in -2i32..=2 {
                let weight = u.abs().max(v.abs()).max((u+v).abs()) as usize;
                if weight==0 || weight>2 { continue; }
                let (z,w)=(a+P*u,b+P*v);
                let price=(z*z+z*w+w*w-original)/P;
                let residual=core::array::from_fn(|h| (side[h]-u*i32::from(POWERS[site][h])
                    -v*i32::from(POWERS[site+SITES][h])).rem_euclid(Q));
                if brute(r,upto,site+1,cost-price,need.saturating_sub(weight),residual) {
                    return true;
                }
            }
        }
        false
    }

    #[test]
    fn small_reference_all_patterns() {
        let mut state=2314u32;
        let mut rng=|m:u32| {state=state.wrapping_mul(1664525).wrapping_add(1013904223);(state%m) as i32};
        for i in 0..1024 {
            let mut r=[[0i16;8];N];
            let sites=3+rng(5) as usize;
            let mut a=0;
            let mut b=0;
            let mut need=0;
            for site in 0..sites {
                let (mut x, mut y)=(rng(P as u32)-4860,rng(P as u32)-4860);
                if (x+y).abs()+x.abs().max(y.abs())>P {
                    let shift=P*(x+y).signum();
                    if x.abs()>=y.abs(){x-=shift;}else{y-=shift;}
                }
                r[4*site][0]=x as i16;
                r[4*site+4*SITES][0]=y as i16;
                if i&1==0 && rng(3)>0 {
                    let (u,v)=UNITS[rng(6) as usize];
                    a+=u*i32::from(POWERS[site][0])+v*i32::from(POWERS[site+SITES][0]);
                    b+=u*i32::from(POWERS[site][1])+v*i32::from(POWERS[site+SITES][1]);
                    need+=1;
                }
            }
            if i&1!=0 { a=rng(Q as u32);b=rng(Q as u32);need=i%6; }
            let side=[a.rem_euclid(Q),b.rem_euclid(Q)];
            let budget=rng(P as u32);
            assert_eq!(run::<100_000>(&r,0,0,&[NONE;2],budget,need,side),
                       Some(brute(&r,sites,0,budget,need,side)));
        }
    }

    #[test]
    fn equal_cost_alternative_cap_and_exclusion() {
        let mut r=[[0i16;8];N];
        let mut a=0;
        let mut b=0;
        for site in 0..3 {
            r[4*site][0]=4860;
            r[4*(site+SITES)][0]=1; // The shift (-1,0) ties at this boundary.
            a-=i32::from(POWERS[site][0]);
            b-=i32::from(POWERS[site][1]);
        }
        let s=[a.rem_euclid(Q),b.rem_euclid(Q)];
        assert_eq!(run::<1000>(&r,0,0,&[NONE;2],0,3,s),Some(true));
        assert_eq!(run::<0>(&r,0,0,&[NONE;2],0,3,s),None);
        let locked=[Move{site:0,a:-1,b:0},NONE];
        assert_eq!(run::<1000>(&r,0,0,&locked,0,3,s),Some(false));
        assert!(excludes(&[[0;8];N],0,0,&[NONE;2],0,0,[0,0]));
        assert!(!excludes(&r,0,0,&[NONE;2],i64::from(P)*i64::from(P),2,[0,0]));
    }
}
