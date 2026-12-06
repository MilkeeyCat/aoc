use std::collections::{HashMap, HashSet};

struct Point {
    x: isize,
    y: isize,
}

struct Grid<'a>(Vec<Vec<&'a str>>);

impl<'a> Grid<'a> {
    fn new(lines: &'a str) -> Self {
        let mut lights: HashMap<&str, HashSet<&str>> = HashMap::new();

        for line in lines.trim_end().split('\n') {
            let (light_id, conns) = line.split_once('-').unwrap();
            let conns: Vec<_> = conns.split(',').collect();

            lights.entry(light_id).or_default().extend(&conns);

            for conn in conns {
                lights.entry(conn).or_default().insert(light_id);
            }
        }

        let corner = lights
            .iter()
            .find(|(_, conns)| conns.len() == 2)
            .map(|(&light_id, _)| light_id)
            .unwrap();
        let mut line = {
            let mut path = Vec::with_capacity((lights.len() as f64).sqrt() as usize);

            path.push(corner);

            loop {
                let next = lights[path.last().unwrap()]
                    .iter()
                    .find(|&light_id| lights[light_id].len() < 4 && !path.contains(light_id))
                    .unwrap();

                path.push(next);

                if lights[next].len() == 2 {
                    break path;
                }
            }
        };
        let mut grid = Vec::new();

        for _ in 0..line.len() - 1 {
            let mut new_line = Vec::with_capacity(line.len());

            for light_id in &line {
                let next = *lights[light_id]
                    .iter()
                    .find(|&light_id| !line.contains(light_id))
                    .unwrap();

                new_line.push(next);
                assert!(lights.get_mut(next).unwrap().remove(light_id));
            }

            grid.push(line);

            line = new_line;
        }

        grid.push(line);

        Self(grid)
    }

    fn rotate(&mut self) {
        let n = self.0.len();

        for i in 0..n {
            for j in (i + 1)..n {
                let (top, bottom) = self.0.split_at_mut(j);

                std::mem::swap(&mut top[i][j], &mut bottom[0][i]);
            }
        }

        for row in self.0.iter_mut() {
            row.reverse();
        }
    }

    fn flip(&mut self, vertically: bool) {
        if vertically {
            self.0.reverse();
        } else {
            for row in self.0.iter_mut() {
                row.reverse();
            }
        }
    }

    fn orient(&mut self, hints: &HashMap<&str, Point>) {
        for (i, (la, a)) in hints.iter().enumerate() {
            for (lb, b) in hints.iter().skip(i + 1) {
                let lap = self.local_coords_of(la);
                let lbp = self.local_coords_of(lb);
                let ldiffx = (lap.x - lbp.x).abs();
                let ldiffy = (lap.y - lbp.y).abs();
                let diffx = (a.x - b.x).abs();
                let diffy = (a.y - b.y).abs();

                if ldiffx > ldiffy && diffx < diffy || ldiffx < ldiffy && diffx > diffy {
                    self.rotate();

                    return self.orient(hints);
                }

                if lap.x > lbp.x && a.x < b.x || lap.x < lbp.x && a.x > b.x {
                    self.flip(true);

                    return self.orient(hints);
                }

                if lap.y > lbp.y && a.y < b.y || lap.y < lbp.y && a.y > b.y {
                    self.flip(false);

                    return self.orient(hints);
                }
            }
        }
    }

    fn local_coords_of(&self, id: &str) -> Point {
        for (x, row) in self.0.iter().enumerate() {
            for (y, &light_id) in row.iter().enumerate() {
                if id == light_id {
                    return Point {
                        x: x.try_into().unwrap(),
                        y: y.try_into().unwrap(),
                    };
                }
            }
        }

        unreachable!()
    }

    fn coords_of(&self, light_id: &str, hints: &HashMap<&str, Point>) -> Point {
        let mut mulx = 0;
        let mut muly = 0;

        for (i, (la, a)) in hints.iter().enumerate() {
            for (lb, b) in hints.iter().skip(i + 1) {
                let lpa = self.local_coords_of(la);
                let lpb = self.local_coords_of(lb);
                let diffx = (a.x - b.x).abs();
                let diffy = (a.y - b.y).abs();

                if diffx > 0 {
                    mulx = (lpa.x - lpb.x).abs() / diffx;
                }

                if diffy > 0 {
                    muly = (lpa.y - lpb.y).abs() / diffy;
                }
            }
        }

        let (l, hp) = hints.iter().next().unwrap();
        let lp = self.local_coords_of(l);
        let originx = hp.x - lp.x * mulx;
        let originy = hp.y - lp.y * muly;
        let p = self.local_coords_of(light_id);

        Point {
            x: originx + p.x * mulx,
            y: originy + p.y * muly,
        }
    }
}

pub(super) fn run(contents: &str) {
    let mut grid = Grid::new(&contents);
    let hints = &HashMap::from([
        ("1", Point { x: 47, y: 30 }),
        ("2", Point { x: 29, y: 59 }),
        ("3", Point { x: 56, y: 35 }),
    ]);

    grid.orient(hints);

    let result = grid.coords_of("2026", hints);

    println!("x: {}, y: {}", result.x, result.y);
}
