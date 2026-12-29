use super::Node;
use crate::terminals::NodeTerminals;

impl Node {
    pub(crate) fn terminals(&self) -> &NodeTerminals {
        &self.terminals
    }
}
