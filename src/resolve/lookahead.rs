//! Preliminary choices: what apk would choose for each name it has yet to
//! decide, which steers the choices it makes before it reaches them.
//!
//! Before anything is decided, the names and turns a second walk reaches
//! get a preliminary choice, in the order it reaches them. That walk goes
//! through every candidate's dependencies and the names its condition
//! states, and to every package whose condition names a name reached
//! (`decision-order/a-name-reached-through-a-condition-is-chosen-for-there`),
//! each at the first, in apk's table of names, of the names it provides
//! (`install-if/conditions-a-name-completes-are-walked-in-apk-s-table-order`).
//!
//! - **A name** takes the package chosen already that provides it, where
//!   one does (`decision-order/a-name-a-choice-answers-takes-that-package`),
//!   though that steers no name some package carries that the request or
//!   the world names itself
//!   (`decision-order/a-requested-name-some-package-carries-keeps-its-best-candidate-against-an-earlier-choice`);
//!   otherwise its best candidate that holds no name another choice
//!   provides, provides no name another holds, and is forbidden by no other
//!   choice. A choice provides the names it provides at no version for the
//!   names that chose otherwise, which give their choice up
//!   (`decision-order/a-choice-a-carried-package-answers-reserves-nothing`).
//! - **A turn** is chosen where the walk reaches it, or later, once the
//!   choices complete its condition
//!   (`install-if/a-condition-that-will-hold-steers-an-earlier-choice`,
//!   `install-if/a-condition-two-names-complete-steers-an-earlier-choice`),
//!   if it fits beside them. A package chosen for a name does not complete
//!   its own condition (`install-if/a-package-does-not-complete-its-own-condition`),
//!   and one whose condition forbids a name it holds is never chosen
//!   (`install-if/a-condition-forbidding-the-package-s-own-name-never-holds`).
//!   Nor is one whose own name the request or the world reaches through
//!   dependency entries alone, every candidate's, where another candidate
//!   ranks above it: that name's choice is left to it
//!   (`install-if/a-package-whose-condition-holds-is-not-installed-for-a-name-required-after`,
//!   `install-if/a-package-whose-condition-holds-is-not-installed-for-a-name-a-package-it-completes-requires`,
//!   `install-if/a-package-whose-condition-two-packages-complete-is-not-installed-for-a-name-required-after`).
//!   The walk this asks of counts against the choices' budget.
//! - **A choice overrides** the earlier choices it contradicts: one its `!`
//!   entry forbids falls to that name's next candidate; one that cannot be
//!   installed beside any candidate of a dependency of it gives way to the
//!   best of those candidates, where that answers the same name, or else to
//!   the name's next candidate that can
//!   (`decision-order/a-later-name-whose-best-candidate-needs-a-candidate-steers-an-earlier-one`,
//!   `decision-order/a-dependency-whose-every-candidate-clashes-steers-an-earlier-choice`).
//!   A dependency whose one candidate apk would not choose for it, a
//!   provider at no version without a priority, overrides nothing
//!   (`decision-order/a-dependency-only-a-provider-apk-would-not-choose-answers-steers-nothing`).
//!   A package chosen for its turn overrides no choice that completes its
//!   condition
//!   (`install-if/a-package-whose-condition-holds-does-not-steer-the-choice-completing-it`,
//!   `install-if/a-package-whose-condition-holds-does-not-steer-the-choice-completing-a-later-name`,
//!   `install-if/a-package-whose-condition-holds-does-not-steer-a-provider-completing-it`,
//!   `decision-order/a-dependency-whose-condition-its-requirer-completes-does-not-steer-it`).
//!   A dependency of a name's choice overrides an earlier name's choice it
//!   cannot stand beside by a name one of them holds only where the walk
//!   through the choices reaches the later name without the earlier one
//!   (`decision-order/a-choice-reached-only-through-the-package-it-favors-steers-nothing`,
//!   `decision-order/a-version-whose-dependency-only-it-reaches-steers-nothing`,
//!   `reduced/octave-keeps-an-installed-libheif`).
//!   A choice for a name some package carries that the request or the
//!   world names, which its entry admits, stands against a turn and a name
//!   packages only provide, though not against a carried name
//!   (`decision-order/a-requested-name-some-package-carries-keeps-its-choice-against-a-provided-name`,
//!   `install-if/a-requested-name-some-package-carries-keeps-its-choice-against-a-turn`,
//!   `decision-order/a-requested-name-some-package-carries-follows-a-carried-name`).
//!   A name the request does not name whose best candidate's `!` entry
//!   forbids the choice for a name the request or the world names, which
//!   that name's entry admits, does not override it: it takes its next
//!   candidate that fits and forbids no such choice, where it has one
//!   (`conflicts/a-later-name-gives-way-to-a-requested-name-its-best-candidate-forbids`,
//!   `conflicts/a-requested-package-s-dependency-gives-way-to-it`,
//!   `installed/a-world-name-gives-way-to-a-requested-name`); a name the
//!   request names does not give way
//!   (`conflicts/a-candidate-forbidding-some-candidates-of-a-requested-name-is-not-passed-over`).
//!   Such a name gives way too to an earlier choice that depends on it
//!   (`conflicts/a-dependency-gives-way-to-a-choice-needing-it`,
//!   `installed/an-installed-dependency-gives-way-to-a-choice-needing-it`),
//!   unless that choice is for a name packages only provide, which neither
//!   the request nor the world names, and no candidate of another package
//!   could stand beside the choices in its place
//!   (`conflicts/a-dependency-gives-way-to-one-of-two-providers-needing-it`,
//!   `conflicts/a-dependency-does-not-give-way-to-the-one-provider-of-a-name-needing-it`).
//!   A chosen turn's dependency with a single candidate is installed with
//!   it, so that candidate answers each earlier name it provides
//!   (`install-if/a-dependency-of-a-condition-that-will-hold-answers-an-earlier-name`),
//!   but one whose choice completes the turn's condition
//!   (`install-if/a-dependency-with-one-candidate-does-not-answer-the-name-completing-the-condition`),
//!   and none where that candidate cannot be installed beside the turn's
//!   package
//!   (`install-if/a-dependency-with-one-candidate-that-cannot-stand-beside-its-package-answers-nothing`).
//! - **A choice set aside** for a name steers no choice of it: one the walk
//!   from the request through the choices reaches only through packages
//!   whose condition names the name. It does not answer the name, keep a
//!   candidate for it from fitting, or override its choice
//!   (`install-if/a-package-s-dependency-does-not-answer-a-name-its-condition-names`,
//!   `install-if/a-package-s-dependency-does-not-keep-a-name-its-condition-names-from-its-best-candidate`,
//!   `install-if/a-package-s-dependency-does-not-override-the-choice-of-a-name-its-condition-names`,
//!   `install-if/the-dependency-of-two-packages-whose-conditions-name-a-name-does-not-answer-it`,
//!   `reduced/dracut-tests-takes-dnsmasq-dnssec`). The walk is the one that
//!   counts the steps of a pass, through the choices of the pass before
//!   ([`Choices::set_aside`]), so a candidate not chosen and a package whose
//!   condition does not hold lead nowhere, and one reaching the choice
//!   outside such packages as well, after the name or not, lets it steer
//!   (`install-if/a-dependency-required-outside-the-condition-answers-a-name-it-names`).
//!   A choice the walk reaches only through packages whose condition names
//!   a name it holds is set aside for every name: it steers none
//!   (`install-if/a-choice-reached-only-through-conditions-it-completes-answers-no-name`).
//!   So is a choice the walk reaches only through the name itself, never
//!   taking a package for it, which would answer the name only because the
//!   name's own choice leads to it: it does not answer the name, keep a
//!   candidate for it from fitting, or override its choice
//!   (`decision-order/a-choice-the-walk-reaches-only-through-a-name-does-not-answer-it`,
//!   `decision-order/a-choice-the-walk-reaches-only-through-a-name-does-not-keep-its-best-candidate-from-fitting`,
//!   `decision-order/a-choice-the-walk-reaches-only-through-a-name-does-not-override-its-choice`,
//!   `decision-order/a-choice-a-conflict-reached-through-its-condition-forbids-is-kept`,
//!   `decision-order/a-choice-the-walk-also-reaches-outside-a-name-answers-it`).
//!   It answers the name still where none of the name's candidates apk would
//!   choose fits, and the name has one
//!   (`decision-order/a-choice-the-walk-reaches-only-through-a-name-answers-it-where-no-candidate-fits`,
//!   `decision-order/a-choice-the-walk-reaches-only-through-a-name-does-not-answer-it-where-another-candidate-fits`,
//!   `decision-order/a-choice-the-walk-reaches-only-through-a-name-provided-only-at-no-version-answers-nothing`),
//!   and a candidate fits in its place only where each dependency the
//!   candidate does not answer itself admits the choice made for the name
//!   it names
//!   (`decision-order/a-candidate-whose-dependency-refuses-a-choice-does-not-replace-a-choice-reached-only-through-the-name`,
//!   `decision-order/a-candidate-whose-dependency-names-a-name-not-chosen-replaces-a-choice-reached-only-through-the-name`,
//!   `decision-order/a-candidate-answering-its-own-dependency-replaces-a-choice-reached-only-through-the-name`).
//!   The first pass sets nothing aside.
//!
//! A choice steers its name's decision where it overrides, where it is a
//! package chosen for another name, and, for a name packages only provide,
//! where an earlier choice kept the name from its best candidate
//! (`install-if/a-condition-that-never-holds-reserves-a-provider`). A
//! decision takes its name's steering choice where that is still a
//! candidate. A package chosen for its turn has a place in the decision
//! order; one not chosen has none, though its condition could hold
//! (`install-if/a-condition-the-choices-do-not-complete-numbers-nothing`).
//!
//! Which names the request reaches through the choices depends on the
//! choices, and the choices on which names count, so the choices are made
//! again until the names reached stay the same. The first time, every name
//! and turn gets a choice; after that, only those reached the time before
//! do. A name nothing requires makes no choice that keeps a required name
//! from its best candidate
//! (`decision-order/a-name-nothing-requires-reserves-nothing`). A chosen
//! turn counts where the packages chosen for the names reached complete
//! its condition, and its dependencies are reached through it, but a
//! dependency on a name its condition names, which the packages completing
//! it answer already
//! (`install-if/a-dependency-a-condition-names-leads-the-walk-through-the-choices-nowhere`,
//! `reduced/lxcfs-takes-lua5-5`).
//!
//! The choices are made at most four times. Where the names reached still
//! change the fourth time, the choices alternate: a name whose choice
//! steers another so that the walk no longer reaches it makes that choice
//! only every other time. Then no choice steers a decision, and no package
//! with a condition has a place in the decision order
//! (`decision-order/choices-that-do-not-settle-steer-nothing`). apk follows
//! one of the alternating choices in some such cases, where ferrata does
//! not
//! (`decision-order/choices-that-do-not-settle-pass-over-a-candidate-needing-what-it-forbids`,
//! `decision-order/choices-that-do-not-settle-pass-over-a-candidate-its-dependency-forbids`,
//! `decision-order/choices-that-do-not-settle-pass-over-a-candidate-whose-dependency-cannot-be-met`).
//!
//! The choices are held to a budget of work quadratic in the records
//! ([`budget`]). Each package, name and entry they look at counts against
//! it, so the count bounds the time they take, which crafted records could
//! otherwise drive to the cube of the records or beyond. Where they spend
//! it before they settle, they end as choices that do not settle end, and
//! apk, which keeps no such count, follows them
//! (`decision-order/choices-that-spend-their-budget-steer-nothing`).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use super::Request;
use super::universe::{NameId, PackageId, Universe};
use crate::dependency::Dependency;
use crate::version::Version;

/// One step of the preliminary choices: a name to choose for, or a
/// package's turn to be chosen for its `install_if` condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Step {
    Name(NameId),
    Turn(PackageId),
}

/// What the preliminary choices settle before anything is decided.
#[derive(Debug, Default)]
pub(super) struct Preliminary {
    /// The choice for each name that steers its decision.
    pub(super) steering: BTreeMap<NameId, PackageId>,
    /// The choice for each name the request reaches through the choices,
    /// steering or not.
    pub(super) chosen: BTreeMap<NameId, PackageId>,
    /// The packages chosen for their turn: those whose condition the
    /// choices complete.
    pub(super) turns: BTreeSet<PackageId>,
}

/// The preliminary choices, from `steps`, the order the walk for the
/// choices reaches names and turns in, for `request`, the world with the
/// request's entries in place of its own; `asked` is the request alone.
/// Where the choices do not settle within [`PASSES`], or spend their
/// [`budget`] first, there are none: no choice steers, and no turn is
/// chosen.
pub(super) fn preliminary(
    universe: &Universe<'_>,
    steps: &[Step],
    open: &dyn Fn(PackageId) -> bool,
    request: &Request,
    asked: &Request,
) -> Preliminary {
    // Which steps count depends on the choices, and the choices on which
    // count: the passes repeat until the steps counted stay the same. The
    // first pass counts every step; each later one makes choices only for
    // the steps the one before reached.
    let requested: BTreeMap<NameId, &Dependency> = request
        .entries()
        .filter(|entry| !entry.is_conflict())
        .filter_map(|entry| Some((universe.id(entry.name())?, entry)))
        .collect();
    let asked: BTreeSet<NameId> = asked
        .entries()
        .filter(|entry| !entry.is_conflict())
        .filter_map(|entry| universe.id(entry.name()))
        .collect();
    let mut left = budget(universe.package_count());
    let Some((by_dependency, work)) = by_dependency(universe, requested.keys().copied(), left)
    else {
        return Preliminary::default();
    };
    left = left.saturating_sub(work);
    let mut counting: Option<BTreeSet<Step>> = None;
    let mut before: Option<BTreeMap<Step, PackageId>> = None;
    let mut rankings: BTreeMap<NameId, Rc<[PackageId]>> = BTreeMap::new();
    for _ in 0..PASSES {
        let mut pass = Pass {
            requested: &requested,
            asked: &asked,
            by_dependency: &by_dependency,
            choices: Choices::new(
                universe,
                open,
                left,
                before.take(),
                core::mem::take(&mut rankings),
            ),
            counting: counting.as_ref(),
            steering: BTreeSet::new(),
            blocked: BTreeSet::new(),
            visited: BTreeSet::new(),
        };
        let Ok(reached) = pass.run(steps, request) else {
            return Preliminary::default();
        };
        if counting.as_ref() == Some(&reached) {
            let Pass {
                choices, steering, ..
            } = pass;
            let mut preliminary = Preliminary::default();
            for (step, package) in choices.by_step {
                match step {
                    Step::Name(name) => {
                        if reached.contains(&step) {
                            if steering.contains(&name) {
                                preliminary.steering.insert(name, package);
                            }
                            preliminary.chosen.insert(name, package);
                        }
                    }
                    Step::Turn(_) => {
                        preliminary.turns.insert(package);
                    }
                }
            }
            return preliminary;
        }
        left = pass.choices.left.get();
        rankings = pass.choices.rankings.into_inner();
        before = Some(pass.choices.by_step);
        counting = Some(reached);
    }
    Preliminary::default()
}

/// How many times the choices are made before, the names reached still
/// changing, none is kept. Choices that have not settled by then nearly
/// always repeat an earlier set of names reached, so more passes would not
/// settle them.
const PASSES: usize = 4;

/// The work the preliminary choices may do over `records` packages, as
/// [`Choices::spend`] counts it: [`WORK_PER_SQUARED_RECORD`] times the
/// square of the records with [`RECORDS_ADDED`] more, which gives the
/// smallest repositories room. Past it the choices end as choices that do
/// not settle end.
///
/// Sized from measurement: no request over the Alpine and postmarketOS
/// releases measured, every name alone, layered over installed roots or
/// in sets, and no generated case, comes near it.
fn budget(records: usize) -> usize {
    records
        .saturating_add(RECORDS_ADDED)
        .saturating_pow(2)
        .saturating_mul(WORK_PER_SQUARED_RECORD)
}

/// The work [`budget`] allows for each square of the records.
const WORK_PER_SQUARED_RECORD: usize = 8;

/// The records [`budget`] adds to a repository's before it squares them.
const RECORDS_ADDED: usize = 128;

/// The preliminary choices have spent their [`budget`].
#[derive(Debug)]
struct Spent;

/// The result of work [`Choices::spend`] counts, which stops where the
/// budget is spent.
type Work<T> = Result<T, Spent>;

/// One pass of the preliminary choices.
struct Pass<'u, 'a, 'o, 'c> {
    /// The names the request and the world name, each with its entry.
    requested: &'c BTreeMap<NameId, &'c Dependency>,
    /// The names the request itself names, the world's aside.
    asked: &'c BTreeSet<NameId>,
    /// The names the request and the world reach through dependency
    /// entries alone (see [`by_dependency`]).
    by_dependency: &'c BTreeSet<NameId>,
    choices: Choices<'u, 'a, 'o>,
    /// The steps the pass before reached; none on the first pass, which
    /// counts every step.
    counting: Option<&'c BTreeSet<Step>>,
    /// The names whose choice steers their decision.
    steering: BTreeSet<NameId>,
    /// The names packages only provide that an earlier choice kept from
    /// their best candidate.
    blocked: BTreeSet<NameId>,
    /// The turns the walk has reached.
    visited: BTreeSet<PackageId>,
}

impl Pass<'_, '_, '_, '_> {
    /// Takes every step in turn, and gives the steps the walk from
    /// `request` through the choices then reaches.
    fn run(&mut self, steps: &[Step], request: &Request) -> Work<BTreeSet<Step>> {
        for &step in steps {
            self.take(step)?;
        }
        let reached = self.choices.reached(request)?;
        self.choices.spend(reached.len())?;
        Ok(reached)
    }

    fn counts(&self, step: Step) -> bool {
        self.counting
            .is_none_or(|counting| counting.contains(&step))
    }

    fn take(&mut self, step: Step) -> Work<()> {
        self.choices.spend(1)?;
        if !self.counts(step) {
            return Ok(());
        }
        match step {
            Step::Name(name) => self.choose(name),
            Step::Turn(package) => {
                self.visited.insert(package);
                self.turn(package).map(drop)
            }
        }
    }

    /// Makes the choice for `name`.
    fn choose(&mut self, name: NameId) -> Work<()> {
        let choices = &mut self.choices;
        let ranked = choices.ranked(name)?;
        let answering = choices.answering(self.requested, name, ranked.first().copied())?;
        if let Some(answering) = answering.chosen {
            choices.insert(Step::Name(name), answering)?;
            let carried_and_requested =
                choices.universe.name(name).real && self.requested.contains_key(&name);
            if ranked.first() != Some(&answering) && !carried_and_requested {
                self.steering.insert(name);
            }
            return Ok(());
        }
        // In place of a choice the walk reaches only through the name, a
        // candidate fits only where its dependencies admit the choices
        // made for the names they name
        // (`decision-order/a-candidate-whose-dependency-refuses-a-choice-does-not-replace-a-choice-reached-only-through-the-name`,
        // `decision-order/a-candidate-answering-its-own-dependency-replaces-a-choice-reached-only-through-the-name`).
        let mut rest = ranked.iter().copied();
        let mut fitting = None;
        for candidate in rest.by_ref() {
            if choices.fits_for(self.requested, name, candidate)?
                && (answering.through.is_none_or(|through| through == candidate)
                    || choices.admits_choices(candidate)?)
            {
                fitting = Some(candidate);
                break;
            }
        }
        let Some(mut pick) = fitting else {
            // A choice the walk reaches only through the name answers it
            // where none of its candidates apk would choose fits, and it has
            // one (`decision-order/a-choice-the-walk-reaches-only-through-a-name-answers-it-where-no-candidate-fits`,
            // `decision-order/a-choice-the-walk-reaches-only-through-a-name-provided-only-at-no-version-answers-nothing`).
            if let Some(through) = answering.through
                && !ranked.is_empty()
            {
                choices.insert(Step::Name(name), through)?;
                if ranked.first() != Some(&through) {
                    self.steering.insert(name);
                }
            }
            return Ok(());
        };
        let mut gives_way = false;
        if !self.asked.contains(&name)
            && ranked.first() == Some(&pick)
            && choices.yields(self.requested, name, pick)?
        {
            for candidate in rest {
                if choices.fits_for(self.requested, name, candidate)?
                    && !choices.yields(self.requested, name, candidate)?
                {
                    pick = candidate;
                    gives_way = true;
                    break;
                }
            }
        }
        choices.insert(Step::Name(name), pick)?;
        if gives_way {
            self.steering.insert(name);
        }
        if choices.release(Step::Name(name), pick, &self.steering)? {
            choices.refit(&mut self.blocked, &mut self.steering)?;
        }
        if ranked.first() != Some(&pick) && !choices.universe.name(name).real {
            self.steering.insert(name);
            self.blocked.insert(name);
        }
        choices.override_earlier(Step::Name(name), pick, &mut self.steering, self.requested)?;
        self.recheck(pick)
    }

    /// Chooses `package` for its turn, if its condition holds over the
    /// choices and it fits beside them, and reports whether it did.
    fn turn(&mut self, package: PackageId) -> Work<bool> {
        let step = Step::Turn(package);
        let choices = &mut self.choices;
        if choices.by_step.contains_key(&step)
            || !(choices.open)(package)
            || !choices.holds(package)?
            || !choices.fits(package)?
        {
            return Ok(false);
        }
        // A package the request reaches by its own name through dependency
        // entries, which is not the best candidate for it, is left to that
        // name's choice
        // (`install-if/a-package-whose-condition-holds-is-not-installed-for-a-name-required-after`).
        let own = choices.universe.package(package).name;
        if self.by_dependency.contains(&own) && choices.ranked(own)?.first() != Some(&package) {
            return Ok(false);
        }
        choices.insert(step, package)?;
        choices.release(step, package, &self.steering)?;
        choices.override_earlier(step, package, &mut self.steering, self.requested)?;
        choices.answer_earlier(package, &mut self.steering)?;
        Ok(true)
    }

    /// Chooses each turn reached already whose condition `pick`, just
    /// chosen, completes, and each that one completes in turn.
    fn recheck(&mut self, pick: PackageId) -> Work<()> {
        let universe = self.choices.universe;
        let mut chosen = vec![pick];
        while let Some(package) = chosen.pop() {
            for &(provided, _) in &universe.package(package).provides {
                let triggers = &universe.name(provided).triggers;
                self.choices.spend(triggers.len().saturating_add(1))?;
                for &trigger in triggers {
                    if self.visited.contains(&trigger)
                        && self.counts(Step::Turn(trigger))
                        && self.turn(trigger)?
                    {
                        chosen.push(trigger);
                    }
                }
            }
        }
        Ok(())
    }
}

/// The preliminary choices made so far, indexed by what they hold, provide
/// and forbid, with the work they have left to do.
struct Choices<'u, 'a, 'o> {
    universe: &'u Universe<'a>,
    open: &'o dyn Fn(PackageId) -> bool,
    by_step: BTreeMap<Step, PackageId>,
    /// The steps each chosen package is the choice for.
    steps_of: BTreeMap<PackageId, BTreeSet<Step>>,
    /// For each name, the chosen packages holding it.
    held: BTreeMap<NameId, BTreeSet<PackageId>>,
    /// For each name, the chosen packages providing it in any form.
    provided: BTreeMap<NameId, BTreeSet<PackageId>>,
    /// For each name, the chosen packages with a `!` entry on it.
    forbidding: BTreeMap<NameId, BTreeSet<PackageId>>,
    /// What is left of the [`budget`], kept from one pass to the next.
    left: Cell<usize>,
    /// The choices the pass before ended with, whose walk counted the
    /// steps this pass makes choices for; none in the first pass.
    before: Option<BTreeMap<Step, PackageId>>,
    /// For each name asked of [`Choices::set_aside`], the steps the walk
    /// through `before` reaches never entering a package whose condition
    /// names it; none where `before` chose no such package for its turn.
    outside: RefCell<BTreeMap<NameId, Option<BTreeSet<Step>>>>,
    /// For each name asked of [`Choices::aside_through_name`], the steps the
    /// walk through `before` reaches never taking a package for it.
    around: RefCell<BTreeMap<NameId, BTreeSet<Step>>>,
    /// For each name [`Choices::ranked`] has ranked, its open candidates,
    /// best first, kept from one pass to the next.
    rankings: RefCell<BTreeMap<NameId, Rc<[PackageId]>>>,
}

/// The chosen packages that answer a name ([`Choices::answering`]).
#[derive(Debug, Default, Clone, Copy)]
struct Answering {
    /// The best chosen package that answers it.
    chosen: Option<PackageId>,
    /// Where none does, the best chosen package that would but for the walk
    /// reaching it only through the name ([`Choices::aside_through_name`]).
    through: Option<PackageId>,
}

impl<'u, 'a, 'o> Choices<'u, 'a, 'o> {
    fn new(
        universe: &'u Universe<'a>,
        open: &'o dyn Fn(PackageId) -> bool,
        left: usize,
        before: Option<BTreeMap<Step, PackageId>>,
        rankings: BTreeMap<NameId, Rc<[PackageId]>>,
    ) -> Self {
        Choices {
            universe,
            open,
            by_step: BTreeMap::new(),
            steps_of: BTreeMap::new(),
            held: BTreeMap::new(),
            provided: BTreeMap::new(),
            forbidding: BTreeMap::new(),
            left: Cell::new(left),
            before,
            outside: RefCell::new(BTreeMap::new()),
            around: RefCell::new(BTreeMap::new()),
            rankings: RefCell::new(rankings),
        }
    }

    /// Counts `work` against the budget: each package, name or entry the
    /// choices look at is one, so that the time they take is at most
    /// proportional to the count. Fails once the budget is spent, and the
    /// choices stop there.
    fn spend(&self, work: usize) -> Work<()> {
        match self.left.get().checked_sub(work) {
            Some(left) => {
                self.left.set(left);
                Ok(())
            }
            None => {
                self.left.set(0);
                Err(Spent)
            }
        }
    }

    /// The open candidates for `name` a decision could choose, best first.
    /// What is open does not change while the choices are made, so a name
    /// is ranked once and its ranking kept ([`Choices::rankings`]); asking
    /// again looks at the name alone.
    fn ranked(&self, name: NameId) -> Work<Rc<[PackageId]>> {
        let kept = self.rankings.borrow().get(&name).cloned();
        if let Some(ranked) = kept {
            self.spend(1)?;
            return Ok(ranked);
        }
        let universe = self.universe;
        let providers = &universe.name(name).providers;
        // Ranking candidates that are not ordered takes them in turn.
        let ranking = if universe.ordered(providers) {
            providers.len()
        } else {
            providers.len().saturating_mul(providers.len())
        };
        self.spend(providers.len().saturating_add(ranking))?;
        let candidates = providers
            .iter()
            .filter(|&&(package, _)| (self.open)(package))
            .copied()
            .collect();
        let ranked: Rc<[PackageId]> = universe
            .ranked(candidates)
            .into_iter()
            .map(|(package, _)| package)
            .collect();
        self.rankings.borrow_mut().insert(name, Rc::clone(&ranked));
        Ok(ranked)
    }

    fn insert(&mut self, step: Step, package: PackageId) -> Work<()> {
        self.remove(step)?;
        self.by_step.insert(step, package);
        let steps = self.steps_of.entry(package).or_default();
        steps.insert(step);
        if steps.len() == 1 {
            self.index(package, true)?;
        }
        Ok(())
    }

    fn remove(&mut self, step: Step) -> Work<()> {
        let Some(package) = self.by_step.remove(&step) else {
            return Ok(());
        };
        let emptied = self.steps_of.get_mut(&package).is_some_and(|steps| {
            steps.remove(&step);
            steps.is_empty()
        });
        if emptied {
            self.steps_of.remove(&package);
            self.index(package, false)?;
        }
        Ok(())
    }

    /// Adds `package` to the indexes, or takes it out of them.
    fn index(&mut self, package: PackageId, add: bool) -> Work<()> {
        let candidate = self.universe.package(package);
        self.spend(
            candidate
                .provides
                .len()
                .saturating_add(candidate.conflicts.len()),
        )?;
        let entries = candidate
            .provides
            .iter()
            .flat_map(|&(name, version)| {
                let held = version.is_some().then_some((name, Index::Held));
                [Some((name, Index::Provided)), held]
            })
            .flatten()
            .chain(
                candidate
                    .conflicts
                    .iter()
                    .map(|&(name, _)| (name, Index::Forbidding)),
            );
        for (name, index) in entries {
            let map = match index {
                Index::Held => &mut self.held,
                Index::Provided => &mut self.provided,
                Index::Forbidding => &mut self.forbidding,
            };
            if add {
                map.entry(name).or_default().insert(package);
            } else if let Some(packages) = map.get_mut(&name) {
                packages.remove(&package);
            }
        }
        Ok(())
    }

    /// The chosen packages other than `package` that cannot be installed
    /// beside it: by a name one holds that the other provides
    /// ([`Universe::holds_against`], found through the indexes of what each
    /// choice holds and provides), or by a `!` entry of theirs, or where
    /// `both_ways`, of its own.
    fn against(&self, package: PackageId, both_ways: bool) -> Work<BTreeSet<PackageId>> {
        let universe = self.universe;
        let candidate = universe.package(package);
        let mut against = BTreeSet::new();
        let others =
            |map: &BTreeMap<NameId, BTreeSet<PackageId>>, name: NameId| -> Work<Vec<PackageId>> {
                let chosen = map.get(&name);
                self.spend(chosen.map_or(0, BTreeSet::len).saturating_add(1))?;
                Ok(chosen
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|&other| other != package)
                    .collect())
            };
        for &(name, version) in &candidate.provides {
            if version.is_some() {
                against.extend(others(&self.provided, name)?);
            }
            against.extend(others(&self.held, name)?);
            for other in others(&self.forbidding, name)? {
                if self.forbids(other, package)? {
                    against.insert(other);
                }
            }
        }
        if both_ways {
            for &(name, _) in &candidate.conflicts {
                for other in others(&self.provided, name)? {
                    if self.forbids(package, other)? {
                        against.insert(other);
                    }
                }
            }
        }
        Ok(against)
    }

    /// Whether `candidate` fits beside every choice made.
    fn fits(&self, candidate: PackageId) -> Work<bool> {
        Ok(self.against(candidate, false)?.is_empty())
    }

    /// Whether `candidate`, for `name`, fits beside every choice made but
    /// those set aside for `name` ([`Choices::aside`])
    /// (`install-if/a-package-s-dependency-does-not-keep-a-name-its-condition-names-from-its-best-candidate`).
    fn fits_for(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        name: NameId,
        candidate: PackageId,
    ) -> Work<bool> {
        for other in self.against(candidate, false)? {
            if !self.aside(requested, other, name)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The chosen package that answers `name` already, if one does: the
    /// best of those providing it. A choice set aside for `name`
    /// ([`Choices::aside`]) answers it only where it is `best`, `name`'s best
    /// candidate, which it would take in any case
    /// (`install-if/a-package-s-dependency-does-not-answer-a-name-its-condition-names`).
    /// Where none answers it, the best of those set aside only because the
    /// walk reaches them only through `name` is given as well.
    fn answering(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        name: NameId,
        best: Option<PackageId>,
    ) -> Work<Answering> {
        let universe = self.universe;
        let Some(chosen) = self.provided.get(&name) else {
            return Ok(Answering::default());
        };
        let mut providing = Vec::with_capacity(chosen.len());
        let mut through = Vec::new();
        for &package in chosen {
            let candidate = universe.package(package);
            self.spend(candidate.candidacy_probes().saturating_add(1))?;
            let version = candidate.candidacy(name).flatten();
            if Some(package) != best {
                let steps = self.steps_except(package, Step::Name(name))?;
                if self.aside_through_conditions(requested, package, &steps, name)? {
                    continue;
                }
                if self.aside_through_name(requested, &steps, name)? {
                    through.push((package, version));
                    continue;
                }
            }
            providing.push((package, version));
        }
        let chosen = universe.best(providing).map(|(package, _)| package);
        Ok(Answering {
            chosen,
            through: match chosen {
                Some(_) => None,
                None => universe.best(through).map(|(package, _)| package),
            },
        })
    }

    /// Whether `package`'s condition holds over the choices: each entry
    /// admits a chosen package other than `package`, and no `!` entry
    /// does.
    fn holds(&self, package: PackageId) -> Work<bool> {
        let candidate = self.universe.package(package);
        if candidate.condition_forbids_itself {
            return Ok(false);
        }
        self.spend(candidate.condition.len())?;
        let negated_alone = candidate
            .condition
            .iter()
            .all(|(_, entry)| entry.is_conflict());
        // Of a name's chosen packages, the second at the latest is not
        // `package`.
        let names_one_chosen = || {
            candidate.condition.iter().any(|(name, _)| {
                self.provided
                    .get(name)
                    .is_some_and(|chosen| chosen.iter().any(|&other| other != package))
            })
        };
        if negated_alone && !names_one_chosen() {
            return Ok(false);
        }
        for &(name, entry) in &candidate.condition {
            let mut admitted = false;
            for &other in self.provided.get(&name).into_iter().flatten() {
                if other != package && self.answers(other, name, entry)? {
                    admitted = true;
                    break;
                }
            }
            if admitted == entry.is_conflict() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Applies what `pick`, the choice for `step`, contradicts in the other
    /// choices, but for the choices that stand against it
    /// ([`Choices::stands`]); `requested` holds the request's entries.
    fn override_earlier(
        &mut self,
        step: Step,
        pick: PackageId,
        steering: &mut BTreeSet<NameId>,
        requested: &BTreeMap<NameId, &Dependency>,
    ) -> Work<()> {
        let universe = self.universe;
        for &(forbidden, _) in &universe.package(pick).conflicts {
            let mut chosen = Vec::new();
            for &other in self.provided.get(&forbidden).into_iter().flatten() {
                if self.forbids(pick, other)? {
                    chosen.push(other);
                }
            }
            for other in chosen {
                if self.completes(other, step)? {
                    continue;
                }
                for earlier in self.steps_except(other, step)? {
                    if self.stands(requested, earlier, other, step)?
                        || !self.overrides(requested, step, earlier)?
                    {
                        continue;
                    }
                    self.remove(earlier)?;
                    let Step::Name(earlier) = earlier else {
                        continue;
                    };
                    let mut next = None;
                    for candidate in self.ranked(earlier)?.iter().copied() {
                        if !self.forbids(pick, candidate)? && self.fits(candidate)? {
                            next = Some(candidate);
                            break;
                        }
                    }
                    if let Some(next) = next {
                        self.insert(Step::Name(earlier), next)?;
                    }
                    steering.insert(earlier);
                }
            }
        }
        for &(needed, entry) in &universe.package(pick).depends {
            self.spend(universe.name(needed).providers.len().saturating_add(1))?;
            let answering: Vec<(PackageId, Option<&Version>)> = universe
                .admitted(needed, Some(entry))
                .filter(|&(package, _)| (self.open)(package))
                .collect();
            // Of several candidates, the best one is installed in the end. A
            // single one apk would not choose for the name, a provider at no
            // version without a priority, steers nothing
            // (`decision-order/a-dependency-only-a-provider-apk-would-not-choose-answers-steers-nothing`).
            let best = match answering.as_slice() {
                [] => continue,
                [only] if universe.choosable(*only) => only.0,
                [_] => continue,
                _ => {
                    let mut best = None;
                    for candidate in self.ranked(needed)?.iter().copied() {
                        self.spend(answering.len())?;
                        if answering.iter().any(|&(package, _)| package == candidate) {
                            best = Some(candidate);
                            break;
                        }
                    }
                    let Some(best) = best else {
                        continue;
                    };
                    best
                }
            };
            for other in self.against(best, true)? {
                if other == pick {
                    continue;
                }
                let mut beside_one = false;
                for &(candidate, _) in &answering {
                    if self.compatible(candidate, other)? {
                        beside_one = true;
                        break;
                    }
                }
                if beside_one || self.completes(other, step)? {
                    continue;
                }
                let held = self.holds_against(best, other)?;
                for earlier in self.steps_except(other, step)? {
                    if self.stands(requested, earlier, other, step)?
                        || !self.overrides(requested, step, earlier)?
                        || (held && !self.reaches_around(requested, step, earlier)?)
                    {
                        continue;
                    }
                    self.remove(earlier)?;
                    let Step::Name(earlier) = earlier else {
                        continue;
                    };
                    let candidate = universe.package(best);
                    self.spend(candidate.candidacy_probes().saturating_add(1))?;
                    let answers = candidate.candidacy(earlier).is_some();
                    let mut next = None;
                    if answers {
                        next = Some(best);
                    } else {
                        for candidate in self.ranked(earlier)?.iter().copied() {
                            if self.compatible(best, candidate)? {
                                next = Some(candidate);
                                break;
                            }
                        }
                    }
                    if let Some(next) = next {
                        self.insert(Step::Name(earlier), next)?;
                    }
                    steering.insert(earlier);
                }
            }
        }
        Ok(())
    }

    /// Takes back the choice of each other name `package`, chosen for
    /// `step`, provides at no version, and reports whether it took one
    /// back: `package` answers such a name, so its choice reserves nothing.
    /// A steering choice is kept.
    fn release(
        &mut self,
        step: Step,
        package: PackageId,
        steering: &BTreeSet<NameId>,
    ) -> Work<bool> {
        let mut released = false;
        let provides = &self.universe.package(package).provides;
        self.spend(provides.len())?;
        for &(provided, version) in provides {
            let other = Step::Name(provided);
            if version.is_some() || other == step || steering.contains(&provided) {
                continue;
            }
            if self
                .by_step
                .get(&other)
                .is_some_and(|&chosen| chosen != package)
            {
                self.remove(other)?;
                released = true;
            }
        }
        Ok(released)
    }

    /// Gives each name of `blocked` its best candidate again where that
    /// fits now, and the name stops steering; or else its best candidate
    /// that fits.
    fn refit(
        &mut self,
        blocked: &mut BTreeSet<NameId>,
        steering: &mut BTreeSet<NameId>,
    ) -> Work<()> {
        self.spend(blocked.len())?;
        for name in blocked.clone() {
            let ranked = self.ranked(name)?;
            let Some(&best) = ranked.first() else {
                continue;
            };
            if self.by_step.get(&Step::Name(name)) == Some(&best) {
                continue;
            }
            self.remove(Step::Name(name))?;
            if self.fits(best)? {
                self.insert(Step::Name(name), best)?;
                blocked.remove(&name);
                steering.remove(&name);
                continue;
            }
            for candidate in ranked.iter().copied() {
                if self.fits(candidate)? {
                    self.insert(Step::Name(name), candidate)?;
                    break;
                }
            }
        }
        Ok(())
    }

    /// Gives each earlier name a dependency of `turn` with a single
    /// candidate provides to that candidate: a package installed for its
    /// condition has such a dependency installed with it at once
    /// (`install-if/a-dependency-with-one-candidate-is-installed-at-once`).
    /// A name whose choice completes `turn`'s condition keeps it
    /// ([`Choices::completes`]), and a candidate that cannot be installed
    /// beside `turn` answers nothing
    /// (`install-if/a-dependency-with-one-candidate-that-cannot-stand-beside-its-package-answers-nothing`).
    fn answer_earlier(&mut self, turn: PackageId, steering: &mut BTreeSet<NameId>) -> Work<()> {
        let universe = self.universe;
        let open = self.open;
        for &(needed, entry) in &universe.package(turn).depends {
            self.spend(universe.name(needed).providers.len().saturating_add(1))?;
            let mut answering = universe
                .admitted(needed, Some(entry))
                .filter(|&(package, _)| open(package))
                .map(|(package, _)| package);
            let (Some(only), None) = (answering.next(), answering.next()) else {
                continue;
            };
            if !self.compatible(turn, only)? {
                continue;
            }
            let provides = &universe.package(only).provides;
            self.spend(provides.len())?;
            for &(provided, _) in provides {
                let step = Step::Name(provided);
                if provided == needed {
                    continue;
                }
                let Some(&chosen) = self.by_step.get(&step) else {
                    continue;
                };
                if chosen != only && !self.completes(chosen, Step::Turn(turn))? {
                    self.insert(step, only)?;
                    steering.insert(provided);
                }
            }
        }
        Ok(())
    }

    /// Whether `candidate`, for `name`, would override through a `!` entry
    /// of its own the choice for a name the request or the world names,
    /// which that name's entry admits, or a choice that depends on `name`
    /// itself, but where that is a name's sole provider
    /// ([`Choices::provides_alone`]). A name the request does not name
    /// gives way to such a choice, taking its next candidate that fits and
    /// would override none
    /// (`conflicts/a-later-name-gives-way-to-a-requested-name-its-best-candidate-forbids`,
    /// `conflicts/a-requested-package-s-dependency-gives-way-to-it`,
    /// `conflicts/a-name-packages-only-provide-gives-way-to-a-requested-name`,
    /// `installed/a-world-name-gives-way-to-a-requested-name`,
    /// `conflicts/a-dependency-gives-way-to-a-choice-needing-it`,
    /// `conflicts/a-dependency-gives-way-to-one-of-two-providers-needing-it`,
    /// `installed/an-installed-dependency-gives-way-to-a-choice-needing-it`);
    /// one the request names does not
    /// (`conflicts/a-candidate-forbidding-some-candidates-of-a-requested-name-is-not-passed-over`).
    fn yields(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        name: NameId,
        candidate: PackageId,
    ) -> Work<bool> {
        let universe = self.universe;
        for &(forbidden, _) in &universe.package(candidate).conflicts {
            self.spend(1)?;
            for &other in self.provided.get(&forbidden).into_iter().flatten() {
                if !self.forbids(candidate, other)? {
                    continue;
                }
                let depends = &universe.package(other).depends;
                self.spend(depends.len())?;
                let needs = depends.iter().any(|&(needed, _)| needed == name);
                for earlier in self.steps_except(other, Step::Name(name))? {
                    let Step::Name(earlier) = earlier else {
                        continue;
                    };
                    let admitted = match requested.get(&earlier) {
                        Some(&entry) => self.answers(other, earlier, entry)?,
                        None => false,
                    };
                    if admitted || (needs && !self.provides_alone(requested, earlier, other)?) {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    /// Whether `chosen`, the choice for `name`, is all `name` has: `name` is
    /// one packages only provide, which neither the request nor the world
    /// names, and no candidate for it of another package could stand
    /// beside the choices in its place. A dependency does not give way to
    /// such a choice
    /// (`conflicts/a-dependency-does-not-give-way-to-the-one-provider-of-a-name-needing-it`).
    fn provides_alone(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        name: NameId,
        chosen: PackageId,
    ) -> Work<bool> {
        let universe = self.universe;
        if universe.name(name).real || requested.contains_key(&name) {
            return Ok(false);
        }
        for candidate in self.ranked(name)?.iter().copied() {
            if universe.package(candidate).name != universe.package(chosen).name
                && self
                    .against(candidate, false)?
                    .iter()
                    .all(|&other| other == chosen)
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The steps `package` is the choice for, `step` left out.
    fn steps_except(&self, package: PackageId, step: Step) -> Work<Vec<Step>> {
        let steps = self.steps_of.get(&package);
        self.spend(steps.map_or(0, BTreeSet::len))?;
        Ok(steps
            .into_iter()
            .flatten()
            .copied()
            .filter(|&other| other != step)
            .collect())
    }

    /// The steps a walk from the request reaches through the choices: from
    /// a name with a choice, that package's dependencies; from one without,
    /// its best candidate's; and each chosen turn whose condition the
    /// packages reached complete, with its dependencies but those on a name
    /// its condition names.
    fn reached(&self, request: &Request) -> Work<BTreeSet<Step>> {
        let universe = self.universe;
        let roots = request
            .entries()
            .filter(|entry| !entry.is_conflict())
            .filter_map(|entry| universe.id(entry.name()));
        self.reached_from(roots, Walk::Choices)
    }

    /// The package a walk through `choices` takes for `name`: its choice
    /// there, or else its best candidate. A name's choice is always a
    /// candidate for it.
    fn taken_in(
        &self,
        choices: &BTreeMap<Step, PackageId>,
        name: NameId,
    ) -> Work<Option<PackageId>> {
        if let Some(&chosen) = choices.get(&Step::Name(name)) {
            return Ok(Some(chosen));
        }
        Ok(self.ranked(name)?.first().copied())
    }

    /// Whether the walk from the request through the choices
    /// ([`Choices::reached`]) reaches the name `step` chooses for without
    /// entering `earlier`'s. A choice for a name overrides an earlier
    /// choice it cannot stand beside by a name one of them holds only where
    /// it does (`decision-order/a-choice-reached-only-through-the-package-it-favors-steers-nothing`,
    /// `reduced/octave-keeps-an-installed-libheif`). Any other step reaches
    /// around.
    fn reaches_around(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        step: Step,
        earlier: Step,
    ) -> Work<bool> {
        let (Step::Name(name), Step::Name(avoid)) = (step, earlier) else {
            return Ok(true);
        };
        match self.reached_back(requested, name, Some(avoid))? {
            Some(reached) => Ok(reached),
            None => Ok(self
                .reached_from(requested.keys().copied(), Walk::Avoiding(avoid))?
                .contains(&step)),
        }
    }

    /// Whether the choice of `package` is set aside for `name`: through
    /// conditions ([`Choices::aside_through_conditions`]), or through `name`
    /// itself ([`Choices::aside_through_name`]). Such a choice steers no
    /// choice of `name`: it does not answer it or keep a candidate for it
    /// from fitting.
    fn aside(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        package: PackageId,
        name: NameId,
    ) -> Work<bool> {
        let steps = self.steps_except(package, Step::Name(name))?;
        Ok(
            self.aside_through_conditions(requested, package, &steps, name)?
                || self.aside_through_name(requested, &steps, name)?,
        )
    }

    /// Whether the choice of `package`, for `steps` besides `name`, is set
    /// aside for `name` ([`Choices::set_aside`]), or for a name `package`
    /// holds, which sets it aside for every name
    /// (`install-if/a-choice-reached-only-through-conditions-it-completes-answers-no-name`).
    /// Such a choice steers no choice of `name`: it does not answer it,
    /// keep a candidate for it from fitting, or override its choice. It
    /// does where the walk reaches it outside such packages as well, after
    /// the name or not
    /// (`install-if/a-dependency-required-outside-the-condition-answers-a-name-it-names`),
    /// and the walk goes only through the choices: a candidate not chosen
    /// and a package whose condition does not hold lead nowhere
    /// (`install-if/a-dependency-reached-only-through-a-candidate-not-chosen-does-not-answer-a-name-the-condition-names`,
    /// `install-if/a-dependency-reached-through-a-condition-that-never-holds-does-not-answer-a-name-another-condition-names`,
    /// `install-if/a-dependency-of-a-package-reached-as-a-candidate-not-chosen-does-not-answer-a-name-its-condition-names`).
    fn aside_through_conditions(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        package: PackageId,
        steps: &[Step],
        name: NameId,
    ) -> Work<bool> {
        if self.set_aside(requested, steps, name)? {
            return Ok(true);
        }
        for held in self.universe.package(package).holds() {
            if held != name && self.set_aside(requested, steps, held)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the choices for `steps` are set aside for `name` because the
    /// walk that counted them, from the request through the choices the
    /// pass before ended with, reaches none of them but through `name`
    /// itself: never taking a package for `name`, it reaches none
    /// (`decision-order/a-choice-the-walk-reaches-only-through-a-name-does-not-answer-it`,
    /// `decision-order/a-choice-the-walk-reaches-only-through-a-name-does-not-keep-its-best-candidate-from-fitting`,
    /// `decision-order/a-choice-the-walk-reaches-only-through-a-name-does-not-override-its-choice`).
    /// Such a choice would steer `name` only because `name`'s own choice
    /// leads to it. The first pass, which counts every step, sets nothing
    /// aside.
    fn aside_through_name(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        steps: &[Step],
        name: NameId,
    ) -> Work<bool> {
        let Some(before) = &self.before else {
            return Ok(false);
        };
        if steps.is_empty() {
            return Ok(false);
        }
        if !self.around.borrow().contains_key(&name) {
            // A search back from each name the choice is for settles most
            // cases without walking all the request reaches.
            let mut settled = true;
            for &step in steps {
                let Step::Name(chosen_for) = step else {
                    settled = false;
                    continue;
                };
                match self.reached_back_over(before, requested, chosen_for, Some(name))? {
                    Some(true) => return Ok(false),
                    Some(false) => {}
                    None => settled = false,
                }
            }
            if settled {
                return Ok(true);
            }
            let reached =
                self.reached_over(before, requested.keys().copied(), Walk::Avoiding(name))?;
            self.around.borrow_mut().insert(name, reached);
        }
        self.spend(steps.len())?;
        Ok(self
            .around
            .borrow()
            .get(&name)
            .is_some_and(|reached| !steps.iter().any(|step| reached.contains(step))))
    }

    /// Whether each dependency of `candidate` that it does not answer
    /// itself admits the choice made for the name it names, where one is
    /// made. A candidate that fits in place of a choice the walk reaches only
    /// through the name must
    /// (`decision-order/a-candidate-whose-dependency-refuses-a-choice-does-not-replace-a-choice-reached-only-through-the-name`,
    /// `decision-order/a-candidate-answering-its-own-dependency-replaces-a-choice-reached-only-through-the-name`).
    fn admits_choices(&self, candidate: PackageId) -> Work<bool> {
        let depends = &self.universe.package(candidate).depends;
        self.spend(depends.len())?;
        for &(needed, entry) in depends {
            if self.answers(candidate, needed, entry)? {
                continue;
            }
            if let Some(&chosen) = self.by_step.get(&Step::Name(needed))
                && !self.answers(chosen, needed, entry)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether the choices for `steps` are set aside for `name`: the walk
    /// that counted them, from the request through the choices the pass
    /// before ended with, reaches none of them without entering a package
    /// whose condition names `name` ([`Walk::Outside`]). It reached each,
    /// as this pass chooses only for the steps it reached, so it reached
    /// them only through such packages. Nor does the walk through the
    /// choices as they stand, which may differ: `name`'s own choice, say,
    /// may lead to them. The first pass, which counts every step, sets
    /// nothing aside: no walk has said yet what the choices reach.
    fn set_aside(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        steps: &[Step],
        name: NameId,
    ) -> Work<bool> {
        let Some(before) = &self.before else {
            return Ok(false);
        };
        if steps.is_empty() || self.universe.name(name).triggers.is_empty() {
            return Ok(false);
        }
        if !self.outside.borrow().contains_key(&name) {
            // Where the pass before chose no such package for its turn, its
            // walk kept out of none, and reached every step counted.
            let triggers = &self.universe.name(name).triggers;
            self.spend(triggers.len())?;
            let entered = triggers
                .iter()
                .any(|&trigger| before.contains_key(&Step::Turn(trigger)));
            let reached = if entered {
                Some(self.reached_over(before, requested.keys().copied(), Walk::Outside(name))?)
            } else {
                None
            };
            self.outside.borrow_mut().insert(name, reached);
        }
        let reached_before = self.outside.borrow().get(&name).is_none_or(|reached| {
            reached
                .as_ref()
                .is_none_or(|reached| steps.iter().any(|step| reached.contains(step)))
        });
        if reached_before {
            return Ok(false);
        }
        let mut now = None;
        for &step in steps {
            if let Step::Name(chosen_for) = step {
                // Names alone lead to it, which enter no condition; or
                // nothing does, and no walk reaches it.
                match self.reached_back(requested, chosen_for, None)? {
                    Some(true) => return Ok(false),
                    Some(false) => continue,
                    None => {}
                }
            }
            if now.is_none() {
                now = Some(self.reached_from(requested.keys().copied(), Walk::Outside(name))?);
            }
            if now.as_ref().is_some_and(|reached| reached.contains(&step)) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether `walk` keeps out of `turn`.
    fn keeps_out(&self, walk: Walk, turn: PackageId) -> Work<bool> {
        let Walk::Outside(name) = walk else {
            return Ok(false);
        };
        let condition = &self.universe.package(turn).condition;
        self.spend(condition.len())?;
        Ok(condition.iter().any(|&(named, _)| named == name))
    }

    /// What a search back from `name` settles of whether the walk from
    /// `requested`'s names through the choices, never entering `avoid`
    /// where there is one ([`Choices::reached_from`]), reaches `name`,
    /// without walking all the request reaches. `Some(true)` where names
    /// alone lead to it from the request: the walk follows every name it
    /// reaches before any package's condition. `Some(false)` where nothing
    /// leads to it, even taking the condition of every chosen turn to hold
    /// that a package leading on could complete. `None` where only such a
    /// turn could lead to it, which only the walk settles.
    fn reached_back(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        name: NameId,
        avoid: Option<NameId>,
    ) -> Work<Option<bool>> {
        self.reached_back_over(&self.by_step, requested, name, avoid)
    }

    /// What a search back from `name` settles of whether the walk through
    /// `choices` reaches it, as [`Choices::reached_back`] through the
    /// choices made.
    fn reached_back_over(
        &self,
        choices: &BTreeMap<Step, PackageId>,
        requested: &BTreeMap<NameId, &Dependency>,
        name: NameId,
        avoid: Option<NameId>,
    ) -> Work<Option<bool>> {
        let universe = self.universe;
        let mut seen: BTreeSet<NameId> = BTreeSet::new();
        let mut looked: BTreeSet<PackageId> = BTreeSet::new();
        // A package leads on where the walk takes it for a name, or reaches
        // it as a chosen turn: the names it is taken for are searched back
        // from, and a turn's later, once names alone have led nowhere.
        let mut look =
            |package: PackageId, stack: &mut Vec<NameId>, turns: &mut Vec<PackageId>| -> Work<()> {
                self.spend(1)?;
                if looked.insert(package) {
                    let provides = &universe.package(package).provides;
                    self.spend(provides.len())?;
                    for &(provided, _) in provides {
                        if self.taken_in(choices, provided)? == Some(package) {
                            stack.push(provided);
                        }
                    }
                    if choices.contains_key(&Step::Turn(package)) {
                        turns.push(package);
                    }
                }
                Ok(())
            };
        let mut stack = vec![name];
        let mut turns: Vec<PackageId> = Vec::new();
        let mut alone = true;
        loop {
            while let Some(current) = stack.pop() {
                self.spend(1)?;
                if Some(current) == avoid || !seen.insert(current) {
                    continue;
                }
                if requested.contains_key(&current) {
                    return Ok(alone.then_some(true));
                }
                let dependents = universe.name(current);
                self.spend(dependents.dependents.len())?;
                for package in dependents.dependent_packages() {
                    look(package, &mut stack, &mut turns)?;
                }
            }
            if turns.is_empty() {
                return Ok(Some(false));
            }
            // A chosen turn is reached once a package reached answers each
            // entry of its condition that is not a `!` entry: the search goes
            // on from every package that could.
            alone = false;
            for turn in core::mem::take(&mut turns) {
                let condition = &universe.package(turn).condition;
                self.spend(condition.len())?;
                if condition.iter().all(|(_, entry)| entry.is_conflict()) {
                    return Ok(None);
                }
                for &(named, entry) in condition.iter().filter(|(_, entry)| !entry.is_conflict()) {
                    self.spend(universe.name(named).providers.len())?;
                    for (provider, _) in universe.admitted(named, Some(entry)) {
                        look(provider, &mut stack, &mut turns)?;
                    }
                }
            }
        }
    }

    /// The steps a walk from `roots` reaches through the choices, as
    /// [`Choices::reached`], going where `walk` says.
    fn reached_from(
        &self,
        roots: impl IntoIterator<Item = NameId>,
        walk: Walk,
    ) -> Work<BTreeSet<Step>> {
        self.reached_over(&self.by_step, roots, walk)
    }

    /// The steps a walk from `roots` reaches through `choices`, as
    /// [`Choices::reached_from`] through the choices made.
    fn reached_over(
        &self,
        choices: &BTreeMap<Step, PackageId>,
        roots: impl IntoIterator<Item = NameId>,
        walk: Walk,
    ) -> Work<BTreeSet<Step>> {
        let universe = self.universe;
        let mut reached: BTreeSet<Step> = BTreeSet::new();
        let mut live: BTreeSet<PackageId> = BTreeSet::new();
        // The packages reached, by each name they provide: only a candidate
        // for a condition entry's name answers it, so the walk looks for an
        // answer among that name's alone.
        let mut providing: BTreeMap<NameId, BTreeSet<PackageId>> = BTreeMap::new();
        let add_live = |package: PackageId,
                        live: &mut BTreeSet<PackageId>,
                        providing: &mut BTreeMap<NameId, BTreeSet<PackageId>>|
         -> Work<()> {
            if live.insert(package) {
                let provides = &universe.package(package).provides;
                self.spend(provides.len())?;
                for &(provided, _) in provides {
                    providing.entry(provided).or_default().insert(package);
                }
            }
            Ok(())
        };
        let mut stack: Vec<NameId> = roots.into_iter().collect();
        let depends = |package: PackageId| -> Work<_> {
            let depends = &universe.package(package).depends;
            self.spend(depends.len())?;
            Ok(depends.iter().map(|&(needed, _)| needed))
        };
        loop {
            while let Some(name) = stack.pop() {
                self.spend(1)?;
                if walk == Walk::Avoiding(name) || !reached.insert(Step::Name(name)) {
                    continue;
                }
                if let Some(chosen) = self.taken_in(choices, name)? {
                    add_live(chosen, &mut live, &mut providing)?;
                    stack.extend(depends(chosen)?);
                }
            }
            self.spend(choices.len())?;
            for (&step, &package) in choices {
                if !matches!(step, Step::Turn(_))
                    || reached.contains(&step)
                    || self.keeps_out(walk, package)?
                {
                    continue;
                }
                let mut completed = true;
                for &(name, entry) in &universe.package(package).condition {
                    self.spend(1)?;
                    if entry.is_conflict() {
                        continue;
                    }
                    let mut answered = false;
                    for &other in providing.get(&name).into_iter().flatten() {
                        if self.answers(other, name, entry)? {
                            answered = true;
                            break;
                        }
                    }
                    if !answered {
                        completed = false;
                        break;
                    }
                }
                if completed {
                    reached.insert(step);
                    add_live(package, &mut live, &mut providing)?;
                    // A name the condition names, the packages completing it
                    // answer already: the walk does not go on to it.
                    let condition = &universe.package(package).condition;
                    stack.extend(depends(package)?.filter(|&needed| {
                        !condition
                            .iter()
                            .any(|&(named, entry)| named == needed && !entry.is_conflict())
                    }));
                }
            }
            if stack.is_empty() {
                return Ok(reached);
            }
        }
    }

    /// Whether `package` is a candidate for `name` that `entry` admits
    /// ([`Universe::answers`]).
    fn answers(&self, package: PackageId, name: NameId, entry: &Dependency) -> Work<bool> {
        let universe = self.universe;
        let probes = universe.package(package).candidacy_probes();
        self.spend(probes.saturating_add(1))?;
        Ok(universe.answers(package, name, Some(entry)))
    }

    /// Whether `a` and `b` hold a name against each other
    /// ([`Universe::holds_against`]), a step for each name of either.
    fn holds_against(&self, a: PackageId, b: PackageId) -> Work<bool> {
        let universe = self.universe;
        let (a_provides, b_provides) = (
            universe.package(a).provides.len(),
            universe.package(b).provides.len(),
        );
        self.spend(a_provides.saturating_add(b_provides))?;
        Ok(universe.holds_against(a, b))
    }

    /// Whether a `!` entry of `by` forbids `package`.
    fn forbids(&self, by: PackageId, package: PackageId) -> Work<bool> {
        let universe = self.universe;
        let conflicts = &universe.package(by).conflicts;
        let probes = universe.package(package).candidacy_probes();
        self.spend(conflicts.len().saturating_mul(probes.saturating_add(1)))?;
        Ok(by != package
            && conflicts
                .iter()
                .any(|&(name, entry)| universe.answers(package, name, Some(entry))))
    }

    /// Whether `a` and `b` may both be installed: neither holds a name the
    /// other provides, and neither forbids the other.
    fn compatible(&self, a: PackageId, b: PackageId) -> Work<bool> {
        Ok(
            a == b
                || (!self.holds_against(a, b)? && !self.forbids(a, b)? && !self.forbids(b, a)?),
        )
    }

    /// Whether the choice of `chosen` for `earlier` stands against an
    /// override by the choice for `by`. A name some package carries that
    /// the request or the world names keeps a package its entry admits
    /// against a turn and against a name packages only provide
    /// (`decision-order/a-requested-name-some-package-carries-keeps-its-choice-against-a-provided-name`,
    /// `install-if/a-requested-name-some-package-carries-keeps-its-choice-against-a-turn`).
    /// A carried name's choice still overrides it
    /// (`decision-order/a-requested-name-some-package-carries-follows-a-carried-name`),
    /// and so does any choice where the entry does not admit it
    /// (`decision-order/a-requested-name-some-package-carries-is-steered-from-a-package-it-does-not-admit`).
    fn stands(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        earlier: Step,
        chosen: PackageId,
        by: Step,
    ) -> Work<bool> {
        let universe = self.universe;
        let Step::Name(name) = earlier else {
            return Ok(false);
        };
        let Some(&entry) = requested.get(&name) else {
            return Ok(false);
        };
        let by_carried = matches!(by, Step::Name(by) if universe.name(by).real);
        Ok(universe.name(name).real && !by_carried && self.answers(chosen, name, entry)?)
    }

    /// Whether the choice for `step` may override the choice for `earlier`:
    /// not where it is set aside for `earlier`'s name, through conditions
    /// ([`Choices::set_aside`])
    /// (`install-if/a-package-s-dependency-does-not-override-the-choice-of-a-name-its-condition-names`)
    /// or through the name itself ([`Choices::aside_through_name`])
    /// (`decision-order/a-choice-the-walk-reaches-only-through-a-name-does-not-override-its-choice`).
    fn overrides(
        &self,
        requested: &BTreeMap<NameId, &Dependency>,
        step: Step,
        earlier: Step,
    ) -> Work<bool> {
        let Step::Name(name) = earlier else {
            return Ok(true);
        };
        Ok(!self.set_aside(requested, &[step], name)?
            && !self.aside_through_name(requested, &[step], name)?)
    }

    /// Whether `package` is a candidate for a name the condition of the
    /// turn `step` states: a package chosen for its turn overrides no
    /// choice that completes its condition
    /// (`install-if/a-package-whose-condition-holds-does-not-steer-the-choice-completing-it`).
    fn completes(&self, package: PackageId, step: Step) -> Work<bool> {
        let universe = self.universe;
        let Step::Turn(turn) = step else {
            return Ok(false);
        };
        let condition = &universe.package(turn).condition;
        let probes = universe.package(package).candidacy_probes();
        self.spend(condition.len().saturating_mul(probes.saturating_add(1)))?;
        Ok(condition
            .iter()
            .any(|&(name, _)| universe.package(package).candidacy(name).is_some()))
    }
}

/// Where a walk through the choices ([`Choices::reached_from`]) goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Walk {
    /// Wherever the choices lead.
    Choices,
    /// Wherever the choices lead but into the name: it takes no package
    /// for it.
    Avoiding(NameId),
    /// Wherever the choices lead but into a package whose condition names
    /// the name.
    Outside(NameId),
}

/// Which index an entry of a chosen package goes in.
#[derive(Debug, Clone, Copy)]
enum Index {
    Held,
    Provided,
    Forbidding,
}

/// The names `roots` reach through dependency entries alone, every
/// candidate's, and not through a condition, with the work it took: each
/// package and entry looked at. None where that passes `left`.
fn by_dependency(
    universe: &Universe<'_>,
    roots: impl IntoIterator<Item = NameId>,
    left: usize,
) -> Option<(BTreeSet<NameId>, usize)> {
    let mut work: usize = 0;
    let mut reached: BTreeSet<NameId> = BTreeSet::new();
    let mut stack: Vec<NameId> = Vec::new();
    for root in roots {
        if reached.insert(root) {
            stack.push(root);
        }
    }
    while let Some(name) = stack.pop() {
        for &(package, _) in &universe.name(name).providers {
            let depends = &universe.package(package).depends;
            work = work.checked_add(depends.len().saturating_add(1))?;
            if work > left {
                return None;
            }
            for &(needed, _) in depends {
                if reached.insert(needed) {
                    stack.push(needed);
                }
            }
        }
    }
    Some((reached, work))
}
