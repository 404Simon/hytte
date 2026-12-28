#[derive(Default)]
pub struct Action {
    pub busy: bool,
    pub error: Option<String>,
}

impl Action {
    pub fn start(&mut self) -> bool {
        self.error = None;
        !std::mem::replace(&mut self.busy, true)
    }

    pub fn fail(&mut self, error: String) {
        self.busy = false;
        self.error = Some(error);
    }
}
