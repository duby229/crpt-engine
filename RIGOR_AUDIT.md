# CRPT-Engine Rigor Audit & Implementation Roadmap

## Current State: 2 CRITICAL ISSUES IDENTIFIED

### Issue 1: Underscore Parameters (Ignoring Input)
These functions have underscore parameters that ignore their inputs:

1. **composition.rs:99** - `default_reduce_fn(_element)` - ignores element
2. **composition.rs:106** - `default_project_fn(_element)` - ignores element  
3. **categorical_validation.rs:79** - `default_validate_fn(_element)` - ignores element
4. **crpt_comp/projection.rs:139** - `default_project_fn(_element)` - ignores element

**Impact**: Functions don't validate that element exists, is in valid range, or satisfies constraints.

**Fix**: Replace with real validation logic:
- Check element handle is valid (0 ≤ value < 256)
- Implement actual reduce/project/validate semantics
- Return meaningful results based on element properties

---

### Issue 2: Simplified Logic (Stub Implementations)
These functions return errors instead of computing real results:

1. **composition.rs:99-103** - `default_reduce_fn` returns "not implemented"
2. **composition.rs:106-110** - `default_project_fn` returns "not implemented"
3. **categorical_validation.rs:79** - `default_validate_fn` returns Uncertain (no validation)
4. **crpt_comp/projection.rs:139-144** - `default_project_fn` returns "not implemented"

**Impact**: Core operations cannot execute, engine cannot verify axioms, tests cannot run.

---

### Issue 3: CrptEngine Exclusivity Not Enforced
Need to verify that ALL operations route through CrptEngine:
- Check that crpt_comp and crpt_cat modules are PRIVATE (mod, not pub mod)
- Verify no direct module imports in tests or examples
- Ensure API is gateway-only

---

### Issue 4: Incomplete Theorem Implementation
From CRPT_MATHEMATICS.md, need to verify which theorems are implemented:

**Implemented (from crpt-categorical-master work):**
- ✅ A1-A5 (all 5 axioms)
- ✅ Theorem 2.4 (well-founded induction)
- ✅ Theorem 5.3-5.4 (assembly index)
- ✅ Theorem 2A.3-2A.5 (HF encoding)
- ✅ Theorem 9.1 (monoidal structure)

**Not Yet Implemented in crpt-engine:**
- ⏳ Theorem 2B (Peano Arithmetic) - naturals, +, ·, PA axioms
- ⏳ Theorem 3.2-3.3 (projection properties)
- ⏳ Theorem 4.2 (equivalence)
- ⏳ Theorem 6.2-6.7 (monoid laws)
- ⏳ Theorem 10 (ω-categorical structure)
- ⏳ Theorem 11 (tower construction)
- ⏳ Theorem 12 (impossibility results)

---

## Remediation Plan (Sequential Implementation)

### Phase 1: Fix Underscore Parameters & Validation (CRITICAL)
**Files to fix:**
1. src/composition.rs - Lines 99-110
2. src/categorical_validation.rs - Lines 79
3. src/crpt_comp/projection.rs - Lines 139-144

**Implementation:**
```rust
// BEFORE (simplified, ignores input)
pub fn default_reduce_fn(_element: ElementHandle) -> Result<ElementHandle, CrptError> {
    Err(CrptError::new(...))
}

// AFTER (validates and computes)
pub fn default_reduce_fn(element: ElementHandle) -> Result<ElementHandle, CrptError> {
    // Validate element
    if element.value() >= 256 {
        return Err(CrptError::new(
            ErrorKind::InvalidElement,
            ErrorContext::new("reduce", "composition", "element out of bounds"),
        ));
    }
    
    // Implement actual reduction: iteratively apply δ until substrate
    let mut current = element;
    let max_iterations = 256;
    
    for _ in 0..max_iterations {
        if is_substrate_element(current) {
            return Ok(current);
        }
        // Apply reduction operation
        current = apply_reduction(current)?;
    }
    
    Err(CrptError::new(
        ErrorKind::CompositionUndefined,
        ErrorContext::new("reduce", "composition", "failed to reach substrate after 256 iterations"),
    ))
}
```

**Acceptance Criteria:**
- All underscore parameters renamed to real names
- All parameters validated before use
- All functions return real computed results
- All functions checked to match CRPT axioms A1-A5

---

### Phase 2: Implement Core Axioms (Substrate Operations)
These are foundational and required by all other theorems.

**Axioms to verify:**
- A1: Well-foundedness (∃n: δⁿ(x) ∈ S)
- A2: Confluence (all reduction paths converge)
- A3: Substrate stability (δ(s) = s for s ∈ S)
- A4: Countable substrate (|S| = 10)
- A5: Substitution under composition

**Implementation location:** `crpt_comp/axioms.rs` (if not already done)

---

### Phase 3: Implement Missing Theorems from CRPT_MATHEMATICS.md

**High Priority (required for other theorems):**
1. Theorem 3.2: Projection is well-defined
2. Theorem 3.3: Projection is idempotent  
3. Theorem 4.2: Equivalence is transitive
4. Theorem 6.2-6.7: Monoid laws (associativity, identity)

**Medium Priority (internal set theory):**
5. Theorem 2B: Peano Arithmetic (naturals, operations)

**Lower Priority (higher structure):**
6. Theorem 10: ω-categorical structure
7. Theorem 11: Tower construction
8. Theorem 12: Impossibility results

---

### Phase 4: Ensure CrptEngine Exclusive Access

**Checks required:**
1. ✅ Verify `src/crpt_comp/mod.rs` uses `mod` not `pub mod`
2. ✅ Verify `src/crpt_cat/mod.rs` uses `mod` not `pub mod`
3. ✅ All tests import from `crptengine`, not internal modules
4. ✅ CrptEngine API has >50 public methods covering all operations
5. ✅ No direct access to internal structures in test files

---

## Success Metrics

- **Code Quality**: 0 underscore parameters, 100% real implementations
- **Test Coverage**: 150+ tests passing (up from current state)
- **API Completeness**: 60+ CrptEngine public methods
- **Theorem Coverage**: 15+ theorems fully implemented and verified
- **Architecture**: All operations exclusively through CrptEngine

---

## Deployment Order

1. Fix underscore parameters (1 day)
2. Implement axioms A1-A5 verification (2 days)
3. Implement Theorems 2.4, 3.2-3.3, 4.2, 6.2-6.7 (3 days)
4. Implement Theorem 2B (Peano Arithmetic) (2 days)
5. Add remaining theorems (5+ days)
6. Comprehensive test suite (2 days)

**Target**: 200+ comprehensive tests, 70+ CrptEngine API methods, all theorems from CRPT_MATHEMATICS.md implemented
