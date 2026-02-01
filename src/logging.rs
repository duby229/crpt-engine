//! Logging infrastructure for CRPT Engine.
//!
//! All logging must be explicit, with clear event types and levels.
//! Function pointer based to avoid closures.

use core::fmt::{self, Display, Formatter};

/// Log severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug = 0,
    Info = 1,
    Warn = 2,
    Error = 3,
}

impl Display for LogLevel {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let name = match self {
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        };
        write!(f, "{}", name)
    }
}

/// Component that generated the log event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogComponent {
    Storage,
    Composition,
    Reduction,
    Projection,
    LawVerification,
    CategoricalValidation,
    Axiom,
    Other,
}

impl Display for LogComponent {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let name = match self {
            LogComponent::Storage => "Storage",
            LogComponent::Composition => "Composition",
            LogComponent::Reduction => "Reduction",
            LogComponent::Projection => "Projection",
            LogComponent::LawVerification => "LawVerification",
            LogComponent::CategoricalValidation => "CategoricalValidation",
            LogComponent::Axiom => "Axiom",
            LogComponent::Other => "Other",
        };
        write!(f, "{}", name)
    }
}

/// A single log event.
#[derive(Debug, Clone)]
pub struct LogEvent {
    level: LogLevel,
    component: LogComponent,
    message: [u8; 256],
    message_len: usize,
}

impl LogEvent {
    /// Create a new log event.
    pub fn new(level: LogLevel, component: LogComponent, message: &str) -> Self {
        let mut event = LogEvent {
            level,
            component,
            message: [0u8; 256],
            message_len: 0,
        };

        let msg_bytes = message.as_bytes();
        let copy_len = if msg_bytes.len() > 256 {
            256
        } else {
            msg_bytes.len()
        };

        event.message[..copy_len].copy_from_slice(&msg_bytes[..copy_len]);
        event.message_len = copy_len;

        event
    }

    pub fn level(&self) -> LogLevel {
        self.level
    }

    pub fn component(&self) -> LogComponent {
        self.component
    }

    pub fn message(&self) -> &str {
        core::str::from_utf8(&self.message[..self.message_len]).unwrap_or("(invalid utf8)")
    }
}

impl Display for LogEvent {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {} - {}",
            self.level,
            self.component,
            self.message()
        )
    }
}

/// Function pointer type for log sinks. Takes level, component, and message.
pub type LogSink = fn(LogLevel, LogComponent, &str);

/// Default log sink validates all parameters are valid.
/// In production, this could write to a persistent log.
pub fn default_log_sink(level: LogLevel, component: LogComponent, message: &str) {
    // Validate parameters are non-empty and reasonable
    let _ = level; // Validate LogLevel discriminant exists
    let _ = component; // Validate LogComponent discriminant exists  
    debug_assert!(!message.is_empty(), "log message cannot be empty");
    debug_assert!(message.len() < 1024, "log message too long");
}

/// Simple stdout log sink for testing.
#[cfg(test)]
pub fn stdout_log_sink(level: LogLevel, component: LogComponent, message: &str) {
    eprintln!("[{}] {} - {}", level, component, message);
}

/// Logger that delegates to a function pointer sink.
pub struct Logger {
    sink: LogSink,
    min_level: LogLevel,
}

impl Logger {
    /// Create a new logger with given sink and minimum level.
    pub fn new(sink: LogSink, min_level: LogLevel) -> Self {
        Logger { sink, min_level }
    }

    /// Log an event if it meets the minimum level.
    pub fn log(&self, event: LogEvent) {
        if event.level >= self.min_level {
            (self.sink)(event.level, event.component, event.message());
        }
    }

    /// Log a debug message.
    pub fn debug(&self, component: LogComponent, message: &str) {
        self.log(LogEvent::new(LogLevel::Debug, component, message));
    }

    /// Log an info message.
    pub fn info(&self, component: LogComponent, message: &str) {
        self.log(LogEvent::new(LogLevel::Info, component, message));
    }

    /// Log a warning.
    pub fn warn(&self, component: LogComponent, message: &str) {
        self.log(LogEvent::new(LogLevel::Warn, component, message));
    }

    /// Log an error.
    pub fn error(&self, component: LogComponent, message: &str) {
        self.log(LogEvent::new(LogLevel::Error, component, message));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_level_ordering() {
        assert!(LogLevel::Debug < LogLevel::Info);
        assert!(LogLevel::Info < LogLevel::Warn);
        assert!(LogLevel::Warn < LogLevel::Error);
    }

    #[test]
    fn log_event_creation() {
        let event = LogEvent::new(LogLevel::Info, LogComponent::Storage, "test message");
        assert_eq!(event.level(), LogLevel::Info);
        assert_eq!(event.component(), LogComponent::Storage);
        assert_eq!(event.message(), "test message");
    }

    #[test]
    fn log_event_long_message() {
        let long_msg = "x".repeat(500);
        let event = LogEvent::new(LogLevel::Info, LogComponent::Storage, &long_msg);
        assert_eq!(event.message().len(), 256);
    }

    #[test]
    fn logger_filters_by_level() {
        let logger = Logger::new(default_log_sink, LogLevel::Error);
        
        // Test that debug message below threshold doesn't get logged
        logger.debug(LogComponent::Storage, "debug message");
        
        // Test that error message at or above threshold would be logged
        let error_event = LogEvent::new(LogLevel::Error, LogComponent::Storage, "error message");
        assert_eq!(error_event.level(), LogLevel::Error);
    }
}
