# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html): while the
major version is 0, a breaking change bumps the minor version. An entry a
caller must act on is prefixed **Breaking.**

A change to what any request resolves to is a minor version of its own,
recorded even when no signature of the public API changes, since what
ferrata resolves is part of its contract. Its entry states how the answers
over each Alpine release measured change: how many names resolve otherwise,
and in what way.

## [Unreleased]

### Changed

- **Breaking.** `Dialect::V3_0` follows apk-tools 3.0.10, which Alpine
  v3.25 ships, in place of 3.0.9: `Dialect::measured_against` names 3.0.10,
  and a release shipping 3.0.9 is answered by 3.0.10's rules, its
  `Selection::is_measured` false. A name provided at no version answers an
  entry stating no version, or one whose operator admits every ordering,
  and no other: not one admitting earlier versions, in a dependency, a
  request, a condition or a `!` entry. `Dependency::admits_no_version` and
  `Record::answers` say so, as every resolution does. A provider of a name
  that a package carrying the name forbids is passed over for it, and so
  is a candidate of a name the request names that a candidate of a name
  packages require forbids, as 3.0.10 passes them over.

- The preliminary choices, the choices apk makes for names it has yet to
  decide so that they steer the decisions it makes first, are held to a
  budget of work quadratic in the records. Where they spend it before
  they settle, none steers, as where they do not settle; apk still follows
  them there, and the `resolve` module's documentation lists the
  difference. Crafted records could drive the choices to time growing as
  the cube of the records or faster, about a minute for one index of
  4,802 records; with the budget, under half a second. No request
  measured comes within a tenth of the budget, and no answer changes:
  over Alpine v3.24 and v3.23, every name alone; over Alpine v3.24, 2,000
  layered pairs, 2,000 whose root is installed from v3.23, 2,000 such
  pairs whose request also upgrades the first name, and 2,000 sets of
  eight names; over postmarketOS v26.06 with Alpine v3.24, every name
  alone; and over 1,000,000 generated repositories and requests.

### Fixed

- The install order, of a resolution and of `resolve::order`, no longer
  takes time growing as the cube of the records, or faster, over indexes
  whose `install_if` conditions name many names or wait on names many
  packages provide. Every order is the same as before.

## [0.1.0] - 2026-11-13

The first release, following apk-tools 3.0 (`Dialect::V3_0`), measured
against apk-tools 3.0.9, which Alpine v3.23, v3.24 and edge ship.

### Added

- `Dialect`, the apk series whose rules answer a question, and
  `Dialect::for_release`, which finds the one a release's `apk-tools`
  follows and says whether its rules were measured against that release.
- `version`: apk's version grammar and ordering, and the versions a package
  record may hold outside it, read and ordered as apk reads them.
- `dependency`: dependency entries as packages, worlds and requests state
  them, and which versions an entry admits.
- `record` and `index`: package records read from `APKINDEX` text and from
  an installed database, as bytes, each with the text it was read from.
- `resolve`: the packages `apk add` installs for a request, into an empty
  root or over the packages a root holds, with `install_if`, `!` entries and
  provider priorities; the changes it makes to the root, in the order it
  makes them, each naming the repository of the package it installs; and
  why each package is in a resolution, dropped from the root, or why a
  request is refused.

### Agreement with apk

Measured against apk.static 3.0.9 over Alpine v3.24 (`main` and `community`):

- Every name requested alone: 28,660 of 28,661 in apk's exact sequence; the
  other installs apk's packages in another order. Over Alpine v3.23, 27,574
  of 27,577: one in another order, and two with another set of packages.
- 2,000 layered pairs, a name installed into an empty root and another
  requested over it: 2,000 as apk answers them.
- 2,000 layered pairs whose root is installed from Alpine v3.23: 1,999 as
  apk answers them, and one apk refuses where ferrata answers. 2,000 such
  pairs whose request also upgrades the first name: 1,995, 4 in another
  order, and one apk refuses where ferrata answers.
- 15,000 generated repositories and requests: 306 answered otherwise, 2.0%.

The documentation of the `resolve` module lists the 28 cases known to differ
from apk.

[0.1.0]: https://github.com/gregordinary/ferrata/releases/tag/v0.1.0
