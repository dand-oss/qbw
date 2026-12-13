//! A C ABI over [`qbw`], for callers in other languages, .NET first.
//!
//! A caller opens a company file, asks for datasets by name and gets each one
//! back as UTF-8 JSON. Anything that cannot be read in full is an error, never
//! a dataset with rows missing. The C# declarations are generated from
//! [`abi`] by csbindgen into `dotnet/Qbw/NativeMethods.g.cs`.

pub mod abi;
pub mod datasets;
