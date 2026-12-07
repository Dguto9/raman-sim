mod heatsim;
mod noisesim;
mod pattern;

use heatsim::{HeatSim, HeatSimParams};
use ndarray::Array2;

struct Sweep {
    start: f64,
    end: f64,
    steps: usize,
}
impl Sweep {
    fn new(start: f64, end: f64, steps: usize) -> Self {
        Self { start, end, steps }
    }
    fn sweep(&self) -> impl DoubleEndedIterator<Item = f64> + ExactSizeIterator<Item = f64> {
        (0..self.steps)
            .into_iter()
            .map(|x| (x as f64) / (self.steps as f64) * (self.end - self.start) + self.start)
    }
}

struct Grid {
    exp_time: Sweep,
    laser_power: Sweep,
}
// impl Grid {
//     fn iter_sims(&self) -> impl Iterator<Item = HeatSim>
// }

fn main() {}
