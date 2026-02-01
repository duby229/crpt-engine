//! API utilities for CRPT Engine.
//!
//! Context and result types for API operations.

use crate::error::CrptError;
use crate::logging::{Logger, LogLevel, default_log_sink};

/// API context for operations.
pub struct ApiContext {
    logger: Logger,
    operation_depth: usize,
    max_operation_depth: usize,
}

impl ApiContext {
    /// Create new API context with logger and depth limits.
    pub fn new(max_operation_depth: usize) -> Self {
        ApiContext {
            logger: Logger::new(default_log_sink, LogLevel::Info),
            operation_depth: 0,
            max_operation_depth,
        }
    }

    /// Create API context with custom logger.
    pub fn with_logger(logger: Logger, max_operation_depth: usize) -> Self {
        ApiContext {
            logger,
            operation_depth: 0,
            max_operation_depth,
        }
    }

    pub fn logger(&self) -> &Logger {
        &self.logger
    }

    pub fn increase_depth(&mut self) -> Result<(), CrptError> {
        if self.operation_depth >= self.max_operation_depth {
            return Err(CrptError::new(
                crate::error::ErrorKind::LogicError,
                crate::error::ErrorContext::new(
                    "increase_depth",
                    "api_utils",
                    "operation depth exceeded",
                ),
            ));
        }
        self.operation_depth += 1;
        Ok(())
    }

    pub fn decrease_depth(&mut self) {
        if self.operation_depth > 0 {
            self.operation_depth -= 1;
        }
    }

    pub fn current_depth(&self) -> usize {
        self.operation_depth
    }

    /// Verify that depth is available without modifying it.
    pub fn verify_depth_available(&self) -> Result<(), CrptError> {
        if self.operation_depth >= self.max_operation_depth {
            return Err(CrptError::new(
                crate::error::ErrorKind::LogicError,
                crate::error::ErrorContext::new(
                    "verify_depth_available",
                    "api_utils",
                    "operation depth would exceed limit",
                ),
            ));
        }
        Ok(())
    }
}

/// Result type for API operations.
pub type ApiResult<T> = Result<T, CrptError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_context_creation() {
        let ctx = ApiContext::new(10);
        assert_eq!(ctx.current_depth(), 0);
    }

    #[test]
    fn api_context_depth_tracking() {
        let mut ctx = ApiContext::new(5);

        ctx.increase_depth().expect("increase 1 failed");
        assert_eq!(ctx.current_depth(), 1);

        ctx.increase_depth().expect("increase 2 failed");
        assert_eq!(ctx.current_depth(), 2);

        ctx.decrease_depth();
        assert_eq!(ctx.current_depth(), 1);
    }

    #[test]
    fn api_context_depth_limit() {
        let mut ctx = ApiContext::new(2);

        ctx.increase_depth().expect("increase 1 failed");
        ctx.increase_depth().expect("increase 2 failed");

        let result = ctx.increase_depth();
        assert!(result.is_err());
    }
}
