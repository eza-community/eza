// SPDX-FileCopyrightText: 2026 Maxime Boucher
// SPDX-License-Identifier: EUPL-1.2
//! Drops privileges that eza never needs, using Landlock on Linux.

use landlock::{
    ABI, Access, AccessFs, AccessNet, RestrictionStatus, Ruleset, RulesetAttr, RulesetError, Scope,
};
use log::{debug, warn};

/// Prevents this thread, and all threads it starts later, from modifying files
/// and executing programs. Network and Unix socket access is denied as well,
/// unless `resolve_names` is set: looking up a user or group name can go
/// through nscd, LDAP and the like.
///
/// This is best effort: kernels without Landlock, or with an older version of
/// it, apply the subset they support.
pub fn restrict(resolve_names: bool) {
    match try_restrict(resolve_names) {
        Ok(status) => debug!("Landlock: {status:?}"),
        Err(e) => warn!("Landlock: {e}"),
    }
}

fn try_restrict(resolve_names: bool) -> Result<RestrictionStatus, RulesetError> {
    let abi = ABI::V10;
    let mut access_fs = AccessFs::from_write(abi) | AccessFs::Execute;
    if resolve_names {
        access_fs.remove(AccessFs::ResolveUnix);
    }

    // No rule is added to the ruleset, so everything it handles is denied.
    let mut ruleset = Ruleset::default()
        .handle_access(access_fs)?
        .scope(Scope::Signal)?;
    if !resolve_names {
        ruleset = ruleset
            .handle_access(AccessNet::from_all(abi))?
            .scope(Scope::AbstractUnixSocket)?;
    }
    ruleset.create()?.restrict_self()
}

#[cfg(test)]
mod test {
    use super::*;
    use landlock::RulesetStatus;
    use std::fs::OpenOptions;
    use std::io::ErrorKind;

    #[test]
    fn denies_writing() {
        // Landlock applies to a thread, so leave the test runner's alone.
        std::thread::spawn(|| {
            let status = try_restrict(false).unwrap();
            if status.ruleset == RulesetStatus::NotEnforced {
                return;
            }
            assert!(OpenOptions::new().read(true).open("/dev/null").is_ok());
            let error = OpenOptions::new()
                .write(true)
                .open("/dev/null")
                .unwrap_err();
            assert_eq!(error.kind(), ErrorKind::PermissionDenied);
        })
        .join()
        .unwrap();
    }
}
