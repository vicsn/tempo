//! Application observations and the attributed quorum model.

use crate::validity::{CallbackSubject, CheckedHeader, fresh_binding_matches};

#[path = "model/evidence.rs"]
pub(crate) mod evidence;
#[path = "model/quorum.rs"]
pub(crate) mod quorum;

pub(crate) use evidence::*;
