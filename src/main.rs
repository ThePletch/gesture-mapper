use crate::{deps::Dep, evalable::SingleArg};

mod deps;
mod evalable;
mod nodes;

fn main() {
    println!("{:?}", nodes::button::AxisBelowThreshold{ threshold: 30.0 }.with_deps(deps::primitive(35.0)).resolve());
}
