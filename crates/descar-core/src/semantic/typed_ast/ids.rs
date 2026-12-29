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
    /// ID reserved for the built-in `i8` type.
    pub const BUILTIN_I8: Self = Self(2);
    /// ID reserved for the built-in `i16` type.
    pub const BUILTIN_I16: Self = Self(3);
    /// ID reserved for the built-in `i32` type.
    pub const BUILTIN_I32: Self = Self(4);
    /// ID reserved for the built-in `i64` type.
    pub const BUILTIN_I64: Self = Self(5);
    /// ID reserved for the built-in `u8` type.
    pub const BUILTIN_U8: Self = Self(6);
    /// ID reserved for the built-in `u16` type.
    pub const BUILTIN_U16: Self = Self(7);
    /// ID reserved for the built-in `u32` type.
    pub const BUILTIN_U32: Self = Self(8);
    /// ID reserved for the built-in `u64` type.
    pub const BUILTIN_U64: Self = Self(9);
    /// ID reserved for the built-in `f32` type.
    pub const BUILTIN_F32: Self = Self(10);
    /// ID reserved for the built-in `f64` type.
    pub const BUILTIN_F64: Self = Self(11);
    /// ID reserved for the built-in `char` type.
    pub const BUILTIN_CHAR: Self = Self(12);
    /// ID reserved for the built-in `string` type.
    pub const BUILTIN_STRING: Self = Self(13);
    /// ID reserved for the built-in `bool` type.
    pub const BUILTIN_BOOL: Self = Self(14);
    /// ID reserved for the built-in `void` type.
    pub const BUILTIN_VOID: Self = Self(15);
    /// ID reserved for the built-in `nullptr` type.
    pub const BUILTIN_NULLPTR: Self = Self(16);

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
