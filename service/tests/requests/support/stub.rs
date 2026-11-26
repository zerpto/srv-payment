use std::sync::{Arc, Mutex};

use tonic::Status;

use super::stub_state::StubState;

/// The one server behind every stand-in service.
#[derive(Debug, Clone, Default)]
pub struct Stub(pub Arc<Mutex<StubState>>);

impl Stub {
    /// Refuses a peer call while the peers are down.
    pub fn peer(&self) -> Result<(), Status> {
        if self.0.lock().unwrap().peers_down {
            Err(Status::unimplemented("not served"))
        } else {
            Ok(())
        }
    }
}
