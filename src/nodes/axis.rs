// Scales an axis from its current zero point to a new one.
pub struct ScaleAxis {
    pub scaling_factor: f32,
    pub zero_point: f32,
    pub resulting_zero_point: f32,
}

impl crate::evalable::SingleArg<f32> for ScaleAxis {
    type Output = f32;

    fn eval(&self, axis: f32) -> f32 {
        (axis - self.zero_point) * self.scaling_factor + self.resulting_zero_point
    }
}

// Shifts an axis's potential values up or down by some amount, wrapping any values
// at the top to the bottom.
pub struct ShiftAxis {
    min: f32,
    max: f32,
    shift_amount: f32,
}

impl crate::evalable::SingleArg<f32> for ShiftAxis {
    type Output = f32;

    fn eval(&self, axis: f32) -> f32 {
        let axis_range = self.max - self.min;
        (axis - self.min + self.shift_amount) % axis_range + self.min
    }
}
