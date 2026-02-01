//! Regime types for Categorical Projection.
//!
//! Regimes are extensions of Compositional Projection that add structure.
//! Types: Morphism-First, Arithmetic, Type-Theoretic.

use crate::error::CrptError;

/// Regime type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegimeType {
    /// Morphism-First: reifies morphisms as objects
    MorphismFirst,
    /// Arithmetic: adds arithmetic operations on substrate
    Arithmetic,
    /// TypeTheoretic: adds type-theoretic structure
    TypeTheoretic,
}

impl RegimeType {
    pub fn description(&self) -> &'static str {
        match self {
            RegimeType::MorphismFirst => "Morphism-First: reifies morphisms as objects",
            RegimeType::Arithmetic => "Arithmetic: adds arithmetic operations",
            RegimeType::TypeTheoretic => "Type-Theoretic: adds type structure",
        }
    }
}

/// A regime: extension of Compositional Projection.
pub struct Regime {
    regime_type: RegimeType,
    is_compatible: bool,
}

impl Regime {
    /// Create new regime of given type.
    pub fn new(regime_type: RegimeType) -> Self {
        Regime {
            regime_type,
            is_compatible: true,
        }
    }

    pub fn regime_type(&self) -> RegimeType {
        self.regime_type
    }

    pub fn is_compatible(&self) -> bool {
        self.is_compatible
    }

    /// Validate regime compatibility with Compositional Projection.
    pub fn validate(&mut self) -> Result<(), CrptError> {
        // Placeholder: actual validation depends on regime implementation
        self.is_compatible = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regime_type_descriptions() {
        assert!(RegimeType::MorphismFirst.description().contains("Morphism-First"));
        assert!(RegimeType::Arithmetic.description().contains("Arithmetic"));
        assert!(RegimeType::TypeTheoretic.description().contains("Type-Theoretic"));
    }

    #[test]
    fn regime_creation() {
        let regime = Regime::new(RegimeType::MorphismFirst);
        assert_eq!(regime.regime_type(), RegimeType::MorphismFirst);
        assert!(regime.is_compatible());
    }
}
