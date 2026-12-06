use std::collections::{HashMap, HashSet};

#[derive(Debug)]
struct Grid<'a>(HashMap<&'a str, HashSet<&'a str>>);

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

        Self(lights)
    }

    fn corners(&self) -> [&'a str; 4] {
        self.0
            .iter()
            .filter(|(_, conns)| conns.len() == 2)
            .map(|(&light_id, _)| light_id)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }

    fn side(&self) -> Vec<&'a str> {
        let mut path = Vec::with_capacity((self.0.len() as f64).sqrt() as usize);

        path.push(self.corners()[0]);

        loop {
            let next = self.0[path.last().unwrap()]
                .iter()
                .find(|&light_id| self.0[light_id].len() < 4 && !path.contains(light_id))
                .unwrap();

            path.push(next);

            if self.0[next].len() == 2 {
                break path;
            }
        }
    }

    fn center(&self) -> &'a str {
        let side = self.side();
        let center = side.len() / 2;
        let mut bad = HashSet::from([side[center - 1], side[center + 1]]);
        let mut current = side[center];

        for _ in 0..center {
            let conns = &self.0[current];

            for light_id in conns
                .iter()
                .filter(|&light_id| bad.contains(light_id))
                .collect::<Vec<_>>()
            {
                bad.extend(&self.0[light_id]);
            }

            current = conns
                .iter()
                .find(|&&light_id| !bad.contains(light_id))
                .unwrap();
        }

        current
    }
}

pub(super) fn run(contents: &str) {
    let grid = Grid::new(contents);

    println!("{}", grid.center());
}
