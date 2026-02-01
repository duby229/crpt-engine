//! Morphism codes for Categorical Projection.
//!
//! Morphisms are reified as codes (elements of 𝒰) in Categorical Projection.
//! Enables higher categorical structure and exponential objects.

use crate::error::{CrptError, ErrorKind, ErrorContext};
use crate::storage::ElementHandle;

/// Morphism code: representation of morphism as element.
#[derive(Debug, Clone, Copy)]
pub struct MorphismCode {
    code_handle: ElementHandle,
    source_object: ElementHandle,
    target_object: ElementHandle,
}

impl MorphismCode {
    pub fn new(
        code_handle: ElementHandle,
        source_object: ElementHandle,
        target_object: ElementHandle,
    ) -> Self {
        MorphismCode {
            code_handle,
            source_object,
            target_object,
        }
    }

    pub fn code_handle(&self) -> ElementHandle {
        self.code_handle
    }

    pub fn source_object(&self) -> ElementHandle {
        self.source_object
    }

    pub fn target_object(&self) -> ElementHandle {
        self.target_object
    }
}

/// Function pointer type for morphism coding.
pub type MorphismCodeFn = fn(ElementHandle, ElementHandle) -> Result<MorphismCode, CrptError>;

/// Morphism codec for encoding/decoding.
pub struct MorphismCodec {
    encode_fn: MorphismCodeFn,
    decode_fn: fn(MorphismCode) -> Result<(ElementHandle, ElementHandle), CrptError>,
}

impl MorphismCodec {
    /// Create new morphism codec with function pointer handlers.
    pub fn new(
        encode_fn: MorphismCodeFn,
        decode_fn: fn(MorphismCode) -> Result<(ElementHandle, ElementHandle), CrptError>,
    ) -> Self {
        MorphismCodec { encode_fn, decode_fn }
    }

    /// Encode morphism from source to target as code.
    pub fn encode(&self, source: ElementHandle, target: ElementHandle) -> Result<MorphismCode, CrptError> {
        (self.encode_fn)(source, target)
    }

    /// Decode morphism code back to source and target.
    pub fn decode(&self, code: MorphismCode) -> Result<(ElementHandle, ElementHandle), CrptError> {
        (self.decode_fn)(code)
    }
}

/// Default morphism codec (unimplemented).
pub fn default_encode_morphism(
    _source: ElementHandle,
    _target: ElementHandle,
) -> Result<MorphismCode, CrptError> {
    Err(CrptError::new(
        ErrorKind::InvariantViolation,
        ErrorContext::new(
            "encode_morphism",
            "morphism_codes",
            "morphism encoding not implemented",
        ),
    ))
}

pub fn default_decode_morphism(_code: MorphismCode) -> Result<(ElementHandle, ElementHandle), CrptError> {
    Err(CrptError::new(
        ErrorKind::InvariantViolation,
        ErrorContext::new(
            "decode_morphism",
            "morphism_codes",
            "morphism decoding not implemented",
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn morphism_code_creation() {
        let code = MorphismCode::new(
            ElementHandle::new(0),
            ElementHandle::new(1),
            ElementHandle::new(2),
        );
        assert_eq!(code.source_object(), ElementHandle::new(1));
        assert_eq!(code.target_object(), ElementHandle::new(2));
    }

    #[test]
    fn morphism_codec_creation() {
        let codec = MorphismCodec::new(default_encode_morphism, default_decode_morphism);
        let result = codec.encode(ElementHandle::new(0), ElementHandle::new(1));
        assert!(result.is_err());
    }
}
