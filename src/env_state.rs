//! Env-scoped singletons registered once by the JS bundle.
//!
//! napi exposes a single instance-data slot per env, so every env-scoped
//! registration lives in this one container instead of overwriting the slot.

use napi::{Env, Error, Result, bindgen_prelude::FinalizeContext};
use napi_helpers::anything::Anything;

use crate::events::base::ListenerOps;

/// State owned by the napi env: each entry is registered once by the JS
/// bundle and lives as long as the env.
#[derive(Default)]
pub(crate) struct EnvState {
    pub(crate) pump_app_loop: Option<Anything>,
    pub(crate) listener_ops: Option<ListenerOps>,
}

/// Run `f` with the env's state, initializing the container on first use.
pub(crate) fn with_env_state<R>(
    env: &Env,
    f: impl FnOnce(&mut EnvState) -> Result<R>,
) -> Result<R> {
    if env.get_instance_data::<EnvState>()?.is_none() {
        // The finalizer runs during env cleanup, while the env is still
        // usable, so releasing the stored napi references there is safe.
        env.set_instance_data(
            EnvState::default(),
            (),
            |ctx: FinalizeContext<EnvState, ()>| drop(ctx.value),
        )?;
    }
    let state = env
        .get_instance_data::<EnvState>()?
        .ok_or_else(|| Error::from_reason("env state is not initialized"))?;
    f(state)
}
