pub trait Pattern {
    fn eval_at(&self, x: f64, y: f64, frame: usize) -> bool;
}

enum PatternErr {
    InvalidSize,
    OutOfBounds,
}

pub struct Mura {
    size: usize,
    buffer: Vec<bool>,
}
impl Mura {
    fn new(size: usize) -> Result<Self, PatternErr> {
        if ((size - 1) % 4) != 0 && !is_prime(size) {
            return Err(PatternErr::InvalidSize);
        }
        let mut buffer = Vec::with_capacity(size * size);
        for y in 0..size {
            for x in 0..size {
                buffer[x + size * y] = if x == 0 {
                    false
                } else if y == 0 {
                    true
                } else if euler_criterion(x, size) && euler_criterion(y, size) {
                    true
                } else {
                    false
                }
            }
        }
        Ok(Self { size, buffer })
    }
}
impl Pattern for Mura {
    fn eval_at(&self, x: f64, y: f64, frame: usize) -> bool {
        let round_pos = (
            (x * self.size as f64).floor() as usize,
            (y * self.size as f64).floor() as usize,
        );
        let offset = (frame % self.size, frame / self.size);
        let offset_pos = (round_pos.0 + offset.0, round_pos.1 + offset.1);
        self.buffer[offset_pos.0 + offset_pos.1 * self.size]
    }
}

pub struct SinglePix {
    res: (usize, usize),
}
impl SinglePix {
    fn new(x: usize, y: usize) -> Self {
        Self { res: (x, y) }
    }
}
impl Pattern for SinglePix {
    fn eval_at(&self, x: f64, y: f64, frame: usize) -> bool {
        let round_pos = (
            (x * self.res.0 as f64).floor() as usize,
            (y * self.res.1 as f64).floor() as usize,
        );
        let offset_pos = (frame % self.res.0, frame / self.res.0);
        return round_pos == offset_pos;
    }
}

fn is_prime(x: usize) -> bool {
    for i in 2..x {
        if x % i == 0 {
            return false;
        }
    }
    return true;
}
fn euler_criterion(i: usize, p: usize) -> bool {
    return (i ^ ((p - 1) / 2)) % p == 1;
}
