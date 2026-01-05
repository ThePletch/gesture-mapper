pub struct PrimitiveDep<K: Copy> {
    pub value: K
}

impl<K: Copy> super::Dep<K> for PrimitiveDep<K> {
    fn resolve(&self) -> K {
        self.value
    }
}