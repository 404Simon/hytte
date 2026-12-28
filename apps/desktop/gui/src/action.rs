use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Area {
    Login,
    Dialog,
    Page,
}

impl Area {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Login => "login",
            Self::Dialog => "dialog",
            Self::Page => "page",
        }
    }
}

#[derive(Default)]
pub struct Action {
    running: Option<Ticket>,
    pub error: Option<String>,
    pub done: bool,
}

#[derive(Clone, Default)]
pub struct Ticket(Arc<()>);

impl Action {
    pub const fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn runs(&self, ticket: &Ticket) -> bool {
        let running = self.running.as_ref();
        running.is_some_and(|running| Arc::ptr_eq(&running.0, &ticket.0))
    }

    pub fn start(&mut self) -> Option<Ticket> {
        if self.is_running() {
            return None;
        }
        let ticket = Ticket::default();
        *self = Self {
            running: Some(ticket.clone()),
            ..Self::default()
        };
        Some(ticket)
    }

    pub fn finish(&mut self) {
        self.running = None;
        self.done = true;
    }

    pub fn fail(&mut self, error: String) {
        self.running = None;
        self.error = Some(error);
    }
}
