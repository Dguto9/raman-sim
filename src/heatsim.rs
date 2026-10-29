struct HeatSim<F: Fn((usize, usize), f32) -> f32> {
    buffer: ndarray::Array2<f32>,
    diffusivity: f32,
    incident_illum: f32,
    illum_fn: F,
    time_step: f32,
    t: f32,
}

impl<F: Fn((usize, usize), f32) -> f32> HeatSim<F> {
    fn step(&mut self) {
        self.buffer
            .indexed_iter_mut()
            .for_each(|(idx, elem)| *elem = (self.illum_fn)(idx, self.t) * self.time_step);
    }
}
