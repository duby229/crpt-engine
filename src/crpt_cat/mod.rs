//! Categorical Projection Layer
//!
//! Second layer: extensions of Compositional Projection with morphism codes,
//! type-theoretic structures, and regime-based constructions.
//!
//! # Key Components
//!
//! - **monoidal_lift**: Semantic category 𝒞_P and strict monoidal category (§7-§9)
//! - **regimes**: Morphism regimes (MorphismFirst, Arithmetic, TypeTheoretic)
//! - **morphism_codes**: Morphism code representations and codecs
//! - **categorical_structure**: Category and functor structures

mod monoidal_lift;
pub mod regimes;
pub mod morphism_codes;
pub mod categorical_structure;

pub(crate) use monoidal_lift::{
    SemanticObject, SemanticMorphism, TensorProduct, StrictMonoidalCategory,
    concrete_tensor_apply,
};
pub use regimes::{Regime, RegimeType};
pub use morphism_codes::{MorphismCode, MorphismCodec};
pub use categorical_structure::{CategoryStructure, FunctorStructure};

#[cfg(test)]
mod tests {
    #[test]
    fn crpt_cat_module_loads() {
        assert!(true);
    }
}
