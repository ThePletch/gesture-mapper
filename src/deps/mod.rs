mod primitives;

pub trait Dep<T> {
    fn resolve(&self) -> T;
}

pub fn primitive<K: Copy>(value: K) -> primitives::PrimitiveDep<K> {
    primitives::PrimitiveDep { value }
}
