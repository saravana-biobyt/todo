pub enum TodoCommand {
    Create { title: String },
    UpdateTitle { title: String },
    Complete,
}
