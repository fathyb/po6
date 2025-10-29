#![no_std]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "build")]
mod build;
mod shim;

#[cfg(feature = "build")]
pub use build::build;
