pub struct Request {
    pub owner: String,
    pub category: String,
    pub priority: u32,
}

#[derive(Default)]
pub struct RequestQueue {
    requests: Vec<Request>,
}

impl RequestQueue {
    pub fn add(&mut self, request: Request) {
        self.remove(&request.owner);

        let position = self
            .requests
            .partition_point(|other| other.priority > request.priority);

        self.requests.insert(position, request);
    }

    pub fn remove(&mut self, owner: &str) {
        self.requests.retain(|request| request.owner != owner);
    }

    pub fn top(&self) -> Option<&Request> {
        self.requests.get(0)
    }
}
