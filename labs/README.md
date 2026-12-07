# Split Phase: choose a scope, then format it

Run `sh labs/check.sh` from the repository root with Python 3, Rust 1.58
or newer, and POSIX shell tools.

The toy contract says a scheduled scope takes priority over a task scope,
then the running scope, then an absent result. Zero is a valid scope.
The first phase resolves identity; the second renders that identity.
The reference runs in the reverse direction, applying each override to the
display name. Test both a mapping where displays are distinct and one
where two identities render alike. In the latter model, checking the
name alone can hide a wrong selection, so a separate assertion checks
the zero-identity case.

Each language checks 54 combinations against the reference. A deliberate
running-scope-only mutation disagrees in 24. This is an offline teaching
model, not an implementation of any debugger or simulator.
