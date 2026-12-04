
pub trait Summarize: IntoIterator<Item = usize> + Sized {
    fn to_sparse(self, condition: fn(Self::Item) -> bool) -> Vec<usize> {
        let mut result: Vec<Self::Item> = vec![];
        for (index, e) in self.into_iter().enumerate() {
            if condition(e) {
                result.push(index);
            }
        }
        result
    }
}

impl<C: IntoIterator<Item = usize>> Summarize for C {}
