//! CRPT Engine binary entry point.

use crpt_engine::{CrptEngine, EngineConfig, StorageConfig};

fn main() {
    let storage_config = StorageConfig::new(256, 512, 128);
    let config = EngineConfig::new(storage_config, 16).with_logging(true);

    let engine = CrptEngine::new(config);

    match engine.validate() {
        Ok(valid) => {
            if valid {
                println!("✓ CRPT Engine initialized successfully");
                println!("✓ Storage: {} elements, {} morphisms",
                    engine.storage().element_count(),
                    engine.storage().morphism_count()
                );
            } else {
                eprintln!("✗ CRPT Engine validation failed");
            }
        }
        Err(err) => {
            eprintln!("✗ CRPT Engine error: {}", err);
        }
    }
}
