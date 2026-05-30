# Go → Rust API Mapping

Living symbol table. Filled in per component as each phase lands. Deliberate
divergences are flagged with **DIVERGE:**.

## key

| Go                                     | Rust                          | Notes |
|----------------------------------------|-------------------------------|-------|
| `key.Binding`                          | `key::Binding`                |       |
| `key.NewBinding(opts...)`              | `key::Binding::new()`         | builder |
| `key.WithKeys(...)`                    | `.with_keys(&[...])`          |       |
| `key.WithHelp(k, d)`                   | `.with_help(k, d)`            |       |
| `key.WithDisabled()`                   | `.with_disabled()`            |       |
| `key.Matches(msg, b...)`               | `key::matches(&msg, &[..])`   |       |

## cursor

_TBD in Phase 1._

## help

_TBD in Phase 2._

## spinner

_TBD in Phase 2._

## paginator

_TBD in Phase 2._

## progress

_TBD in Phase 2._

## viewport

_TBD in Phase 4._

## textinput

_TBD in Phase 3._

## textarea

_TBD in Phase 3._

## table

_TBD in Phase 5._

## list

_TBD in Phase 5._

## filepicker

_TBD in Phase 7._

## timer

_TBD in Phase 6._

## stopwatch

_TBD in Phase 6._
