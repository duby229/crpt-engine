# CRPT Engine - Development Guidelines for Agents

This document specifies the exact requirements and constraints for implementing the CRPT Engine crate.

## Core Constraints (Absolute - No Exceptions)

### Memory Model
- **NO heap allocations** - Stack only, fixed-capacity data structures
- **NO closures** - Function pointers exclusively
- **NO PhantomData** - All struct fields must serve explicit purposes and be actively used
- **NO unused code** - All functions, variables, and fields must have specific purposes and be used exactly for those purposes
- **NO underscore variables** - Cannot use `_` to hide or silence compiler warnings

### Code Quality
- All imports must be used - no dead imports
- All struct fields must be accessed - no PhantomData, no unused fields
- All functions must be called - no dead code
- All variables must serve their declared purpose - no temporary/throwaway variables
- Explicit error handling everywhere - no unwrap, no panic (except in tests/examples)

## Architecture

### Module Organization Pattern

**Rule: mod.rs files contain ONLY exports and reexports plus important trait definitions**

Structure:
```
module/
  mod.rs          ← Reexports and important trait/enum definitions only
  module.rs       ← All implementation code
  submod1.rs      ← Sub-module implementations
  submod2.rs      ← Sub-module implementations
```

Example: `crptengine/`
```
crptengine/
  mod.rs              ← Reexports: CrptEngine, EngineConfig, EngineState
  crptengine.rs       ← Actual impl of CrptEngine and EngineConfig
  composition_ops.rs  ← Composition-related operations
  projection_ops.rs   ← Projection-related operations
```

### Facade Layer (crptengine module)

The `crptengine` module is the primary public API. It should expose:
- `CrptEngine` - Main engine struct
- `EngineConfig` - Configuration type
- `EngineState` - Engine state enum
- Storage utilities
- Composition operations
- Validation operations
- Error types
- Logging utilities

### Implementation Layers

#### Layer 1: crpt_comp (Compositional Projection - A1-A5)
Implements axioms A1-A5 and derived operators:
- `axioms.rs` - Axiom definitions and checkers
- `projection.rs` - Projection operator P
- `substrate.rs` - Substrate and substrate elements
- `equivalence.rs` - Semantic equivalence ≈
- `assembly_index.rs` - Assembly index (complexity measure)

#### Layer 2: crpt_cat (Categorical Projection)
Implements categorical extensions:
- `regimes.rs` - Regime types (Morphism-First, Arithmetic, Type-Theoretic)
- `morphism_codes.rs` - Morphism reification as codes
- `categorical_structure.rs` - Category and functor structures

### Foundational Modules

#### error.rs
- `ErrorKind` enum - All error types
- `ErrorContext` struct - Error context information
- `CrptError` struct - Complete error type
- Convenience macros: `error_context!`, `crpt_error!`

#### logging.rs
- `LogLevel` enum - Debug, Info, Warn, Error
- `LogComponent` enum - System components
- `LogEvent` struct - Single log event
- `Logger` struct - Logger with function pointer sink
- `LogSink` function pointer type

#### storage.rs
- `StorageConfig` - Configuration for storage capacities
- `ElementHandle` - Handle to stored element
- `MorphismHandle` - Handle to stored morphism
- `StoredElement` - Element metadata
- `StoredMorphism` - Morphism metadata
- `Storage` - Fixed-capacity stack-only storage

#### composition.rs
- `CompositionOp` enum - Operation types
- `CompositionResult` - Result of composition
- `Composition` struct - Composition handler with function pointers

#### law_verification.rs
- `VerificationResult` enum - Valid, Invalid, IncompleteData
- `VerifyLawFn` function pointer type
- `LawVerifier` struct - Law verification handler

#### categorical_validation.rs
- `ValidationResult` enum - Valid, Invalid, Uncertain
- `ValidateFn` function pointer type
- `CategoricalValidator` struct - Categorical validation handler

#### api_utils.rs
- `ApiContext` struct - Context for API operations
- `ApiResult<T>` - Result type for API operations

## Function Pointer Design Pattern

All extensible/pluggable behavior uses function pointers:

```rust
pub type CustomFn = fn(Args) -> Result<Output, CrptError>;

pub struct Handler {
    custom_fn: CustomFn,
}

impl Handler {
    pub fn new(custom_fn: CustomFn) -> Self {
        Handler { custom_fn }
    }

    pub fn execute(&self, args: Args) -> Result<Output, CrptError> {
        (self.custom_fn)(args)
    }
}

pub fn default_custom_fn(args: Args) -> Result<Output, CrptError> {
    Err(CrptError::new(ErrorKind::..., ErrorContext::new(...)))
}
```

## Error Handling Requirements

Every fallible operation must:
1. Define specific `ErrorKind` variant
2. Provide `ErrorContext` with:
   - Function name (from `function!()` macro or literal)
   - Module name (from `module!()` macro or literal)
   - Detailed message explaining what failed

Example:
```rust
Err(CrptError::new(
    ErrorKind::StorageFull,
    ErrorContext::new("store_element", "storage", "element capacity exceeded"),
))
```

## Naming Conventions

### Modules
- Lowercase with underscores: `crpt_comp`, `morphism_codes`
- Core modules: `error`, `logging`, `storage`, `composition`, `law_verification`, `categorical_validation`, `api_utils`
- Layer modules: `crpt_comp`, `crpt_cat`
- Facade: `crptengine`

### Types
- PascalCase: `CrptError`, `Storage`, `EngineConfig`
- Enum variants: PascalCase: `Valid`, `Invalid`, `IncompleteData`
- Function pointer types: Suffix `Fn`: `VerifyLawFn`, `ProjectionFn`

### Functions
- snake_case: `store_element`, `check_axiom`, `validate_composition`
- Constructor: `new`
- Accessors: `handle()`, `depth()`, `config()` (no `get_` prefix)
- Predicates: `is_valid()`, `contains()`, `in_substrate()`
- Operation: `compose()`, `reduce()`, `project()`

### Constants/Capacities
- UPPERCASE_SNAKE_CASE for rare constants
- Store capacities as fields in config structs

## Testing Requirements

All modules must include `#[cfg(test)]` test modules with:
- Creation tests
- Happy path tests
- Error condition tests
- Boundary/overflow tests

Tests must NOT:
- Use `unwrap()`/`expect()` on operations (test the Result directly)
- Ignore errors
- Use placeholder implementations

Example:
```rust
#[test]
fn storage_overflow() {
    let config = StorageConfig::new(2, 512, 128);
    let mut storage = Storage::new(config);
    
    let elem = StoredElement::new(1, 0, true);
    storage.store_element(elem).expect("first store failed");
    storage.store_element(elem).expect("second store failed");
    
    let result = storage.store_element(elem);
    assert!(result.is_err());
}
```

## Documentation Requirements

Every public item must have:
- `///` doc comment
- Summary line explaining purpose
- Usage examples for complex types
- Invariants/preconditions where applicable

Module-level doc comments:
```rust
//! Brief description of module purpose.
//!
//! More detailed explanation of what this module does and how it fits
//! into the overall architecture.
```

## Implementation Checklist

When implementing a new feature:

- [ ] Create appropriate module/file
- [ ] Add function pointer types if extensible
- [ ] Implement with stack-only, zero-allocation code
- [ ] Add comprehensive error types to ErrorKind if needed
- [ ] Document all public items
- [ ] Add full test coverage
- [ ] Verify no compiler warnings
- [ ] Update module reexports in parent mod.rs
- [ ] Verify all fields/functions actively used
- [ ] No PhantomData, no underscore variables, no unused imports

## Performance Expectations

- All operations must be stack-based and predictable
- Fixed-capacity bounded by compile-time constants or config
- No dynamic allocation overhead
- Function pointers have zero cost
- Logarithmic or better complexity for core operations

## Future Extensions (Design for)

Architecture should support:
- Pluggable composition implementations (via function pointers)
- Custom validators (via function pointers)
- Custom log sinks (via function pointers)
- Multiple storage backends (future work)
- Formal verification hooks (future work)

---

**Last Updated:** February 1, 2026  
**Version:** 1.0  
**Status:** Active Development
