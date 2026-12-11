# Contributing

## Principles

Rusticlone stays out of the way of someone taking their first desktop or server backup: easy to configure, easy to use and forget. Rustic profiles hold most of the configuration.

## Code

- The fewest lines that stay idiomatic and readable.
- Nothing is kept in sync by hand: a setting, a state table, a dependency and a message for users are each declared once, and generated files come from them.
- One type per concept. A field that mirrors another is derived instead.

## Tests

- Decide in plain functions. The edges only act.
- Assert exact values. Snapshot text.
- Wait with a timeout. Share no global.

## Pull requests

- The description is one or two sentences: the problem and the change.
- A change comes with a test that fails on `main` and passes with it. A refactor passes the tests unchanged.
