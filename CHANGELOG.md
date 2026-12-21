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
and in what way. Its generated repositories and requests are the cases the
`scenario` tool's differential fuzzer makes: of 15,000, seeds 0 to 9,999
and 20,000 to 24,999, how many apk-tools answers otherwise; of 1,000,000,
seeds 0 to 999,999, how many answers the change moves, and how many of
those to apk's answer or away from it.

## [0.2.0] - 2026-12-21

Following apk-tools 3.0 (`Dialect::V3_0`), measured against apk-tools
3.0.13, which Alpine v3.23, v3.24, v3.25 and edge ship.

### Changed

- **Breaking.** `Dialect::V3_0` follows apk-tools 3.0.13, which Alpine
  v3.23, v3.24, v3.25 and edge ship, in place of 3.0.9:
  `Dialect::measured_against` names 3.0.13, and a release shipping 3.0.9,
  3.0.10 or 3.0.11 is answered by 3.0.13's rules, its
  `Selection::is_measured` false. The rules this entry and the next
  describe changed in apk-tools 3.0.10. 3.0.11 and 3.0.13 answer every
  request measured as 3.0.10 does, but for how 3.0.13 reads an index,
  which the two entries after the next describe: every recorded scenario,
  15,000 generated repositories and requests, and over Alpine v3.25,
  every name alone and 6,000 layered pairs, 4,000 of them over a root
  installed from v3.24; the entries below give their measurements against
  3.0.10. A name provided at no version answers an
  entry stating no version, or one whose operator admits every ordering,
  and no other: not one admitting earlier versions, in a dependency, a
  request, a condition or a `!` entry. `Dependency::admits_no_version` and
  `Record::answers` say so, as every resolution does. A provider of a name
  that a package carrying the name forbids is passed over for it; so is a
  package carrying a name that a package chosen to be installed for its
  condition forbids while providing the name; and so is a candidate of a
  name the request names that a candidate of a name packages require
  forbids, whether or not that name is decided yet, as 3.0.10 passes them
  over.
- **Breaking.** A decision passes over a candidate with a fault of its
  own, as apk-tools 3.0.10 does: a dependency no package installed or
  still open admits, or a `!` entry leaving a name required from outside
  the name's candidates nothing apk would choose to answer it. It does so
  where a requirement from outside the name's candidates ties the fault to
  the name, requested names included, and where a candidate apk would
  choose is left, and for that name alone. 3.0.9 passed over only a
  candidate whose dependency nothing could meet, beside one depending on a
  package up the chain of requirements that brought the name, and never
  for a name the request names. A new variant, `Exclusion::Forbids`,
  explains a candidate passed over for its `!` entry, with the package
  installed it forbids, where one is; `Exclusion::Unmeetable` explains one
  passed over for its dependency. With the change above, no answer over Alpine
  measured changes: over Alpine v3.24 and v3.23, every name alone; over
  Alpine v3.24, 2,000 layered pairs, 2,000 whose root is installed from
  v3.23, and 2,000 such pairs whose request also upgrades the first name.
  Of 15,000 generated
  repositories and requests, 276 are answered otherwise than apk-tools
  3.0.10 answers them, where 0.1.0 answered 306 otherwise than 3.0.9.
- **Breaking.** A format error in an index refuses every index, as
  apk-tools 3.0.13 refuses them: it opens no database, and resolves
  nothing, where 3.0.11 stopped reading that index alone and kept the
  records before the error. `index::read` still ends at the error, and a
  caller that wants apk's answer now refuses every repository there, where
  it kept the records read. No answer over Alpine measured changes: no
  index Alpine serves holds a format error.
- `index::read` passes over a record whose name apk-tools 3.0.13 does not
  load from an index: a name that is empty, begins with a byte other than
  an ASCII letter or digit, or holds a byte other than those, `+`, `.`,
  `_` and `-`, judged up to its first NUL. It passes over such a record
  though it also lacks a version or an identity checksum, as apk does,
  where that was an error. `Records::malformed` counts the records passed
  over, as apk counts them where it warns that a repository has malformed
  packages. An installed database's records are read whatever their
  names, as apk loads an installed package whatever its name, and so is a
  record `Record::from_fields` makes. No answer over Alpine measured
  changes: every name in the indexes of Alpine v3.23, v3.24, v3.25 and
  edge is one apk loads.
- A line of 131,072 bytes or more, not counting its line feed, is a read
  error, `ReadErrorKind::LineTooLong`, in an index and in an installed
  database, as apk-tools refuses either wherever such a line falls;
  `Record::from_fields` refuses a field whose line would be one. A line up
  to a few bytes shorter is read, as it was, though apk refuses one in
  some places and not others, which the `index` module's documentation
  sets out. No answer over Alpine measured changes: the longest line in
  the indexes of Alpine v3.23, v3.24, v3.25 and edge holds 81,752 bytes.
- A line of fewer than two bytes, whatever its byte, is a blank line, in
  an index and in an installed database, as apk-tools reads one: it
  separates records, ending a record that has a name, and the fields
  before a record's `P:` carry over it. It was an error, a line that is
  not a field. A carriage return alone is such a line, the blank line of
  an index whose lines end in a carriage return and a line feed. No answer
  over Alpine measured changes: no index of Alpine v3.23, v3.24, v3.25 or
  edge holds a line of one byte.
- **Breaking.** A record whose last line ends the text without a line
  feed is not read, from an index or an installed database, as apk-tools
  loads no such record: the reader drops it, as it drops fields no `P:`
  ends, and judges nothing about it, neither a missing version or identity
  checksum nor its name. It was read as though the line feed were there. A
  caller that writes the text it reads ends it with a line feed. A last
  line of fewer than two bytes is a blank line, and the record before it
  is read. No answer over Alpine measured changes: every index of Alpine
  v3.23, v3.24, v3.25 and edge ends with a blank line.
- A preliminary choice that the walk from the request through the
  choices reaches only through packages whose `install_if` condition
  names a name no longer steers the choice of that name: it does not
  answer the name, keep its best candidate from being chosen, or override
  its choice, as apk-tools 3.0.13 lets none do. A package's dependency,
  chosen before the name, answered it, so that the package's own
  dependency completed its condition. Over Alpine v3.25, every name
  alone, one answer changes, to apk's: `dracut-tests` installs
  `dnsmasq-dnssec` for `dnsmasq`, where it installed
  `dnsmasq-dnssec-dbus` and `networkmanager-dnsmasq`; 31 names are
  answered otherwise than apk answers them, where 32 were. Over Alpine
  v3.25, 2,000 layered pairs, 2,000 whose root is installed from v3.24,
  and 2,000 such pairs whose request also upgrades the first name, one
  answer changes, to apk's: a pair asking for `dracut-tests` over a root
  from v3.24. Of 15,000 generated repositories
  and requests, 228 are answered otherwise than apk-tools 3.0.13 answers
  them, as before; of 1,000,000, 11 answers change, 8 of them to
  apk's and none away from it.
- The walk from the request through the preliminary choices no longer
  goes on from a package whose `install_if` condition the choices complete
  to a name that condition names, which the packages completing it answer
  already; and a choice that walk reaches only through packages whose
  condition names a name the choice holds steers no name, as apk-tools
  3.0.13 lets none. A package needing a package its own condition names,
  as an OpenRC subpackage may, kept the choice of that package standing
  in every pass after the first, and a name the package provides took it.
  Over Alpine v3.25, every name alone, no answer changes. Over Alpine
  v3.25, 2,000 layered pairs, 2,000 whose root is installed from v3.24,
  and 2,000 such pairs whose request also upgrades the first name, one
  answer changes, to apk's: a pair asking for
  `perl-alien-build-plugin-download-gitlab-doc` over a root from v3.24
  holding `qqc2-desktop-style`. Over postmarketOS v26.06 and Alpine
  v3.24, every name alone, no answer changes. Of 15,000 generated
  repositories and requests, 228 are answered otherwise than apk-tools
  3.0.13 answers them, as before; of 1,000,000, 25 answers change,
  23 of them to apk's and none away from it.
- The walk for the preliminary choices takes the packages whose
  `install_if` condition names a name in the order apk-tools 3.0.13's
  table of names holds the names they provide, each package at the first
  of its names there, in place of the order of their own names. Over
  Alpine v3.25, every name alone, 31 answers change, all to apk's: the
  KDE packages needing both `dbus:org.freedesktop.Secrets` and
  `so:libKF6Wallet.so.6` install `gnome-keyring` beside `kwallet`, where
  `kwallet` answered both, and every name is then answered as apk
  answers it. Over Alpine v3.25, 2,000 layered pairs, 2,000 whose root is
  installed from v3.24, and 2,000 such pairs whose request also upgrades
  the first name, nine answers change, all to apk's. Over postmarketOS
  v26.06 and Alpine v3.24, every name alone, 27 answers change, 25 of
  them to apk's and two away from it, `plasma-mobile-meta` and
  `postmarketos-base-ui-plasma`, which the `resolve` module's
  documentation lists. Of 15,000 generated repositories and requests,
  228 are answered otherwise than apk-tools 3.0.13 answers them, as
  before; of 1,000,000, 24 answers change, 8 of them to apk's and 4
  away from it.
- A preliminary choice that the walk from the request through the choices
  reaches only through a name itself no longer overrides that name's
  choice, or answers the name or keeps its best candidate from fitting, as
  apk-tools 3.0.13 lets none, unless the name has candidates apk would
  choose and none of them fits beside the choices: such a choice would
  steer the name only because the name's own choice leads to it. A package
  chosen for a name and needing another, which then took the same package,
  kept the first name's choice standing in every pass after the first. A
  candidate fits in such a choice's place only where each dependency it
  does not answer itself admits the choice made for the name it names.
  Over Alpine v3.25, every name alone, no answer changes. Over Alpine
  v3.25, 2,000 layered pairs, 2,000 whose root is installed from v3.24,
  and 2,000 such pairs whose request also upgrades the first name, no
  answer changes. Over postmarketOS v26.06 and Alpine v3.24, every name
  alone, no answer changes. Of 15,000 generated repositories and requests,
  223 are answered otherwise than apk-tools 3.0.13 answers them, where 228
  were; of 1,000,000, 759 answers change, 703 of them to apk's and 46
  away from it. A choice a conflict reached through its condition forbids
  is kept, as apk keeps it, which the `resolve` module's documentation
  listed as a difference. Where the name's best candidate cannot stand
  beside the choice, made the time before, of a name the walk reaches the
  name through, apk lets the choice answer the name still, and the
  documentation lists that difference.
- A package's own name that an `install_if` condition names, whatever the
  condition, takes its place in the decision order where the walk from
  the request first reaches the package, as apk-tools 3.0.13 places it.
  Such a name, reached first through a name its package provides, as a
  library's soname, was decided before names apk decides first. Over
  Alpine v3.25, every name alone, no answer changes; two refusals apk
  shares, `pandoc-cli-pdf-extra` and `texlive-most`, are explained from
  another decision. Over Alpine v3.25, 2,000 layered pairs, 2,000 whose
  root is installed from v3.24, and 2,000 such pairs whose request also
  upgrades the first name, one answer changes, to apk's: a pair upgrading
  `gnome-apps-core` over a root from v3.24 upgrades `gst-plugins-bad` and
  `x265-libs`, where it was refused, and every pair is then answered as
  apk answers it. Over postmarketOS v26.06 and Alpine v3.24, every name
  alone, no answer changes. Of 15,000 generated repositories and requests,
  223 are answered otherwise than apk-tools 3.0.13 answers them, as
  before; of 1,000,000, 27 answers change, 14 of them to apk's and 12
  away from it.
- A name the request or the world names takes its preliminary choice only
  where apk would choose it, so one provided only at no version without a
  priority is refused, as apk refuses it, though its one provider is the
  choice. It was measured with the second entry, whose measurements
  count both: no answer over Alpine measured changes.
- The preliminary choices, the choices apk makes for names it has yet to
  decide so that they steer the decisions it makes first, are held to a
  budget of work quadratic in the records. Where they spend it before
  they settle, none steers, as where they do not settle; apk still follows
  them there, and the `resolve` module's documentation lists the
  difference. Crafted records could drive the choices to time growing as
  the cube of the records or faster, 24 seconds for one index of 4,802
  records; with the budget, a fifth of a second. No request
  measured comes within a tenth of the budget, and no answer changes:
  over Alpine v3.24 and v3.23, every name alone; over Alpine v3.24, 2,000
  layered pairs, 2,000 whose root is installed from v3.23, 2,000 such
  pairs whose request also upgrades the first name, and 2,000 sets of
  eight names; over postmarketOS v26.06 with Alpine v3.24, every name
  alone; and over 1,000,000 generated repositories and requests.
- The changes a resolution makes to an installed set come in apk's order
  in more cases. Of the removals left for last, the packages one frees
  follow it in the order it states them, depth first, as any removal's
  do, where they came the one the installed database lists last first;
  and those waiting on one go by the name they need it through, its own
  name first and then those it provides in the order it states them,
  before the order of apk's table of names. A package the resolution
  displaces, held back for the walk that places its successor, no longer
  follows a removal that frees it before that walk. A package replaced no
  longer holds up a removal its `install_if` condition names. Where a
  package's dependencies name another twice by its own name, the last
  says where it is needed. Over Alpine v3.24, of 2,000 layered pairs whose
  root is installed from v3.23 and whose request also upgrades the first
  name, 3 come in apk's order that came in another, and 1,998 now agree
  with apk-tools 3.0.10. No other answer measured changes: over Alpine
  v3.24 and v3.23, every name alone; over Alpine v3.24, 2,000 layered
  pairs and 2,000 whose root is installed from v3.23; and over 15,000
  generated repositories and requests.
- An `install_if` condition no longer holds up the removal of a package
  it names, nor is that package removed after it as one freed: before
  any package is removed, the removed packages whose condition names it
  by its own name are removed first, where they can go then. A condition
  naming a name a package provides orders nothing. A removal pulls the
  removals needing it through a name it provides at no version only where
  it waits on nothing else, and a package so pulled is removed whatever
  holds it, after every removal still waiting on it, each pulled in the
  same way, those naming it by its own name first. Over Alpine v3.24, of
  2,000 layered pairs whose root is installed from v3.23 and whose
  request also upgrades the first name, 1 more comes in apk's order that
  came in another, and 1,999 now agree with apk-tools 3.0.10. No other
  answer measured changes: over Alpine v3.24 and v3.23, every name alone;
  over Alpine v3.24, 2,000 layered pairs and 2,000 whose root is
  installed from v3.23; and over 15,000 generated repositories and
  requests.
- Where several packages installed answer one dependency, the install
  order follows one the walk has already placed or is walking, and so has
  nothing more to walk there, where it followed the one apk installed
  first. Over Alpine v3.24, every name alone now comes in apk-tools
  3.0.10's exact sequence, where `lua-lapis-eswidget` came in another
  order; over Alpine v3.23, 27,575 names of 27,577 alone come in that
  sequence, where 27,574 did. No other answer measured changes: over
  Alpine v3.24, 2,000 layered pairs, 2,000 whose root is installed from
  v3.23, and 2,000 such pairs whose request also upgrades the first name.
  Of 15,000 generated repositories and requests, 267 are answered
  otherwise than apk-tools 3.0.10 answers them, where 276 were.
- A package whose `install_if` condition a placement completes is no
  longer walked there where a `!` entry of the condition names a package
  the request's dependencies lead to, though the walk has not reached it
  yet. No answer measured changes: over Alpine v3.24 and v3.23, every name
  alone; over Alpine v3.24, 2,000 layered pairs, 2,000 whose root is
  installed from v3.23, and 2,000 such pairs whose request also upgrades
  the first name; and over 15,000 generated repositories and requests.
- A name the request or the world names is no longer decided after a name
  one of its candidates carries, where neither the request nor the world
  names that name and it has more than one candidate: apk decides the
  requested name first. No answer over Alpine measured changes: over
  Alpine v3.24 and v3.23, every name alone; over Alpine v3.24, 2,000
  layered pairs, 2,000 whose root is installed from v3.23, and 2,000 such
  pairs whose request also upgrades the first name. Of 15,000 generated
  repositories and requests, 266 are answered otherwise than apk-tools
  3.0.10 answers them, where 267 were.
- A package whose `install_if` condition holds is no longer installed at
  once where a requirement on its own name is pending, another candidate
  for the name is one apk would choose, and the request or the world
  names the name or apk's preliminary choice for it is another package:
  the name is decided first, and the package is installed only where
  nothing else is chosen for it, as apk does. No answer over Alpine
  measured changes: over Alpine v3.24 and v3.23, every name alone; over
  Alpine v3.24, 2,000 layered pairs, 2,000 whose root is installed from
  v3.23, and 2,000 such pairs whose request also upgrades the first
  name. Of 15,000 generated repositories and requests, 243 are answered
  otherwise than apk-tools 3.0.10 answers them, where 266 were.
- A package installed for its `install_if` condition no longer answers a
  name it provides at no version where packages only provide that name,
  none of them with a priority, the name is required already, no
  requirement on the package's own name is pending, and the request or
  the world names the name or the package completing the condition was
  installed for a name they do not name, as apk refuses the name there.
  No answer over Alpine measured changes: over Alpine v3.24 and v3.23,
  every name alone; over Alpine v3.24, 2,000 layered pairs, 2,000 whose
  root is installed from v3.23, and 2,000 such pairs whose request also
  upgrades the first name. Of 15,000 generated repositories and
  requests, 229 are answered otherwise than apk-tools 3.0.10 answers
  them, where 243 were.
- A package whose `install_if` condition holds is no longer installed for
  a name of its own that something the request leads to requires only
  later, where another candidate for the name ranks above it: the name
  is decided among its candidates, as apk decides it. No answer over
  Alpine measured changes: over Alpine v3.24 and v3.23, every name
  alone; over Alpine v3.24, 2,000 layered pairs, 2,000 whose root is
  installed from v3.23, and 2,000 such pairs whose request also upgrades
  the first name. Of 15,000 generated repositories and requests, 228 are
  answered otherwise than apk-tools 3.0.10 answers them, where 229 were.

### Fixed

- The install order, of a resolution and of `resolve::order`, no longer
  takes time growing as the cube of the records, or faster, over indexes
  whose `install_if` conditions name many names or wait on names many
  packages provide. Every order is the same as before.
- A resolution no longer takes memory growing as the cube of the records
  over indexes whose packages provide and depend on many of the same
  names. The walks that order the preliminary choices and number the
  decisions keep their place among each name's candidates' dependencies
  rather than listing them: one index of 800 records and 1,280,800 entries
  took 12.2 GB, and takes 0.3 GB. Every answer is the same as before.

### Agreement with apk

Measured against apk.static 3.0.13 over Alpine v3.25 (`main` and `community`):

- Every name requested alone: 28,639 of 28,639 in apk's exact sequence.
- 2,000 layered pairs, a name installed into an empty root and another
  requested over it: 2,000 as apk answers them.
- 2,000 layered pairs whose root is installed from Alpine v3.24: 2,000 as
  apk answers them. 2,000 such pairs whose request also upgrades the first
  name: 2,000 as apk answers them.
- 15,000 generated repositories and requests: 223 answered otherwise, 1.5%.

The documentation of the `resolve` module lists the 33 cases known to differ
from apk.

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

[0.2.0]: https://github.com/gregordinary/ferrata/releases/tag/v0.2.0
[0.1.0]: https://github.com/gregordinary/ferrata/releases/tag/v0.1.0
