use crate::deps;

pub trait SingleArg<A> {
    type Output;
    fn eval(&self, arg: A) -> Self::Output;
    fn with_deps(&self, arg: impl deps::Dep<A> + 'static) -> ResolveEval<'_, A, Self> {
        ResolveEval { arg: Box::from(arg), evalable: Box::from(self) }
    }
}
pub struct ResolveEval<'a, A, E: SingleArg<A> + ?Sized> {
    arg: Box<dyn deps::Dep<A>>,
    evalable: Box<&'a E>,
}

impl<A, E: SingleArg<A>> deps::Dep<E::Output> for ResolveEval<'_, A, E> {
    fn resolve(&self) -> E::Output {
        self.evalable.eval(self.arg.resolve())
    }
}