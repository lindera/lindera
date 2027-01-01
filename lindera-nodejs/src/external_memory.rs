//! Telling V8 about the memory of a dictionary loaded from bytes (#1748).
//!
//! V8 sees only the small object of a class of this binding. It collects one
//! that the program let go of in time when it knows of the memory behind it.

use std::rc::Rc;

use napi::Env;

/// The memory of one dictionary, which V8 was told of.
///
/// Every object that keeps the dictionary has a clone of this, as it has one
/// of the dictionary, and gives it back with [`Self::release`] when it lets
/// go of the dictionary: the memory is free once the last of them did. The
/// objects are all of the environment that loaded the dictionary, as an
/// object of a class cannot go to another one.
///
/// The default is that of a dictionary whose files are mapped into memory or
/// embedded, which V8 is not told of.
///
/// A task of a batch method keeps the dictionary too, without a clone of
/// this. When the program lets go of every object while one runs, V8 is told
/// so a little before the memory is free.
#[derive(Clone, Default)]
pub struct ExternalMemory(Option<Rc<i64>>);

impl ExternalMemory {
    /// Tells V8 of the memory of a dictionary that was loaded.
    ///
    /// # Arguments
    ///
    /// * `env` - The environment of the current call.
    /// * `bytes` - The size of the memory.
    ///
    /// # Returns
    ///
    /// What the object of the dictionary has to keep.
    pub fn new(env: Env, bytes: i64) -> napi::Result<Self> {
        env.adjust_external_memory(bytes)?;
        Ok(Self(Some(Rc::new(bytes))))
    }

    /// Tells V8 that the memory is free, if no other object keeps it.
    ///
    /// # Arguments
    ///
    /// * `env` - The environment of the current call, or of the object that
    ///   is being collected.
    ///
    /// # Returns
    ///
    /// `Ok(())`, or the error of Node-API.
    pub fn release(self, env: Env) -> napi::Result<()> {
        if let Some(bytes) = self.0.and_then(Rc::into_inner) {
            env.adjust_external_memory(-bytes)?;
        }
        Ok(())
    }
}
