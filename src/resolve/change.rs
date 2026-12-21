//! What a resolution changes in a root, in the order apk changes it.
//!
//! The module documentation of [`resolve`](super) states the rules; this
//! one says how they are carried out.
//!
//! - **Pairing.** A package of the resolution that is installed already
//!   (its identity) is no change. One that is not replaces the
//!   installed package of its name, if the resolution drops that one, and
//!   is installed otherwise. Each package installed that the resolution
//!   drops and nothing replaces is removed.
//! - **Waiting.** A removal waits for the changes to the installed packages
//!   that depend on it: a package removed, and a package replaced that
//!   needs its own name, or a name it provides at a version that no package
//!   of the resolution provides. Packages that stay as they are hold
//!   nothing up, and neither does an `install_if` condition, which is not
//!   followed either: before any removal goes, it pulls the removals whose
//!   condition names it by its own name, where they can go then.
//! - **Order.** First, the removals in the order the installed packages are
//!   given. Each goes at its place where it waits for nothing then. Where
//!   it waits on nothing but removals needing it through a name it provides
//!   at no version, it pulls those first, in the order of apk's table of
//!   names, each package at the first of the names it carries and provides;
//!   each goes whatever holds it, after the removals still waiting on it,
//!   pulled in the same way, by the name each needs it through and then in
//!   the table's order. One needed through a name it provides at a version
//!   pulls nothing; one a package of the resolution displaces, providing its own
//!   name or a name it holds that a package kept or replaced needs, waits
//!   for that package. Any package displaced, sharing a name with a package
//!   of the resolution in any form, goes, at the latest, just before the
//!   walk placing that package, after the removals still waiting on it,
//!   whatever package replaced needed it; until that walk comes, one held
//!   back follows no removal. Then once more, but for those
//!   needed through a name provided at a version. Then the packages of the
//!   resolution in install order, each changed in its turn, after the
//!   removals its walk displaces; where the walk follows a `!` entry, of
//!   the request or of a package it walks, a removal still to come
//!   carrying or providing its name goes there, after the removals waiting
//!   on it. Whenever a package
//!   is removed or replaced, the removals waiting for it that carry a name
//!   it needs follow it: at once after a removal, and after a replacement
//!   once the walk has placed what placing it led to, the packages it
//!   triggered and what they needed. They follow in the reverse of the
//!   order a depth-first walk from it through those needs leaves them, a
//!   dependency's needs taken last stated first and a condition's in the
//!   order stated, each once nothing else waits on it. Of two entries
//!   naming one package, the last says how it is needed, and the last
//!   dependency naming it by its own name where it is in that order. The
//!   removals left come last, in the order given, each after the removals
//!   left waiting on it, which go first in the same way: by the first of
//!   its names, in the order it carries and provides them, each needs it
//!   through, and those through one name in the order of the table of
//!   names; where removals wait on each other, the one reached last goes
//!   first; each is followed by the removals it frees as any removal is,
//!   but for those the walk is still on.
//!

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use super::Change;
use super::universe::{NameId, PackageId, Universe};
use crate::Name;
use crate::record::Record;

/// The changes that take a root holding `installed`, in the order given, to
/// one holding `packages`, in install order; `repositories` gives, for each
/// of `packages`, the repository it comes from, where the root does not hold
/// it already; `spans` gives, for each of
/// `packages`, the places among them of the first package its walk placed
/// and of the last package its placement led to; `conflicts` gives each
/// `!` entry the walk placing them followed, with the place of the first
/// package placed after it. `names` is the resolver's universe, which holds
/// the names in the order apk read them.
pub(super) fn changes<'a>(
    names: &Universe<'_>,
    installed: &[&'a Record],
    packages: &[&'a Record],
    repositories: &[Option<usize>],
    spans: &[(usize, usize)],
    conflicts: &[(usize, Name)],
) -> Vec<Change<'a>> {
    // The installed packages, and then the packages of the resolution that
    // change, in one universe: what each provides and needs. It holds every
    // record installed, those the resolver's universe passes over as apk
    // cannot install them included, since their needs order removals too.
    let mut universe = Universe::default();
    let old: Vec<PackageId> = installed
        .iter()
        .map(|&record| universe.insert(record))
        .collect();
    // Each installed package's index, by its place in the universe.
    let mut index_of = vec![None; universe.package_count()];
    for (at, &id) in old.iter().enumerate() {
        if let Some(slot) = index_of.get_mut(id.index())
            && slot.is_none()
        {
            *slot = Some(at);
        }
    }
    // What becomes of each installed package: kept, replaced by one of the
    // resolution's, or removed.
    let mut fates = vec![Fate::Removed; installed.len()];
    let mut steps: Vec<Step<'a>> = Vec::with_capacity(packages.len());
    // Each step's place among `packages`.
    let mut places: Vec<usize> = Vec::with_capacity(packages.len());
    for (place, &package) in packages.iter().enumerate() {
        let kept = universe
            .package_of(package)
            .and_then(|id| index_of.get(id.index()).copied().flatten());
        if let Some(at) = kept {
            if let Some(fate) = fates.get_mut(at) {
                *fate = Fate::Kept;
            }
            continue;
        }
        steps.push(Step::Install(package));
        places.push(place);
    }
    // The installed packages of each name the resolution does not keep, in
    // the order given: the first replaced by the first package of the name
    // that changes, and so on.
    let mut replaceable: BTreeMap<&Name, VecDeque<usize>> = BTreeMap::new();
    for (at, (&record, &fate)) in installed.iter().zip(&fates).enumerate() {
        if fate == Fate::Removed {
            replaceable.entry(record.name()).or_default().push_back(at);
        }
    }
    for step in &mut steps {
        let Step::Install(package) = *step else {
            continue;
        };
        let replaced = replaceable
            .get_mut(package.name())
            .and_then(VecDeque::pop_front);
        if let Some(at) = replaced {
            if let Some(fate) = fates.get_mut(at) {
                *fate = Fate::Replaced;
            }
            *step = Step::Replace(at, package);
        }
    }

    let new: Vec<PackageId> = steps
        .iter()
        .map(|step| match *step {
            Step::Install(record) | Step::Replace(_, record) => universe.insert(record),
        })
        .collect();

    // Where each removal a package of the resolution displaces waits for:
    // the start of the walk placing that package, and whether it waits
    // there though nothing else holds it up.
    let successors: Vec<Option<(usize, bool)>> = successors(&universe, &old, &new, &fates)
        .into_iter()
        .map(|found| {
            let (turn, held) = found?;
            let place = places.get(turn).copied()?;
            Some((spans.get(place).map_or(place, |&(start, _)| start), held))
        })
        .collect();
    let displaced = |at: usize| {
        successors
            .get(at)
            .copied()
            .flatten()
            .is_some_and(|(_, held)| held)
    };
    // The removals each `!` entry the walk follows names, carrying or
    // providing its name at whatever version, with the place it comes at.
    let reached: Vec<(usize, Vec<usize>)> = conflicts
        .iter()
        .map(|(place, name)| {
            let named = universe.id(name).into_iter().flat_map(|name| {
                universe
                    .admitted(name, None)
                    .filter_map(|(package, _)| index_of.get(package.index()).copied().flatten())
            });
            let named = named
                .filter(|&at| fates.get(at) == Some(&Fate::Removed))
                .collect();
            (*place, named)
        })
        .collect();
    let mut reached = reached.into_iter().peekable();
    let mut order = Order::new(
        &universe, &old, &index_of, installed, &fates, packages, names,
    );
    order.held = (0..installed.len()).map(displaced).collect();
    for at in 0..installed.len() {
        if !displaced(at) {
            order.pull(at, &displaced);
        }
    }
    // A second time, for the removals the first freed through a name
    // provided at no version, which come before the rest
    // (`installed/a-provider-at-no-version-goes-after-the-first-removals`).
    for at in 0..installed.len() {
        if order.ready(at) && !order.late(at) && !displaced(at) {
            order.remove(at);
        }
    }
    // The removals a package replaced frees, each with the place its
    // placement's walk ends at: they follow once the walk has placed what
    // placing it led to
    // (`installed/a-package-replaced-frees-what-it-needed-after-what-it-triggers`).
    let mut freed: Vec<(usize, usize)> = Vec::new();
    // The removals packages of the resolution displace, by the start of the
    // walk placing the package that displaces each: once that walk comes,
    // each is due.
    let mut coming: Vec<(usize, usize)> = successors
        .iter()
        .enumerate()
        .filter_map(|(at, found)| found.map(|(start, _)| (start, at)))
        .collect();
    coming.sort_unstable();
    let mut coming = coming.into_iter().peekable();
    let mut due: BTreeSet<usize> = BTreeSet::new();
    for (turn, step) in steps.into_iter().enumerate() {
        let place = places.get(turn).copied().unwrap_or_default();
        order.follow(&mut freed, |end| end < place);
        // A removal a `!` entry the walk follows names goes there, after the
        // removals waiting on it
        // (`installed/a-removal-a-conflict-entry-leads-the-walk-to-goes-there`,
        // `installed/a-removal-a-world-conflict-leads-the-walk-to-goes-there`).
        while let Some((_, named)) = reached.next_if(|&(at, _)| at <= place) {
            for at in named {
                order.reach(at);
            }
        }
        // A removal a package of the resolution displaces comes just before
        // the walk that places that package, in the order given, after the
        // removals still waiting on it
        // (`installed/a-displaced-package-goes-before-its-successor-after-the-removals-waiting-on-it`).
        while let Some((_, at)) = coming.next_if(|&(start, _)| start <= place) {
            if let Some(held) = order.held.get_mut(at) {
                *held = false;
            }
            due.insert(at);
        }
        if !due.is_empty() {
            let now: Vec<usize> = due.iter().copied().collect();
            for at in now {
                if order.displaced_ready(at) {
                    order.remove(at);
                } else {
                    order.reach(at);
                }
            }
            due.retain(|&at| order.waiting(at));
        }
        // A package that changes is one the root did not hold, so it comes
        // from a repository.
        let Some(repository) = repositories.get(place).copied().flatten() else {
            continue;
        };
        match step {
            Step::Install(package) => order.changes.push(Change::Install {
                package,
                repository,
            }),
            Step::Replace(at, package) => {
                let Some(&from) = installed.get(at) else {
                    continue;
                };
                let to = package;
                order
                    .changes
                    .push(match package.version().cmp(from.version()) {
                        Ordering::Greater => Change::Upgrade {
                            from,
                            to,
                            repository,
                        },
                        Ordering::Less => Change::Downgrade {
                            from,
                            to,
                            repository,
                        },
                        Ordering::Equal => Change::Replace {
                            from,
                            to,
                            repository,
                        },
                    });
                let end = spans.get(place).map_or(place, |&(_, end)| end);
                order.free(at);
                freed.push((end, at));
            }
        }
        order.follow(&mut freed, |end| end <= place);
    }
    for (_, named) in reached {
        for at in named {
            order.reach(at);
        }
    }
    order.follow(&mut freed, |_| true);
    order.last();
    order.changes
}

/// For each installed package to be removed, of the packages `old`, the
/// first of the packages `new`, the resolution's that change, that
/// displaces it, providing in any form a name it provides, and whether
/// that holds its removal back though nothing else does: where the name is
/// its own, or one it holds that a package kept or replaced depends on. Its removal goes
/// before the walk that places that package, at the latest
/// (`installed/a-package-losing-a-name-it-provides-is-removed-at-the-turn-of-its-successor`,
/// `installed/a-package-whose-own-name-another-takes-is-removed-at-its-turn`,
/// `installed/a-package-losing-a-name-nothing-else-needs-is-removed-first`,
/// `installed/a-displaced-package-goes-before-its-successor-s-walk`). A `!`
/// entry is no dependency here, as
/// [`Package::depends`](super::universe::Package::depends) leaves it out
/// (`installed/a-package-losing-a-name-a-kept-package-forbids-is-removed-first`),
/// and a name a condition names holds nothing back
/// (`installed/a-package-losing-a-name-a-kept-package-s-condition-names-is-removed-first`).
/// A name both provide at no version displaces too, which a removal left
/// for last shows
/// (`installed/a-removal-left-for-last-goes-before-a-package-providing-a-name-it-provides`);
/// a package providing a name at no version that the new one holds is not
/// held back by it, and goes first
/// (`installed/an-installed-provider-is-compared-first-bb-cc`).
fn successors(
    universe: &Universe<'_>,
    old: &[PackageId],
    new: &[PackageId],
    fates: &[Fate],
) -> Vec<Option<(usize, bool)>> {
    // The names the packages kept or replaced depend on.
    let needed: BTreeSet<NameId> = old
        .iter()
        .zip(fates)
        .filter(|&(_, &fate)| fate != Fate::Removed)
        .flat_map(|(&package, _)| universe.package(package).depends.iter())
        .map(|&(name, _)| name)
        .collect();
    // Whether `other` takes a name `one` holds, and whether that holds
    // `one`'s removal back.
    let clash = |one: PackageId, other: PackageId| {
        let (one, other) = (universe.package(one), universe.package(other));
        let taken = |held: NameId| other.candidacy(held).is_some();
        let held_back = taken(one.name)
            || one
                .holds()
                .any(|held| taken(held) && needed.contains(&held));
        (one.provides.iter().any(|&(name, _)| taken(name)), held_back)
    };
    old.iter()
        .zip(fates)
        .map(|(&removed, &fate)| {
            if fate != Fate::Removed {
                return None;
            }
            new.iter().enumerate().find_map(|(turn, &added)| {
                let (taken, held_back) = clash(removed, added);
                taken.then_some((turn, held_back))
            })
        })
        .collect()
}

/// The removals a pull reaches from one, each with how it is reached.
type Pulls = Vec<(Pull, usize)>;

/// How a removal is reached in a pull.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pull {
    /// At its own place in the database.
    Root,
    /// Through a name it provides at no version, or as one still waiting on
    /// a package so pulled: it goes whatever holds it, once no removal waits
    /// on it.
    Taken,
    /// Through a condition naming it: it goes only where it can go then.
    Condition,
}

/// What becomes of an installed package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fate {
    Kept,
    Replaced,
    Removed,
}

/// A change to a package of the resolution, before it is ordered.
#[derive(Debug, Clone, Copy)]
enum Step<'a> {
    Install(&'a Record),
    /// Replaces the installed package at this index.
    Replace(usize, &'a Record),
}

/// One installed package's need of another, through a dependency or an
/// `install_if` entry.
#[derive(Debug, Clone, Copy)]
struct Need {
    /// The installed package needed.
    of: usize,
    /// Whether its removal follows at once when the package needing it
    /// changes: whether it carries the name
    /// (`installed/a-removal-waits-for-every-package-that-needed-it`).
    follows: bool,
    /// Whether it is needed through a name it provides at a version, which
    /// puts its removal after the packages installed
    /// (`installed/a-package-needed-through-a-name-it-provides-at-a-version-is-removed-last`).
    late: bool,
    /// Whether an `install_if` entry names it, and no dependency.
    condition: bool,
    /// The first of its names, in the order it carries and provides them,
    /// that an entry needs it through.
    through: usize,
}

/// The removals, as they are ordered.
struct Order<'a, 'f> {
    installed: &'f [&'a Record],
    fates: &'f [Fate],
    /// For each installed package, the installed packages whose removal
    /// waits for its change, in the order it states its needs.
    needs: Vec<Vec<Need>>,
    /// For each installed package, the installed packages removed whose
    /// removal its removal waits for, in the order given, each with the
    /// first of its names, in the order it carries and provides them, that
    /// the package removed needs it through.
    waiting_on: Vec<Vec<(usize, usize)>>,
    /// For each installed package, the installed packages removed whose
    /// removal its removal waits for that it pulls, in the order given:
    /// those needing it through a name it provides at no version, or
    /// through a condition, which it says.
    dependents: Vec<Vec<(bool, usize)>>,
    /// For each installed package, how many changes its removal waits for
    /// have yet to come.
    pending: Vec<usize>,
    /// For each installed package, whether a package needs it through a
    /// name it provides at a version.
    late: Vec<bool>,
    /// For each installed package, whether it is displaced by a package of
    /// the resolution and held back for the walk placing that package,
    /// which has not come yet: until it comes, it follows no removal
    /// (`installed/a-displaced-package-held-back-does-not-follow-a-removal`).
    held: Vec<bool>,
    removed: Vec<bool>,
    /// For each installed package, whether a walk of [`Order::pull`] is
    /// walking it: false between walks.
    active: Vec<bool>,
    /// For each installed package, whether a walk of [`Order::cascade`]
    /// has reached it: false between walks.
    seen: Vec<bool>,
    /// For each installed package, whether [`Order::cascade`] is removing,
    /// before it, the packages whose condition names it: false between
    /// removals.
    pulling: Vec<bool>,
    /// For each installed package, the place in apk's table of names of
    /// the first of the names it carries and provides, apk having read the
    /// world's names first
    /// (`installed/the-world-s-names-are-read-first-for-the-order-of-removals`).
    places: Vec<(u32, core::cmp::Reverse<usize>)>,
    changes: Vec<Change<'a>>,
}

impl<'a, 'f> Order<'a, 'f> {
    /// The order of the changes to `installed`, the packages `old` of
    /// `universe`, whose indexes `index_of` gives by their places in it,
    /// whose fates are `fates`, for a resolution holding `packages`, with
    /// the names in the order of `names`.
    fn new(
        universe: &Universe<'_>,
        old: &[PackageId],
        index_of: &[Option<usize>],
        installed: &'f [&'a Record],
        fates: &'f [Fate],
        packages: &[&Record],
        names: &Universe<'_>,
    ) -> Order<'a, 'f> {
        let places = old
            .iter()
            .map(|&id| {
                universe
                    .package(id)
                    .provides
                    .iter()
                    .map(|&(name, _)| names.position(universe.name(name).text))
                    .min()
                    .unwrap_or((u32::MAX, core::cmp::Reverse(0)))
            })
            .collect();
        // The names the resolution's packages carry or provide.
        let provided: BTreeSet<&Name> = packages
            .iter()
            .flat_map(|&record| {
                core::iter::once(record.name())
                    .chain(record.provides().iter().map(|provide| provide.name()))
            })
            .collect();
        let mut needs = vec![Vec::new(); installed.len()];
        let mut waits_for = vec![Vec::new(); installed.len()];
        let mut late = vec![false; installed.len()];
        let mut pullers: Vec<Vec<(bool, usize)>> = vec![Vec::new(); installed.len()];
        for (at, &id) in old.iter().enumerate() {
            let fate = fates.get(at).copied().unwrap_or(Fate::Kept);
            if fate == Fate::Kept {
                continue;
            }
            // What the package depends on, `!` entries left out, then the
            // entries of its condition but its `!` entries.
            let needing = universe.package(id);
            let entries = needing
                .depends
                .iter()
                .map(|&(name, entry)| (name, entry, false))
                .chain(
                    needing
                        .condition
                        .iter()
                        .map(|&(name, entry)| (name, entry, true)),
                )
                .filter(|&(_, entry, _)| !entry.is_conflict());
            // The packages needed, each at the last dependency naming it by
            // its own name, or else at the first entry naming it
            // (`installed/a-package-named-twice-is-needed-where-it-is-named-last`);
            // a slot a package has moved from is empty.
            let mut needed: Vec<Option<Need>> = Vec::new();
            // Where each package needed is in `needed`.
            let mut listed: BTreeMap<usize, usize> = BTreeMap::new();
            for (name, entry, condition) in entries {
                for (package, version) in universe.admitted(name, Some(entry)) {
                    let Some(other) = index_of.get(package.index()).copied().flatten() else {
                        continue;
                    };
                    if other == at {
                        continue;
                    }
                    let carried = universe.package(package).name == name;
                    let through = universe
                        .package(package)
                        .provides
                        .iter()
                        .position(|&(provided, _)| provided == name)
                        .unwrap_or(usize::MAX);
                    // A condition orders only the removal of a removed
                    // package's, and only of the packages it names by
                    // their own names
                    // (`installed/a-package-a-replaced-package-s-condition-names-is-removed-first`,
                    // `installed/a-condition-through-a-provided-name-orders-nothing`).
                    if condition && (fate != Fate::Removed || !carried) {
                        continue;
                    }
                    // A package replaced waits for nothing it needed
                    // through a name provided at no version
                    // (`installed/a-provider-at-no-version-is-removed-before-a-replacement-of-what-needed-it`),
                    // nor through one the resolution still provides
                    // (`installed/a-provider-replaced-for-a-package-replaced-is-removed-first`).
                    let waits = fate == Fate::Removed
                        || carried
                        || (version.is_some() && !provided.contains(entry.name()));
                    if !waits {
                        continue;
                    }
                    let late = !carried && version.is_some();
                    // The last entry naming it says whether it is needed
                    // through a name provided at a version
                    // (`installed/a-package-needed-last-by-name-follows`).
                    let named = listed
                        .get(&other)
                        .and_then(|&slot| needed.get_mut(slot))
                        .and_then(Option::take);
                    let need = match named {
                        Some(need) => Need {
                            of: other,
                            follows: need.follows | carried,
                            late,
                            condition: need.condition & condition,
                            through: need.through.min(through),
                        },
                        None => Need {
                            of: other,
                            follows: carried,
                            late,
                            condition,
                            through,
                        },
                    };
                    let moves = carried && !condition;
                    match listed.get(&other).and_then(|&slot| needed.get_mut(slot)) {
                        Some(slot) if !moves => *slot = Some(need),
                        _ => {
                            listed.insert(other, needed.len());
                            needed.push(Some(need));
                        }
                    }
                }
            }
            let mut needed: Vec<Need> = needed.into_iter().flatten().collect();
            for need in &mut needed {
                // Needed through a name provided at a version last, after
                // its own, a package does not follow
                // (`installed/a-package-needed-by-name-and-through-a-provided-name-is-removed-last`).
                need.follows &= !need.late;
                // A condition holds up no removal and is not followed: the
                // package it names pulls its package where that can go
                // (`installed/a-package-a-condition-names-goes-though-the-package-whose-condition-it-is-cannot`,
                // `installed/the-packages-a-removed-package-s-condition-names-go-in-the-database-s-order`).
                if need.condition {
                    need.follows = false;
                    if let Some(list) = pullers.get_mut(need.of) {
                        list.push((true, at));
                    }
                    continue;
                }
                if let Some(list) = waits_for.get_mut(need.of) {
                    list.push((at, need.through));
                }
                // A removal pulls one waiting on it through a name it
                // provides at no version; one needing it by its own name it
                // waits for, to follow it.
                if fate == Fate::Removed
                    && !need.follows
                    && let Some(list) = pullers.get_mut(need.of)
                {
                    list.push((false, at));
                }
                if need.late
                    && let Some(slot) = late.get_mut(need.of)
                {
                    *slot = true;
                }
            }
            if let Some(slot) = needs.get_mut(at) {
                *slot = needed;
            }
        }
        let pending = waits_for.iter().map(Vec::len).collect();
        let dependents = pullers;
        let waiting_on = waits_for
            .iter()
            .map(|list| {
                let mut list: Vec<(usize, usize)> = list
                    .iter()
                    .copied()
                    .filter(|&(other, _)| fates.get(other) == Some(&Fate::Removed))
                    .collect();
                list.sort_unstable();
                list.dedup();
                list
            })
            .collect();
        Order {
            installed,
            fates,
            needs,
            waiting_on,
            dependents,
            pending,
            late,
            held: vec![false; installed.len()],
            removed: vec![false; installed.len()],
            active: vec![false; installed.len()],
            seen: vec![false; installed.len()],
            pulling: vec![false; installed.len()],
            places,
            changes: Vec::new(),
        }
    }

    /// Whether the installed package at `at` is to be removed and has not
    /// been.
    fn waiting(&self, at: usize) -> bool {
        self.fates.get(at) == Some(&Fate::Removed) && self.removed.get(at) == Some(&false)
    }

    /// Whether a package needs the installed package at `at` through a name
    /// it provides at a version.
    fn late(&self, at: usize) -> bool {
        self.late.get(at) == Some(&true)
    }

    /// Whether the installed package at `at`, which a package of the
    /// resolution displaces, is to be removed and waits for no other
    /// removal: a package replaced that still needs it holds it up no
    /// longer.
    fn displaced_ready(&self, at: usize) -> bool {
        self.waiting(at)
            && self
                .waiting_on
                .get(at)
                .is_none_or(|list| list.iter().all(|&(other, _)| !self.waiting(other)))
    }

    /// Whether the installed package at `at` is to be removed, and waits
    /// for no other change.
    fn ready(&self, at: usize) -> bool {
        self.waiting(at) && self.pending.get(at) == Some(&0)
    }

    /// Removes the installed package at `at`, and then the removals that
    /// follow it.
    fn remove(&mut self, at: usize) {
        if self.waiting(at) {
            self.cascade(at, true, &[]);
        }
    }

    /// Removes the installed package at `root`, at its place in the
    /// database, after the removals it pulls, where it waits on nothing but
    /// those needing it through a name it provides at no version
    /// (`installed/a-removal-waiting-on-one-needing-it-by-name-pulls-nothing`,
    /// `installed/a-removal-a-package-replaced-holds-pulls-nothing`).
    ///
    /// It pulls those, in the order of apk's table of names, at the first
    /// of the names each carries and provides
    /// (`installed/a-removal-waiting-on-removals-pulls-them-first`,
    /// `installed/removals-a-removal-pulls-go-in-the-order-of-apk-s-table-of-names`),
    /// and then the removals whose condition names it, where they can go.
    /// A package pulled through such a name goes whatever holds it, after
    /// every removal still waiting on it, each pulled in the same way, by
    /// the name it needs the package through and then in the table's order
    /// (`installed/a-pull-takes-what-needs-the-package-it-pulls`,
    /// `installed/a-pull-takes-what-needs-the-package-it-pulls-by-name-first`,
    /// `installed/a-removal-a-pull-reaches-goes-before-a-replacement-that-needed-it`),
    /// and then the removals whose condition names it, where they can go.
    /// One needed through a name it provides at a version pulls nothing,
    /// and goes only where nothing waits on it already
    /// (`installed/a-package-freed-by-removals-goes-with-them-when-listed-after-them`);
    /// one a package of the resolution displaces is not pulled.
    fn pull(&mut self, root: usize, displaced: &dyn Fn(usize) -> bool) {
        if !self.waiting(root) {
            return;
        }
        // The removals pulled through a name provided at no version, in the
        // table's order, then those whose condition names it.
        let dependents = |order: &Self, at: usize| -> Pulls {
            let mut list = order.dependents.get(at).cloned().unwrap_or_default();
            list.sort_by_key(|&(condition, other)| {
                (condition, order.places.get(other).copied(), other)
            });
            list.into_iter()
                .map(|(condition, other)| {
                    (
                        if condition {
                            Pull::Condition
                        } else {
                            Pull::Taken
                        },
                        other,
                    )
                })
                .collect()
        };
        let pullable = self
            .dependents
            .get(root)
            .into_iter()
            .flatten()
            .filter(|&&(condition, other)| !condition && self.waiting(other))
            .count();
        if self
            .pending
            .get(root)
            .is_some_and(|&pending| pending > pullable)
        {
            return;
        }
        let children = |order: &Self, at: usize, pull: Pull| -> Pulls {
            match pull {
                Pull::Root if order.late(at) => Vec::new(),
                Pull::Root => dependents(order, at),
                Pull::Taken => {
                    let mut list: Vec<(usize, usize)> = order
                        .waiting_on
                        .get(at)
                        .into_iter()
                        .flatten()
                        .copied()
                        .collect();
                    list.sort_by_key(|&(other, through)| {
                        (through, order.places.get(other).copied(), other)
                    });
                    list.into_iter()
                        .map(|(other, _)| (Pull::Taken, other))
                        .chain(
                            dependents(order, at)
                                .into_iter()
                                .filter(|&(pull, _)| pull == Pull::Condition),
                        )
                        .collect()
                }
                Pull::Condition => Vec::new(),
            }
        };
        // Each mark set below is cleared as its package leaves the stack.
        let mut active = core::mem::take(&mut self.active);
        if let Some(mark) = active.get_mut(root) {
            *mark = true;
        }
        let mut stack: Vec<(usize, Pull, Pulls, usize)> =
            vec![(root, Pull::Root, children(self, root, Pull::Root), 0)];
        while let Some((at, pull, next, step)) = stack.last_mut() {
            let (at, pull) = (*at, *pull);
            if let Some(&(how, other)) = next.get(*step) {
                *step = step.saturating_add(1);
                if self.waiting(other)
                    && !displaced(other)
                    && let Some(mark) = active.get_mut(other)
                    && !core::mem::replace(mark, true)
                {
                    let next = children(self, other, how);
                    stack.push((other, how, next, 0));
                }
                continue;
            }
            stack.pop();
            if let Some(mark) = active.get_mut(at) {
                *mark = false;
            }
            let go = match pull {
                Pull::Root | Pull::Condition => self.ready(at),
                Pull::Taken => self.displaced_ready(at),
            };
            if go {
                self.cascade(at, true, &[]);
            }
        }
        self.active = active;
    }

    /// Removes the installed package at `root`, where `with_root`, and each
    /// removal that follows it, in the reverse of the order a depth-first
    /// walk from it leaves them, through the needs each follows, taken last
    /// stated first: a package goes after every package of the walk that
    /// needed it, and of the packages one needs, the one it states first
    /// goes first (`installed/freed-packages-are-removed-depth-first`,
    /// `installed/freed-packages-are-removed-in-the-order-stated`,
    /// `installed/a-package-two-removals-free-goes-after-the-first-one-s-other-needs`).
    /// Each goes once nothing else waits on it; one that still waits stays
    /// for a later removal to free it. The walk passes over each package
    /// `skip` marks.
    ///
    /// Before each package goes, the removals whose condition names it that
    /// can go then go, in the order of apk's table of names, each with the
    /// removals that follow it in the same way
    /// (`installed/a-package-freed-pulls-the-package-whose-condition-names-it`).
    /// Each removal under way is a frame of an explicit stack, and one
    /// pulling the packages whose condition names it is marked, so that two
    /// conditions naming each other end.
    fn cascade(&mut self, root: usize, with_root: bool, skip: &[bool]) {
        // Each frame: the packages to remove, in order, the next of them,
        // and the frame's root, which goes whatever waits on it where
        // `with_root`.
        let mut frames: Vec<(Vec<usize>, usize, usize, bool)> =
            vec![(self.followers(root, skip), 0, root, with_root)];
        while let Some((order, next, root, with_root)) = frames.last_mut() {
            let Some(&at) = order.get(*next) else {
                frames.pop();
                continue;
            };
            let go = if at == *root {
                *with_root && self.waiting(at)
            } else {
                self.ready(at)
            };
            if !go {
                *next = next.saturating_add(1);
                continue;
            }
            if let Some(mark) = self.pulling.get_mut(at) {
                *mark = true;
            }
            if let Some(holder) = self.condition_holder(at, skip) {
                let order = self.followers(holder, skip);
                frames.push((order, 0, holder, true));
                continue;
            }
            *next = next.saturating_add(1);
            if let Some(mark) = self.pulling.get_mut(at) {
                *mark = false;
            }
            if let Some(removed) = self.removed.get_mut(at) {
                *removed = true;
            }
            if let Some(&record) = self.installed.get(at) {
                self.changes.push(Change::Remove(record));
            }
            self.free(at);
        }
    }

    /// The installed package at `root` and the removals that would follow
    /// it, in the order [`Order::cascade`] takes them, but for those `skip`
    /// marks.
    fn followers(&mut self, root: usize, skip: &[bool]) -> Vec<usize> {
        // A dependency's needs are walked last stated first, so that they
        // go in the order stated; a condition's are not followed.
        let followed = |order: &Self, at: usize| -> Vec<usize> {
            let needs = order.needs.get(at).map(Vec::as_slice).unwrap_or_default();
            needs
                .iter()
                .rev()
                .filter(|need| !need.condition && need.follows)
                .map(|need| need.of)
                .collect()
        };
        let mut seen = core::mem::take(&mut self.seen);
        if let Some(mark) = seen.get_mut(root) {
            *mark = true;
        }
        let mut left: Vec<usize> = Vec::new();
        let mut stack: Vec<(usize, Vec<usize>, usize)> = vec![(root, followed(self, root), 0)];
        while let Some((at, next, step)) = stack.last_mut() {
            let Some(&other) = next.get(*step) else {
                left.push(*at);
                stack.pop();
                continue;
            };
            *step = step.saturating_add(1);
            if self.waiting(other)
                && skip.get(other) != Some(&true)
                && self.held.get(other) != Some(&true)
                && let Some(mark) = seen.get_mut(other)
                && !core::mem::replace(mark, true)
            {
                let next = followed(self, other);
                stack.push((other, next, 0));
            }
        }
        // Every package marked reached the stack, and so `left`.
        for &at in &left {
            if let Some(mark) = seen.get_mut(at) {
                *mark = false;
            }
        }
        self.seen = seen;
        left.reverse();
        left
    }

    /// The first, in the order of apk's table of names, of the removals
    /// whose condition names the installed package at `at` that can go now
    /// and is neither pulling its own nor marked by `skip`.
    fn condition_holder(&self, at: usize, skip: &[bool]) -> Option<usize> {
        self.dependents
            .get(at)
            .into_iter()
            .flatten()
            .filter(|&&(condition, _)| condition)
            .map(|&(_, other)| other)
            .filter(|&other| {
                self.ready(other)
                    && self.pulling.get(other) != Some(&true)
                    && skip.get(other) != Some(&true)
                    && self.held.get(other) != Some(&true)
            })
            .min_by_key(|&other| (self.places.get(other).copied(), other))
    }

    /// Removes the removals following the packages replaced of `freed`
    /// whose placement's walk has ended, as `ended` says of its end, the
    /// earliest replaced first.
    fn follow(&mut self, freed: &mut Vec<(usize, usize)>, ended: impl Fn(usize) -> bool) {
        let (done, waiting): (Vec<_>, Vec<_>) = core::mem::take(freed)
            .into_iter()
            .partition(|&(end, _)| ended(end));
        *freed = waiting;
        for (_, replaced) in done {
            self.cascade(replaced, false, &[]);
        }
    }

    /// Counts the change to the installed package at `at` for each package
    /// whose removal waits for it.
    fn free(&mut self, at: usize) {
        let needs = self.needs.get(at).cloned().unwrap_or_default();
        for need in needs.iter().filter(|need| !need.condition) {
            if let Some(count) = self.pending.get_mut(need.of) {
                *count = count.saturating_sub(1);
            }
        }
    }

    /// Removes the removals left, waiting on each other or needed through a
    /// name provided at a version
    /// (`installed/a-package-needed-through-a-name-it-provides-at-a-version-is-removed-last`),
    /// in the order given, each after the removals left waiting on it, which
    /// go first in the same way, by the name each needs it through, and then
    /// in the order of apk's table of names, each at the first of the names
    /// it carries and provides
    /// (`installed/the-last-removals-go-in-the-order-of-apk-s-table-of-names`,
    /// `reduced/google-cloud-cpp-s-cycle-is-removed-protobuf-internal-first`);
    /// where removals wait on each other, the one reached last goes first
    /// (`installed/removals-in-a-cycle-come-last`).
    /// After each, the removals it frees that carry a name it needs, as
    /// they follow any removal, but for those still waiting on the walk,
    /// which go after it
    /// (`installed/the-last-removals-a-removal-frees-go-in-the-order-stated`).
    fn last(&mut self) {
        let mut active = vec![false; self.installed.len()];
        for root in 0..self.installed.len() {
            self.finish(root, &mut active);
        }
    }

    /// Removes the installed package at `at`, if it is still to be removed,
    /// as [`Order::last`] removes each: after the removals still waiting on
    /// it, and with those it frees.
    fn reach(&mut self, at: usize) {
        let mut active = vec![false; self.installed.len()];
        self.finish(at, &mut active);
    }

    /// Removes the installed package at `root`, if it is still to be
    /// removed, after the removals waiting on it, by the name each needs it
    /// through and then in the order of apk's table of names, each with the
    /// removals it frees; `active` marks the packages being walked, none
    /// between calls.
    fn finish(&mut self, root: usize, active: &mut [bool]) {
        let waiting_on = |order: &Self, at: usize| -> Vec<usize> {
            let mut list: Vec<(usize, usize)> = order
                .waiting_on
                .get(at)
                .into_iter()
                .flatten()
                .copied()
                .filter(|&(other, _)| order.waiting(other))
                .collect();
            // By the name each needs it through, the first of its names it
            // carries and provides, in that order, that each names
            // (`installed/the-last-removals-go-by-the-name-they-need-a-package-through`,
            // `installed/the-last-removals-needing-a-package-by-name-go-first`).
            list.sort_by_key(|&(other, through)| {
                (through, order.places.get(other).copied(), other)
            });
            list.into_iter().map(|(other, _)| other).collect()
        };
        if !self.waiting(root) {
            return;
        }
        if let Some(mark) = active.get_mut(root) {
            *mark = true;
        }
        let mut stack: Vec<(usize, Vec<usize>, usize)> = vec![(root, waiting_on(self, root), 0)];
        while let Some((at, next, step)) = stack.last_mut() {
            let at = *at;
            if let Some(&other) = next.get(*step) {
                *step = step.saturating_add(1);
                if self.waiting(other)
                    && let Some(mark) = active.get_mut(other)
                    && !core::mem::replace(mark, true)
                {
                    let next = waiting_on(self, other);
                    stack.push((other, next, 0));
                }
                continue;
            }
            stack.pop();
            if let Some(mark) = active.get_mut(at) {
                *mark = false;
            }
            // It goes whatever still waits on it, and the removals it frees
            // follow it as they follow any removal, those the walk is still
            // on left for it to reach
            // (`installed/the-last-removals-a-removal-frees-go-in-the-order-stated`).
            self.cascade(at, true, active);
        }
    }
}
