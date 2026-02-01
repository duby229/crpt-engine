//! Integration tests using CrptEngine as the sole API.
//!
//! All CRPT operations must go through CrptEngine.
//! This ensures the engine is the single source of truth.
//! Tests verify that CrptEngine correctly implements all axioms and theorems.

#[cfg(test)]
mod integration_tests {
    use crpt_engine::CrptEngine;
    use crpt_engine::EngineConfig;
    use crpt_engine::EngineState;
    use crpt_engine::storage::ElementHandle;

    #[test]
    fn engine_is_sole_api_for_projection() {
        let engine = CrptEngine::new(EngineConfig::default());
        let x = ElementHandle::new(42);
        let path = engine.compute_projection(x).expect("projection failed");
        assert!(path.substrate_element().value() < 10, 
            "projection should reach substrate");
    }

    #[test]
    fn engine_is_sole_api_for_equivalence() {
        let engine = CrptEngine::new(EngineConfig::default());
        let x = ElementHandle::new(20);
        let y = ElementHandle::new(21);
        let equiv = engine.are_equivalent(x, y).expect("equivalence check failed");
        assert!(equiv);
    }

    #[test]
    fn engine_is_sole_api_for_substrate_operations() {
        let engine = CrptEngine::new(EngineConfig::default());
        let a = ElementHandle::new(1);
        let b = ElementHandle::new(2);
        let result = engine.substrate_add(a, b).expect("substrate_add failed");
        assert!(result.value() < 10, "substrate operation must produce substrate element");
    }

    #[test]
    fn engine_verifies_all_five_axioms() {
        let engine = CrptEngine::new(EngineConfig::default());

        let a1 = engine.verify_axiom_a1(ElementHandle::new(100))
            .expect("A1 check failed");
        assert!(a1, "Axiom A1 (well-foundedness) must hold");

        let a2 = engine.verify_axiom_a2(ElementHandle::new(100))
            .expect("A2 check failed");
        assert!(a2, "Axiom A2 (confluence) must hold");

        let a3 = engine.verify_axiom_a3(ElementHandle::new(5))
            .expect("A3 check failed");
        assert!(a3, "Axiom A3 (substrate stability) must hold");

        let a4 = engine.verify_axiom_a4()
            .expect("A4 check failed");
        assert!(a4, "Axiom A4 (countable substrate) must hold");

        let a5 = engine.verify_axiom_a5(
            ElementHandle::new(20),
            ElementHandle::new(21),
            ElementHandle::new(30),
            ElementHandle::new(31),
        ).expect("A5 check failed");
        assert!(a5, "Axiom A5 (substitution under composition) must hold");
    }

    #[test]
    fn engine_verifies_projection_theorems() {
        let engine = CrptEngine::new(EngineConfig::default());
        let x = ElementHandle::new(100);

        let t32 = engine.verify_theorem_3_2(x).expect("T3.2 failed");
        assert!(t32, "Theorem 3.2 (idempotence) must hold");

        let t33 = engine.verify_theorem_3_3(x).expect("T3.3 failed");
        assert!(t33, "Theorem 3.3 (respects reduction) must hold");
    }

    #[test]
    fn engine_verifies_equivalence_theorems() {
        let engine = CrptEngine::new(EngineConfig::default());
        let x = ElementHandle::new(20);
        let y = ElementHandle::new(30);
        let z = ElementHandle::new(40);

        let ref_check = engine.verify_theorem_4_2_reflexivity(x)
            .expect("reflexivity failed");
        assert!(ref_check, "Theorem 4.2 reflexivity must hold");

        let sym_check = engine.verify_theorem_4_2_symmetry(x, y)
            .expect("symmetry failed");
        assert!(sym_check, "Theorem 4.2 symmetry must hold");

        let trans_check = engine.verify_theorem_4_2_transitivity(x, y, z)
            .expect("transitivity failed");
        assert!(trans_check, "Theorem 4.2 transitivity must hold");
    }

    #[test]
    fn engine_verifies_monoid_theorems() {
        let engine = CrptEngine::new(EngineConfig::default());
        let a = ElementHandle::new(1);
        let b = ElementHandle::new(2);
        let c = ElementHandle::new(3);

        let closure = engine.verify_theorem_6_2(a, b)
            .expect("closure failed");
        assert!(closure, "Theorem 6.2 (closure) must hold");

        let assoc = engine.verify_theorem_6_4(a, b, c)
            .expect("associativity failed");
        assert!(assoc, "Theorem 6.4 (associativity) must hold");

        let unit = engine.verify_theorem_6_5(a)
            .expect("unit failed");
        assert!(unit, "Theorem 6.5 (unit element) must hold");

        let monoid = engine.verify_theorem_6_7(a, b, c)
            .expect("monoid failed");
        assert!(monoid, "Theorem 6.7 (monoid structure) must hold");
    }

    #[test]
    fn engine_handles_projection_path_correctly() {
        let engine = CrptEngine::new(EngineConfig::default());
        let x = ElementHandle::new(1000);
        let path = engine.compute_projection(x)
            .expect("projection failed");

        let substrate = path.substrate_element();
        let substrate_val = substrate.value();
        assert!(substrate_val < 10, 
            "element {} not in substrate [0,10)", substrate_val);

        assert!(path.depth() > 0, 
            "large element should require reduction steps");
    }

    #[test]
    fn engine_equivalence_classes_are_correct() {
        let engine = CrptEngine::new(EngineConfig::default());
        let elements = vec![
            ElementHandle::new(20),
            ElementHandle::new(21),
            ElementHandle::new(22),
        ];

        for (i, &x) in elements.iter().enumerate() {
            for (j, &y) in elements.iter().enumerate() {
                let equiv = engine.are_equivalent(x, y)
                    .expect("equivalence check failed");
                assert!(equiv, 
                    "elements at index {} and {} should be equivalent", i, j);
            }
        }
    }

    #[test]
    fn engine_substrate_monoid_closed() {
        let engine = CrptEngine::new(EngineConfig::default());
        for a_val in 0..10 {
            for b_val in 0..10 {
                let a = ElementHandle::new(a_val);
                let b = ElementHandle::new(b_val);
                let result = engine.substrate_add(a, b)
                    .expect("substrate_add failed");
                let result_val = result.value();
                assert!(result_val < 10, 
                    "substrate operation produced {}, not in substrate", result_val);
            }
        }
    }

    #[test]
    fn engine_monoid_has_identity() {
        let engine = CrptEngine::new(EngineConfig::default());
        let zero = ElementHandle::new(0);

        for a_val in 0..10 {
            let a = ElementHandle::new(a_val);
            let a_plus_zero = engine.substrate_add(a, zero)
                .expect("a + 0 failed");
            let zero_plus_a = engine.substrate_add(zero, a)
                .expect("0 + a failed");
            
            assert_eq!(a_plus_zero, a, "a ⊕ 0 should equal a");
            assert_eq!(zero_plus_a, a, "0 ⊕ a should equal a");
        }
    }

    #[test]
    fn engine_monoid_associative() {
        let engine = CrptEngine::new(EngineConfig::default());
        let test_cases = vec![
            (1, 2, 3),
            (0, 0, 0),
            (5, 3, 7),
            (1, 1, 1),
        ];

        for (a_val, b_val, c_val) in test_cases {
            let a = ElementHandle::new(a_val);
            let b = ElementHandle::new(b_val);
            let c = ElementHandle::new(c_val);

            let ab = engine.substrate_add(a, b).expect("a+b failed");
            let ab_c = engine.substrate_add(ab, c).expect("(a+b)+c failed");

            let bc = engine.substrate_add(b, c).expect("b+c failed");
            let a_bc = engine.substrate_add(a, bc).expect("a+(b+c) failed");

            assert_eq!(ab_c, a_bc, 
                "associativity failed for ({}, {}, {})", a_val, b_val, c_val);
        }
    }

    #[test]
    fn engine_configuration_controls_depth() {
        let config = EngineConfig::default();
        let engine = CrptEngine::new(config);
        let x = ElementHandle::new(100);
        let result = engine.compute_projection(x);
        assert!(result.is_ok(), "projection should succeed within depth limits");
    }

    #[test]
    fn engine_state_management() {
        let config = EngineConfig::default();
        let mut engine = CrptEngine::new(config);
        
        assert_eq!(engine.state(), EngineState::Initialized);
        
        engine.set_state(EngineState::Running);
        assert_eq!(engine.state(), EngineState::Running);
    }

    #[test]
    fn engine_verifies_well_founded_induction() {
        let engine = CrptEngine::new(EngineConfig::default());

        // Property φ: "element is valid" (always true in this test)
        let base_case = |_s: ElementHandle| -> Result<bool, crpt_engine::CrptError> {
            // Base case: all substrate elements satisfy φ
            Ok(true)
        };

        // Inductive step: assuming φ(δ(x)), verify φ(x) for non-substrate x
        let inductive_step = |_x: ElementHandle| -> Result<bool, crpt_engine::CrptError> {
            // If the reduced element satisfies φ, then x satisfies φ
            Ok(true)
        };

        // Test elements from outside substrate
        let test_elements = vec![
            ElementHandle::new(20),
            ElementHandle::new(50),
            ElementHandle::new(100),
            ElementHandle::new(200),
        ];

        let result = engine.verify_theorem_2_4_well_founded_induction(
            base_case,
            inductive_step,
            &test_elements,
        ).expect("well-founded induction verification failed");

        assert!(result, "Well-founded induction principle should hold when base and inductive cases are satisfied");
    }

    #[test]
    fn engine_verifies_assembly_index_theorems() {
        let engine = CrptEngine::new(EngineConfig::default());

        // Test substrate elements (index 0)
        let substrate_elem = ElementHandle::new(5);
        let tree = engine.get_assembly_tree(substrate_elem).expect("tree failed");
        assert_eq!(tree.step_count(), 0, "substrate elements require 0 reduction steps");

        // Test non-substrate elements (index > 0)
        let non_substrate = ElementHandle::new(50);
        let tree2 = engine.get_assembly_tree(non_substrate).expect("tree failed");
        assert!(tree2.step_count() > 0, "non-substrate elements require reduction");

        // Verify Theorem 5.3: characterization
        let t53 = engine.verify_theorem_5_3(non_substrate).expect("T5.3 failed");
        assert!(t53, "Theorem 5.3 should hold: AI equals reduction depth");

        // Verify Theorem 5.4: properties
        let t54 = engine.verify_theorem_5_4(non_substrate).expect("T5.4 failed");
        assert!(t54, "Theorem 5.4 should hold: index properties verified");
    }

    #[test]
    fn engine_creates_concrete_strict_monoidal_category() {
        let engine = CrptEngine::new(EngineConfig::default());

        // Create concrete monoidal category with substrate_add as tensor
        let category = engine.create_concrete_strict_monoidal_category();

        // Create some semantic objects
        let x = engine.create_semantic_object(ElementHandle::new(1));
        let y = engine.create_semantic_object(ElementHandle::new(2));
        let z = engine.create_semantic_object(ElementHandle::new(3));

        // Verify associativity with concrete tensor
        let assoc_result = engine.verify_strict_associativity(&category, x, y, z)
            .expect("associativity check failed");
        assert!(assoc_result, "Concrete monoidal category must satisfy associativity");

        // Verify unit laws with concrete tensor
        let unit_result = engine.verify_strict_unit_laws(&category, x)
            .expect("unit laws check failed");
        assert!(unit_result, "Concrete monoidal category must satisfy unit laws");
    }

    #[test]
    fn engine_verifies_hf_set_theorems() {
        let engine = CrptEngine::new(EngineConfig::default());

        // Create HF sets
        let s1 = engine.create_hf_set(ElementHandle::new(25));
        let s2 = engine.create_hf_set(ElementHandle::new(25));
        let _s3 = engine.create_hf_set(ElementHandle::new(50));

        // Test Theorem 2A.3: Faithfulness
        let faithful = engine.verify_theorem_2a3(s1, s2).expect("2A.3 failed");
        assert!(faithful, "Theorem 2A.3: encoding should be faithful");

        // Test HF operations
        let union = engine.hf_union(ElementHandle::new(3), ElementHandle::new(7))
            .expect("union failed");
        assert_eq!(union.value(), 7, "union of 3 and 7 should be 7");

        let inter = engine.hf_intersection(ElementHandle::new(3), ElementHandle::new(7))
            .expect("intersection failed");
        assert_eq!(inter.value(), 3, "intersection of 3 and 7 should be 3");

        let comp = engine.hf_complement(ElementHandle::new(3))
            .expect("complement failed");
        assert_eq!(comp.value(), 6, "complement of 3 should be 6");

        // Test Theorem 2A.4: Operations closed
        let closed = engine.verify_theorem_2a4(ElementHandle::new(20), ElementHandle::new(30))
            .expect("2A.4 failed");
        assert!(closed, "Theorem 2A.4: set operations should be closed");

        // Test Theorem 2A.5: Internal HF model
        let model = engine.verify_theorem_2a5(ElementHandle::new(25), ElementHandle::new(50))
            .expect("2A.5 failed");
        assert!(model, "Theorem 2A.5: internal HF model should satisfy axioms");
    }
}
