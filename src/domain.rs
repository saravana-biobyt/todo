use crate::events::TodoEvent;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoAggregate {
    pub id: String,
    pub title: String,
    pub completed: bool,
}
impl TodoAggregate {
    pub fn new(id: String) -> Self {
        Self {
            id,
            title: "".into(),
            completed: false,
        }
    }
    pub fn apply(&mut self, event: &TodoEvent) {
        match event {
            TodoEvent::Created { title } => self.title = title.clone(),
            TodoEvent::TitleUpdated { title } => self.title = title.clone(),
            TodoEvent::Completed => self.completed = true,
        }
    }
}
