//! Tracing mark-and-sweep heap for future object, array, and closure values.
mod heap;
mod object;
pub use heap::{GcRef, Heap, HeapStats};
pub use object::HeapObject;
