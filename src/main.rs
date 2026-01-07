use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
struct TodoAggregate {
    id: String,
    title: String,
    completed: bool,
}

impl TodoAggregate {
    fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            title: "".to_string(),
            completed: false,
        }
    }

    fn apply(&mut self, event: &TodoEvent) {
        match event {
            TodoEvent::Created { title } => {
                self.title = title.clone();
            }
            TodoEvent::TitleUpdated { title } => {
                self.title = title.clone();
            }
            TodoEvent::Completed => {
                self.completed = true;
            }
            TodoEvent::Deleted => {
                self.title = "[DELETED]".to_string();
            }
        }
    }
}

// EVENTS 

#[derive(Clone, Debug)]
enum TodoEvent {
    Created { title: String },
    TitleUpdated { title: String },
    Completed,
    Deleted,
}

// COMMANDS 

enum TodoCommand {
    Create { title: String },
    UpdateTitle { title: String },
    Complete,
    Delete,
}

// EVENT STORE (in-memory) 

struct EventStore {
    events: HashMap<String, Vec<TodoEvent>>,
    idempotency_keys: HashSet<String>,
}

impl EventStore {
    fn new() -> Self {
        Self {
            events: HashMap::new(),
            idempotency_keys: HashSet::new(),
        }
    }

    fn append(&mut self, aggregate_id: &str, idempotency_key: &str, event: TodoEvent) -> bool {
        if self.idempotency_keys.contains(idempotency_key) {
            println!(" Duplicate command ignored");
            return false;
        }

        self.events
            .entry(aggregate_id.to_string())
            .or_default()
            .push(event);

        self.idempotency_keys.insert(idempotency_key.to_string());

        true
    }

    fn load(&self, aggregate_id: &str) -> Vec<TodoEvent> {
        self.events.get(aggregate_id).cloned().unwrap_or_default()
    }
}


   // SNAPSHOT STORE

struct SnapshotStore {
    snapshots: HashMap<String, TodoAggregate>,
    retention: usize,
}

impl SnapshotStore {
    fn new(retention: usize) -> Self {
        Self {
            snapshots: HashMap::new(),
            retention,
        }
    }

    fn get(&self, id: &str) -> Option<TodoAggregate> {
        self.snapshots.get(id).cloned()
    }

    fn maybe_snapshot(&mut self, id: &str, aggregate: &TodoAggregate, event_count: usize) {
        if event_count % self.retention == 0 {
            self.snapshots.insert(id.to_string(), aggregate.clone());
            println!(" Snapshot taken for {}", id);
        }
    }
}


   // READ MODEL


#[derive(Debug)]
struct ReadModel {
    todos: HashMap<String, String>,
}

impl ReadModel {
    fn new() -> Self {
        Self {
            todos: HashMap::new(),
        }
    }

    fn apply(&mut self, id: &str, event: &TodoEvent) {
        match event {
            TodoEvent::Created { title } => {
                self.todos.insert(id.to_string(), title.clone());
            }
            TodoEvent::TitleUpdated { title } => {
                self.todos.insert(id.to_string(), title.clone());
            }
            TodoEvent::Deleted => {
                self.todos.remove(id);
            }
            _ => {}
        }
    }
}

  // COMMAND HANDLER

fn handle_command(
    id: &str,
    command: TodoCommand,
    idempotency_key: &str,
    store: &mut EventStore,
    snapshots: &mut SnapshotStore,
    read_model: &mut ReadModel,
) {
    let mut aggregate = if let Some(snapshot) = snapshots.get(id) {
        snapshot
    } else {
        let mut agg = TodoAggregate::new(id);
        for event in store.load(id) {
            agg.apply(&event);
        }
        agg
    };

    let event = match command {
        TodoCommand::Create { title } => TodoEvent::Created { title },
        TodoCommand::UpdateTitle { title } => TodoEvent::TitleUpdated { title },
        TodoCommand::Complete => TodoEvent::Completed,
        TodoCommand::Delete => TodoEvent::Deleted,
    };

    if store.append(id, idempotency_key, event.clone()) {
        aggregate.apply(&event);
        read_model.apply(id, &event);

        let event_count = store.load(id).len();
        snapshots.maybe_snapshot(id, &aggregate, event_count);
    }
}

fn main() {
    let mut store = EventStore::new();
    let mut snapshots = SnapshotStore::new(2); // snapshot every 2 events
    let mut read_model = ReadModel::new();

    let id = "todo-1";

    handle_command(
        id,
        TodoCommand::Create {
            title: "Learn CQRS".to_string(),
        },
        "cmd-1",
        &mut store,
        &mut snapshots,
        &mut read_model,
    );

    handle_command(
        id,
        TodoCommand::UpdateTitle {
            title: "Learn CQRS + ES".to_string(),
        },
        "cmd-2",
        &mut store,
        &mut snapshots,
        &mut read_model,
    );

    handle_command(
        id,
        TodoCommand::Delete,
        "cmd-3",
        &mut store,
        &mut snapshots,
        &mut read_model,
    );

    println!("\n READ MODEL:");
    println!("{:#?}", read_model.todos);
}
