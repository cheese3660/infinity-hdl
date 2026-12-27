use ptree::TreeBuilder;
use std::fmt::Display;

pub trait TreeBuilderExtensions {
    fn begin(&mut self, value: impl Display);
    fn leaf(&mut self, value: impl Display);
}

impl TreeBuilderExtensions for TreeBuilder {
    fn begin(&mut self, value: impl Display) {
        self.begin_child(format!("{}", value));
    }

    fn leaf(&mut self, value: impl Display) {
        self.add_empty_child(format!("{}", value));
    }
}
