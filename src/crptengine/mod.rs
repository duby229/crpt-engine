//! Facade API for CRPT Engine.
//!
//! This module provides the public API interface that clients use.
//! It coordinates Layer 1 (Compositional Projection) and Layer 2 (Categorical Projection).

mod crptengine;

pub use crptengine::{CrptEngine, EngineConfig, EngineState};
