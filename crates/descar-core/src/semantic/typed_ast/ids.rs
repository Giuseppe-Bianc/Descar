//! Stable identities used by a typed compilation unit.

/// Identity of a variable, parameter, function, built-in, or nominal type.
///
/// Values are assigned in deterministic declaration order. Reserved values are
/// available for built-ins and do not overlap IDs assigned to source bindings.
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct BindingId(u32);

impl BindingId {
    /// First value available for source declarations.
    pub const FIRST_SOURCE_ID: u32 = 1_000;

    /// ID reserved for the built-in `print` function.
    pub const BUILTIN_PRINT: Self = Self(1);

    /// Creates an ID from its stable numeric representation.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the numeric representation of this ID.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Creates a reserved identity for a built-in or compiler-provided binding.
    #[must_use]
    pub const fn reserved(value: u32) -> Self {
        Self(value)
    }
}

/// Identity of one syntax node in a compilation unit.
///
/// IDs are assigned in stable source traversal order and are meaningful only
/// within the compilation unit that contains them.
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct SyntaxNodeId(u32);

impl SyntaxNodeId {
    /// Creates an ID from its stable numeric representation.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the numeric representation of this ID.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}
