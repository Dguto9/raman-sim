use std::sync::Arc;
use uom::si::{f64::*, ratio::ratio};

use crate::pattern::Pattern;

pub struct HeatSim {
    buffer: ndarray::Array2<f64>, // construction of this needs to have units of Temperature
    t: Time,
}

pub struct HeatSimParams {
    diffusivity: DiffusionCoefficient, // Thermal diffusivity coefficient across the sample surface
    incident_illum: HeatFluxDensity,   // Incident illumination multiplier on the pattern
    pattern: Arc<dyn Pattern>,
    time_step: Time,
    exp_time: Time,
    illuminated_size: (Length, Length),
    absorption_coeff: Ratio,
}

impl HeatSim {
    fn step(&mut self, params: HeatSimParams) {
        // let shape = self.buffer.shape().to_owned();
        // self.buffer.indexed_iter_mut().for_each(|(idx, elem)| {
        //     *elem += (params.pattern(
        //         idx.0 as f64 / shape[0] as f64,
        //         idx.1 as f64 / shape[1] as f64,
        //         self.t,
        //     ) * params.incident_illum
        //         * params.time_step)
        //         .get::<TemperatureInterval>()
        // });
        todo!()
    }
}

impl HeatSimParams {
    fn pattern(&self, x: f64, y: f64, t: Time) -> f64 {
        self.pattern
            .eval_at(x, y, (t / self.exp_time).get::<ratio>() as usize) as usize as f64
    }
}
