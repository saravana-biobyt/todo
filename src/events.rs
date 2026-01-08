use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TodoEvent {
    Created { title: String },
    TitleUpdated { title: String },
    Completed,
}
