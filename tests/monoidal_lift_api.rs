//! Integration tests for monoidal lift through CrptEngine.
//!
//! Tests the semantic category 𝒞_P and strict monoidal category structure
//! accessed through the unified engine API.

#[cfg(test)]
mod monoidal_lift_tests {
    use crpt_engine::CrptEngine;
    use crpt_engine::EngineConfig;
    use crpt_engine::storage::ElementHandle;

    #[test]
    fn engine_creates_semantic_objects() {
        let engine = CrptEngine::new(EngineConfig::default());
        
        let obj1 = engine.create_semantic_object(ElementHandle::new(1));
        let obj2 = engine.create_semantic_object(ElementHandle::new(2));
        
        // Objects should be distinct
        assert_ne!(obj1, obj2);
    }

    #[test]
    fn engine_creates_semantic_morphisms() {
        let engine = CrptEngine::new(EngineConfig::default());
        
        let morph = engine.create_semantic_morphism(
            ElementHandle::new(1),
            ElementHandle::new(2),
        );
        
        // Verify source and target
        assert_eq!(morph.source(), ElementHandle::new(1));
        assert_eq!(morph.target(), ElementHandle::new(2));
    }

    #[test]
    fn engine_creates_tensor_products() {
        let engine = CrptEngine::new(EngineConfig::default());
        
        let x = engine.create_semantic_object(ElementHandle::new(1));
        let y = engine.create_semantic_object(ElementHandle::new(2));
        let tensor = engine.create_tensor_product(x, y);
        
        // Verify tensor contains both objects
        assert_eq!(tensor.left(), x);
        assert_eq!(tensor.right(), y);
    }

    #[test]
    fn engine_categorical_objects_are_distinct() {
        let engine = CrptEngine::new(EngineConfig::default());
        
        let obj1 = engine.create_semantic_object(ElementHandle::new(5));
        let obj2 = engine.create_semantic_object(ElementHandle::new(5));
        
        // Same element creates same object (comparison works)
        assert_eq!(obj1, obj2);
    }

    #[test]
    fn engine_morphism_composition_validates() {
        let engine = CrptEngine::new(EngineConfig::default());
        
        let f = engine.create_semantic_morphism(
            ElementHandle::new(1),
            ElementHandle::new(2),
        );
        let g = engine.create_semantic_morphism(
            ElementHandle::new(2),
            ElementHandle::new(3),
        );
        
        // These should compose (f.target == g.source)
        let comp_result = f.compose(g);
        assert!(comp_result.is_ok());
    }

    #[test]
    fn engine_morphism_composition_incompatible() {
        let engine = CrptEngine::new(EngineConfig::default());
        
        let f = engine.create_semantic_morphism(
            ElementHandle::new(1),
            ElementHandle::new(2),
        );
        let g = engine.create_semantic_morphism(
            ElementHandle::new(3),
            ElementHandle::new(4),
        );
        
        // These should NOT compose (f.target != g.source)
        let comp_result = f.compose(g);
        assert!(comp_result.is_err());
    }

    #[test]
    fn engine_categorical_api_via_engine_only() {
        // This test verifies that all categorical operations go through engine
        let engine = CrptEngine::new(EngineConfig::default());
        
        // Create objects
        let x = engine.create_semantic_object(ElementHandle::new(1));
        let y = engine.create_semantic_object(ElementHandle::new(2));
        
        // Create tensor
        let xy = engine.create_tensor_product(x, y);
        
        // Verify structure
        assert_eq!(xy.left(), x);
        assert_eq!(xy.right(), y);
    }
}
