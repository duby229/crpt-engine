//! CRPT Engine: Five-Axiom Minimal Foundation for ω-Categories
//!
//! A stack-only, function-pointer-only Rust instantiation of Compositional Recursive Projection Theory.
//! This crate implements two layers: Compositional Projection (A1-A5) and Categorical Projection.
//!
//! # Architecture
//!
//! - **Layer 1 (crpt_comp)**: Compositional Projection - A1-A5 axioms, projection operator, substrate
//! - **Layer 2 (crpt_cat)**: Categorical Projection - Extensions, morphism codes, regimes
//! - **Facade (crptengine)**: Unified API with storage, composition, validation, error handling
//!
//! # Constraints
//!
//! - **No heap allocations**: Stack-only, fixed-capacity data structures
//! - **No closures**: Function pointers only
//! - **No PhantomData**: All fields serve explicit purposes
//! - **No unused code**: All functions, variables, fields actively used
//! - **Modular API**: Clear separation of concerns across submodules
//!
//! # CRITICAL: CrptEngine is the SOLE API Entry Point
//!
//! ALL operations must go through `CrptEngine`. Internal modules are not intended for direct use.
//! The engine is the single source of truth for all CRPT operations.
//!
//! ## Usage Pattern
//!
//! ```ignore
//! use crpt_engine::{CrptEngine, EngineConfig};
//! use crpt_engine::storage::ElementHandle;
//!
//! // Create engine (the ONLY entry point)
//! let engine = CrptEngine::new(EngineConfig::default());
//!
//! // All operations through engine
//! let x = ElementHandle::new(42);
//! let path = engine.compute_projection(x)?;
//! let equiv = engine.are_equivalent(x, ElementHandle::new(43))?;
//! let axiom_holds = engine.verify_axiom_a1(x)?;
//! ```

pub mod error;
pub mod logging;
pub mod storage;
pub mod composition;
pub mod law_verification;
pub mod categorical_validation;
pub mod api_utils;

// Implementation layers (INTERNAL - do NOT use directly)
mod crpt_comp;
mod crpt_cat;

// Facade module (PRIMARY PUBLIC API)
pub mod crptengine;

// Re-exports for convenience
pub use error::{CrptError, ErrorKind, ErrorContext};
pub use logging::{LogLevel, LogEvent, LogSink, Logger};
pub use storage::{Storage, StorageConfig};
pub use composition::{Composition, CompositionOp};
pub use law_verification::{LawVerifier, VerificationResult};
pub use categorical_validation::{CategoricalValidator, ValidationResult};
pub use api_utils::{ApiContext, ApiResult};
pub use crptengine::{CrptEngine, EngineConfig, EngineState};
