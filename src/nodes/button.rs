pub enum ButtonTickState {
    Active,          // button is pressed and was pressed last tick
    JustUnpressed,  // button is not pressed but was pressed last tick
    Inactive,        // button is not pressed and was not pressed last tick
    JustPressed,    // button is pressed but was not pressed last tick
}

pub struct ButtonState {
    active: bool,
    tick_state: ButtonTickState,
}

#[derive(Debug)]
pub struct AxisBelowThreshold {
    pub threshold: f32
}

impl crate::evalable::SingleArg<f32> for AxisBelowThreshold {
    type Output = bool;

    fn eval(&self, axis: f32) -> bool {
        axis < self.threshold
    }
}