//! The order a set of packages is installed in.
//!
//! The module documentation of [`resolve`](super) states the rules; this
//! one says how they are carried out.
//!
//! - **Placing.** A depth-first walk from the request entries, in name
//!   order, places each package after the packages its dependency entries
//!   lead to, taken in the order stated. A package the walk reaches while
//!   walking it is passed over there, which breaks a cycle where it closes.
//! - **Where an entry leads.** An entry leads to a package of the set that
//!   is a candidate for its name at a version it admits; a `!` entry, to one
//!   carrying or providing its name at any version. Where several do, the
//!   walk follows the first it has reached, placed or being walked, which
//!   leaves it nothing to walk there, and where it has reached none, the
//!   one given first.
//! - **Triggers.** Placing a package reaches, through each name it carries
//!   and provides in turn, each package of the repositories whose
//!   `install_if` condition that name answers an entry of, or names in a
//!   `!` entry that does not forbid it, installed or not, and from each,
//!   the names that package carries and provides. In the order apk's table
//!   holds those names ([`table`](super::table)), a package of the set
//!   answering each is walked next, before the walk goes on, where it has
//!   no condition or each entry of its condition but its `!` entries is
//!   answered by a package the walk has reached, placed or being walked,
//!   and no `!` entry by such a package or one the request's entries lead
//!   to through dependency entries, reached or not. Which package: where
//!   the package whose condition the placement answers is not in the set,
//!   the first answering the name that may be walked; where it is in the
//!   set and not reached, the first such that its condition does not name;
//!   where it is being walked or placed, none.
//! - **The rest.** Packages nothing reaches are walked after, in the order
//!   given, each after what its dependencies lead to.
//!
//! What the walk has reached only grows, so what depends on it is kept
//! rather than asked again: for each name, the packages reached that are
//! candidates for it, and for each entry of a condition, how far through
//! them it has looked and whether one answered it. An entry once answered
//! stays answered, and a `!` entry once met stays met, so each package
//! reached is looked at once for each condition entry on one of its names.
//! Whether a package provides a name a condition names depends on neither,
//! and is asked once for each pair.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;

use super::Request;
use super::universe::{NameId, PackageId, Universe};
use crate::Name;
use crate::dependency::Dependency;
use crate::record::Record;
use crate::version::Version;

/// The order of `records` as apk installs them for `request`: each record's
/// index among them, every index once. The packages whose conditions lead
/// the walk are those of `repositories`, or failing that, of the set.
pub(super) fn order<'a>(
    records: impl IntoIterator<Item = &'a Record>,
    request: &Request,
    repositories: Option<&Universe<'_>>,
) -> Vec<usize> {
    placements(records, request, repositories)
        .records
        .into_iter()
        .map(|(index, _, _)| index)
        .collect()
}

/// What [`placements`] answers.
pub(super) struct Placed {
    /// Each record's index, in the order [`order`] gives, with the place in
    /// that order of the last record placing it led to (the packages its
    /// placement triggered, and what the walk placed for them), and of the
    /// first record its walk placed (its dependencies, or itself).
    pub(super) records: Vec<(usize, usize, usize)>,
    /// Each `!` entry the walk follows, of the request or of a package it
    /// walks, in the order followed: the place of the first record placed
    /// after it, and the name it states.
    pub(super) conflicts: Vec<(usize, Name)>,
}

/// The order of `records` as [`order`] gives it, with what the walk met on
/// the way (see [`Placed`]).
pub(super) fn placements<'a>(
    records: impl IntoIterator<Item = &'a Record>,
    request: &Request,
    repositories: Option<&Universe<'_>>,
) -> Placed {
    let mut universe = Universe::default();
    let packages: Vec<PackageId> = records
        .into_iter()
        .map(|record| universe.insert(record))
        .collect();
    let mut walk = Walk {
        universe: &universe,
        repositories: repositories.unwrap_or(&universe),
        marks: vec![Mark::Unvisited; universe.package_count()],
        placed: Vec::with_capacity(universe.package_count()),
        ends: Vec::with_capacity(universe.package_count()),
        began: vec![0; universe.package_count()],
        starts: Vec::with_capacity(universe.package_count()),
        conflicts: Vec::new(),
        reached_candidates: vec![Vec::new(); universe.name_count()],
        looked: vec![Vec::new(); universe.package_count()],
        requested: requested(&universe, request),
        named: BTreeMap::new(),
        provides_named: BTreeMap::new(),
    };
    for entry in request.entries() {
        if entry.is_conflict() {
            walk.conflicts
                .push((walk.placed.len(), entry.name().clone()));
        }
        if let Some(package) = walk.leads_to(entry) {
            walk.visit(package);
        }
    }
    for &package in &packages {
        walk.visit(package);
    }

    // Each package's records, in the order given: a record that is a
    // package given before is placed with it.
    let mut records_of: Vec<Vec<usize>> = vec![Vec::new(); universe.package_count()];
    for (index, package) in packages.iter().enumerate() {
        if let Some(records) = records_of.get_mut(package.index()) {
            records.push(index);
        }
    }
    // Each package's place among the records placed, and where the records
    // its placement led to end.
    let mut first = Vec::with_capacity(walk.placed.len());
    let mut placed = Vec::with_capacity(packages.len());
    for package in &walk.placed {
        first.push(placed.len());
        if let Some(records) = records_of.get_mut(package.index()) {
            placed.append(records);
        }
    }
    let mut placements = Vec::with_capacity(placed.len());
    for (at, &end) in walk.ends.iter().enumerate() {
        let start = first.get(at).copied().unwrap_or_default();
        let stop = first
            .get(at.saturating_add(1))
            .copied()
            .unwrap_or(placed.len());
        let last = first
            .get(end.saturating_add(1))
            .copied()
            .unwrap_or(placed.len())
            .saturating_sub(1);
        let began = walk
            .starts
            .get(at)
            .and_then(|&began| first.get(began))
            .copied()
            .unwrap_or(start)
            .min(start);
        for &index in placed.get(start..stop).unwrap_or_default() {
            placements.push((index, last.max(start), began));
        }
    }
    let conflicts = core::mem::take(&mut walk.conflicts)
        .into_iter()
        .map(|(at, name)| (first.get(at).copied().unwrap_or(placed.len()), name))
        .collect();
    Placed {
        records: placements,
        conflicts,
    }
}

/// Where a package stands in the walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Unvisited,
    Walking,
    Placed,
}

/// What the walk is doing at one level.
#[derive(Debug)]
enum Frame {
    /// Following the dependency entries of `package`; `next` is the one to
    /// follow next.
    Depends { package: PackageId, next: usize },
    /// Walking the packages placing the one placed at `placed` completed,
    /// in order.
    Triggers {
        packages: Vec<PackageId>,
        next: usize,
        placed: usize,
    },
}

struct Walk<'u, 'a, 'r> {
    /// The set being ordered.
    universe: &'u Universe<'a>,
    /// Every package that may lead the walk through its condition.
    repositories: &'r Universe<'r>,
    marks: Vec<Mark>,
    placed: Vec<PackageId>,
    /// For each package placed, the place of the last package placing it
    /// led to.
    ends: Vec<usize>,
    /// For each package, how many packages were placed when its walk
    /// began.
    began: Vec<usize>,
    /// For each package placed, how many packages were placed when its
    /// walk began.
    starts: Vec<usize>,
    /// Each `!` entry followed, with how many packages were placed then,
    /// and the name it states.
    conflicts: Vec<(usize, Name)>,
    /// For each name of the set, each package the walk has reached that is
    /// a candidate for it, in the order reached, with the version it is one
    /// at.
    reached_candidates: Vec<Vec<(PackageId, Option<&'a Version>)>>,
    /// For each package of the set, what [`Walk::reached`] has found of
    /// each entry of its condition, made when first asked.
    looked: Vec<Vec<Looked>>,
    /// For each package of the set, whether the request's entries lead to
    /// it through dependency entries, by any candidate they admit.
    requested: Vec<bool>,
    /// The names each package of `repositories` names in its condition,
    /// but in its `!` entries, made when first asked.
    named: BTreeMap<PackageId, BTreeSet<&'r [u8]>>,
    /// Whether a package of the set (the second) is a candidate for a name
    /// the condition of a package of `repositories` (the first) names, but
    /// in its `!` entries, once asked.
    provides_named: BTreeMap<(PackageId, PackageId), bool>,
}

/// What the walk has found of one entry of a condition: how many of the
/// packages reached that are candidates for its name it has looked at, and
/// whether one of them answers it (for a `!` entry, is one it forbids); and
/// for a `!` entry, whether the packages the request leads to have been
/// looked through, `found` covering them too.
#[derive(Debug, Clone, Copy, Default)]
struct Looked {
    seen: usize,
    found: bool,
    judged: bool,
}

impl Walk<'_, '_, '_> {
    fn mark(&self, package: PackageId) -> Mark {
        self.marks
            .get(package.index())
            .copied()
            .unwrap_or(Mark::Placed)
    }

    fn set_mark(&mut self, package: PackageId, mark: Mark) {
        if let Some(slot) = self.marks.get_mut(package.index()) {
            *slot = mark;
        }
    }

    /// The package of the set `entry` leads the walk to, if any.
    fn leads_to(&self, entry: &Dependency) -> Option<PackageId> {
        let name = self.universe.id(entry.name())?;
        let admitting = (!entry.is_conflict()).then_some(entry);
        self.reached_candidates
            .get(name.index())
            .and_then(|reached| {
                reached.iter().find(|&&(package, version)| {
                    self.universe.admits(admitting, name, package, version)
                })
            })
            .map(|&(package, _)| package)
            .or_else(|| leads(self.universe, name, entry).next())
    }

    /// Places `root` after what its dependency entries lead to, then the
    /// packages placing it triggers, and so on for each.
    fn visit(&mut self, root: PackageId) {
        let mut stack: Vec<Frame> = Vec::new();
        self.enter(&mut stack, root);
        while let Some(top) = stack.last_mut() {
            let next = match top {
                Frame::Depends { package, next } => {
                    let (package, at) = (*package, *next);
                    *next = at.saturating_add(1);
                    match self.universe.package(package).record.depends().get(at) {
                        Some(entry) => {
                            if entry.is_conflict() {
                                self.conflicts
                                    .push((self.placed.len(), entry.name().clone()));
                            }
                            self.leads_to(entry)
                        }
                        None => {
                            stack.pop();
                            self.set_mark(package, Mark::Placed);
                            let placed = self.placed.len();
                            self.placed.push(package);
                            self.ends.push(placed);
                            let began = self.began.get(package.index()).copied().unwrap_or(placed);
                            self.starts.push(began);
                            let triggered = self.triggered(package);
                            if !triggered.is_empty() {
                                stack.push(Frame::Triggers {
                                    packages: triggered,
                                    next: 0,
                                    placed,
                                });
                            }
                            None
                        }
                    }
                }
                Frame::Triggers {
                    packages,
                    next,
                    placed,
                } => {
                    let at = *next;
                    *next = at.saturating_add(1);
                    let package = packages.get(at).copied();
                    if package.is_none() {
                        let end = self.placed.len().saturating_sub(1);
                        if let Some(slot) = self.ends.get_mut(*placed) {
                            *slot = end;
                        }
                        stack.pop();
                    }
                    package
                }
            };
            if let Some(next) = next {
                self.enter(&mut stack, next);
            }
        }
    }

    /// Starts walking `package`, unless the walk has reached it already.
    fn enter(&mut self, stack: &mut Vec<Frame>, package: PackageId) {
        if self.mark(package) == Mark::Unvisited {
            self.set_mark(package, Mark::Walking);
            let placed = self.placed.len();
            if let Some(slot) = self.began.get_mut(package.index()) {
                *slot = placed;
            }
            for &(name, version) in &self.universe.package(package).provides {
                if let Some(reached) = self.reached_candidates.get_mut(name.index()) {
                    reached.push((package, version));
                }
            }
            stack.push(Frame::Depends { package, next: 0 });
        }
    }

    /// The packages placing `package` triggers, in the order they are walked.
    fn triggered(&mut self, package: PackageId) -> Vec<PackageId> {
        let (universe, repositories) = (self.universe, self.repositories);
        let mut triggered: Vec<PackageId> = Vec::new();
        let mut taken: BTreeSet<PackageId> = BTreeSet::new();
        for &(name, version) in &universe.package(package).provides {
            let text = universe.name(name).text;
            let Some(conditions) = repositories.id(text) else {
                continue;
            };
            // Each name a package whose condition the placement answers
            // carries or provides, with where it leads.
            let mut carried: Vec<(NameId, Lead)> = Vec::new();
            for &id in &repositories.name(conditions).triggers {
                let other = repositories.package(id);
                // An entry answers the placement when it admits the package
                // placed, and a `!` entry when it does not forbid it.
                let answered = other.condition.iter().any(|(_, entry)| {
                    entry.name() == text
                        && entry.is_conflict()
                            != universe.admits(Some(entry), name, package, version)
                });
                if answered {
                    // The package itself, where the set holds it.
                    let lead = match universe.package_of(other.record) {
                        None => Lead::Any,
                        Some(itself) if self.mark(itself) == Mark::Unvisited => Lead::Unnamed(id),
                        Some(_) => Lead::Nowhere,
                    };
                    carried.extend(other.provides.iter().map(|&(carried, _)| (carried, lead)));
                }
            }
            carried.sort_by_cached_key(|(carried, _)| {
                repositories.position(repositories.name(*carried).text)
            });
            carried.dedup_by_key(|(carried, _)| *carried);
            for (in_repositories, lead) in carried {
                let Some(carried) = universe.id(repositories.name(in_repositories).text) else {
                    continue;
                };
                // The name leads to the first package of the set answering it
                // that the walk may take, as `Lead` allows
                // (`install-order/a-package-not-installed-leads-through-a-name-it-provides`,
                // `install-order/a-package-whose-condition-may-hold-leads-to-a-provider-it-does-not-name`,
                // `install-order/a-package-being-walked-leads-nowhere-through-its-names`).
                if lead == Lead::Nowhere {
                    continue;
                }
                let mut next = None;
                for &(candidate, _) in &universe.name(carried).providers {
                    if self.mark(candidate) == Mark::Unvisited
                        && (lead == Lead::Any || !self.provides_named(lead, candidate))
                        && self.reached(candidate)
                    {
                        next = Some(candidate);
                        break;
                    }
                }
                if let Some(next) = next
                    && taken.insert(next)
                {
                    triggered.push(next);
                }
            }
        }
        triggered
    }

    /// Whether `package`, of the set, is a candidate for a name the
    /// condition of the package of `repositories` `lead` holds names, but in
    /// its `!` entries.
    fn provides_named(&mut self, lead: Lead, package: PackageId) -> bool {
        let Lead::Unnamed(condition) = lead else {
            return false;
        };
        let (universe, repositories) = (self.universe, self.repositories);
        if let Some(&answer) = self.provides_named.get(&(condition, package)) {
            return answer;
        }
        let named = self.named.entry(condition).or_insert_with(|| {
            repositories
                .package(condition)
                .condition
                .iter()
                .filter(|(_, entry)| !entry.is_conflict())
                .map(|(_, entry)| entry.name().as_bytes())
                .collect()
        });
        let answer = universe
            .package(package)
            .provides
            .iter()
            .any(|&(own, _)| named.contains(universe.name(own).text));
        self.provides_named.insert((condition, package), answer);
        answer
    }

    /// Whether each entry of `package`'s condition but its `!` entries is
    /// answered by a package the walk has reached, and no `!` entry by
    /// such a package or one the request's entries lead to, reached or
    /// not, other than `package`
    /// (`install-order/a-condition-a-package-reached-forbids-is-not-walked-there`,
    /// `install-order/a-condition-forbidding-a-package-to-come-keeps-its-package-from-the-walk`,
    /// `install-order/a-condition-s-negated-entry-naming-the-package-s-own-dependency-does-not-keep-it-from-the-walk`).
    fn reached(&mut self, package: PackageId) -> bool {
        let universe = self.universe;
        let condition = &universe.package(package).condition;
        let Some(looked) = self.looked.get_mut(package.index()) else {
            return false;
        };
        if looked.len() < condition.len() {
            looked.resize(condition.len(), Looked::default());
        }
        // What has been found of each entry stays found: the packages
        // reached only grow, so only those reached since it was last asked
        // are looked at. What the request leads to does not change as the
        // walk goes, so a `!` entry looks through it once.
        let requested = &self.requested;
        let mut found = |at: usize, name: NameId, entry: &Dependency| {
            let (Some(slot), Some(reached)) = (
                looked.get_mut(at),
                self.reached_candidates.get(name.index()),
            ) else {
                return false;
            };
            if entry.is_conflict() && !slot.judged {
                slot.judged = true;
                slot.found = universe.admitted(name, Some(entry)).any(|(other, _)| {
                    other != package && requested.get(other.index()).copied().unwrap_or(false)
                });
            }
            while !slot.found
                && let Some(&(other, version)) = reached.get(slot.seen)
            {
                slot.seen = slot.seen.saturating_add(1);
                slot.found = other != package && universe.admits(Some(entry), name, other, version);
            }
            slot.found
        };
        condition
            .iter()
            .enumerate()
            .filter(|(_, (_, entry))| !entry.is_conflict())
            .all(|(at, &(name, entry))| found(at, name, entry))
            && !condition
                .iter()
                .enumerate()
                .filter(|(_, (_, entry))| entry.is_conflict())
                .any(|(at, &(name, entry))| found(at, name, entry))
    }
}

/// Where a name a package whose condition a placement answers carries or
/// provides leads the walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lead {
    /// The package is not in the set: to any package of the set answering
    /// the name.
    Any,
    /// The package, here by its place in the repositories, is in the set
    /// and not reached: to one its condition does not name.
    Unnamed(PackageId),
    /// The package is being walked or placed: nowhere.
    Nowhere,
}

/// The packages `entry` on `name` leads to, in the order added: candidates
/// at a version it admits, or for a `!` entry, every package carrying or
/// providing the name.
fn leads<'u>(
    universe: &'u Universe<'_>,
    name: NameId,
    entry: &'u Dependency,
) -> impl Iterator<Item = PackageId> + 'u {
    universe
        .admitted(name, (!entry.is_conflict()).then_some(entry))
        .map(|(package, _)| package)
}

/// For each package of the set, whether the request's entries lead to it
/// through dependency entries, each entry to every candidate it admits.
fn requested(universe: &Universe<'_>, request: &Request) -> Vec<bool> {
    let mut requested = vec![false; universe.package_count()];
    let mut stack: Vec<PackageId> = Vec::new();
    let mut follow = |entry: &Dependency, stack: &mut Vec<PackageId>| {
        if entry.is_conflict() {
            return;
        }
        let Some(name) = universe.id(entry.name()) else {
            return;
        };
        for package in leads(universe, name, entry) {
            if let Some(slot) = requested.get_mut(package.index())
                && !*slot
            {
                *slot = true;
                stack.push(package);
            }
        }
    };
    for entry in request.entries() {
        follow(entry, &mut stack);
    }
    while let Some(package) = stack.pop() {
        for entry in universe.package(package).record.depends() {
            follow(entry, &mut stack);
        }
    }
    requested
}
