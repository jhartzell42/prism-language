# The seed cannot build today's source

*Written by Claude, 29 December 2026; subject to change.*

- `bootstrap/bootstrap.sh --from-seed` fails on this branch: the seed (ffd3d26f, 12
  November) does not parse `prismc/` or `library/` as they are written now.
- **A ladder of older commits works.** Each compiler compiles the next commit's
  `prismc/`, and the crate it writes is built against the runtime of the commit the
  compiler itself came from:

| Rung | Compiled by | Library given with `--prelude` | Edit to the Rust it writes |
| --- | --- | --- | --- |
| 939f598e | the seed | its own | none |
| 833c4763 | 939f598e | 939f598e's | `check/env/decls/mod.rs`: `.into()` on the `TlAssoc` that `subst_row_param_f` puts in `tail_p` |
| c5fc1cd4 | 833c4763 | 833c4763's without `mod Documents` | `lower/node_/static_/mod.rs`: `let w_oa = w_oa.clone();` as the first line of the closure rustc calls `FnOnce` |
| c231efb6 | c5fc1cd4 | its own without `mod Documents` | none |

- Both edits get round bugs of the older compilers (rustc E0308 and E0525). They touch
  throwaway Rust only, never the repository's source.
- About an hour and a half on two cores. A new seed (`bootstrap.sh --update`, from a fixed
  point) removes the need for any of it.
