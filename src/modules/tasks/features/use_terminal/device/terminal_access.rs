use super::terminals::NodeTerminals;
use crate::devices::Node;

impl Node {
    pub(crate) fn terminals(&self) -> &NodeTerminals {
        &self.terminals
    }
}
