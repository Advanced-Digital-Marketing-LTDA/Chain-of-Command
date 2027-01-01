//! The list itself: what the rules say should lead to what.

use super::{Expected, Level};
use crate::trace::Happening;
use crate::{Claim, Command, FightResult, Good, Move, Punishment, Task, What, Who};

/// "Company: a commander refuses an Order > Company: their Standing changes" as one link.
macro_rules! links {
    ($($from:ident: $cause:literal ($is_cause:expr) => $to:ident: $effect:literal ($is_effect:expr);)*) => {
        &[$(Expected {
            from: Level::$from,
            to: Level::$to,
            cause: $cause,
            effect: $effect,
            is_cause: $is_cause,
            is_effect: $is_effect,
        }),*]
    };
}

macro_rules! is {
    ($($what:pat_param)|+ $(if $guard:expr)?) => {
        |event: &Happening| matches!(event.what, $($what)|+ $(if $guard)?)
    };
}

fn loses_men(event: &Happening) -> bool {
    matches!(event.what, What::Fares { men: ..0, .. })
}

fn gets_men(event: &Happening) -> bool {
    matches!(event.what, What::Fares { men: 1.., .. })
}

fn loses_tanks(event: &Happening) -> bool {
    matches!(event.what, What::Fares { tanks: ..0, .. })
}

fn gets_tanks(event: &Happening) -> bool {
    matches!(event.what, What::Fares { tanks: 1.., .. })
}

fn loses_morale(event: &Happening) -> bool {
    matches!(event.what, What::Fares { morale, .. } if morale < 0.0)
}

fn gains_morale(event: &Happening) -> bool {
    matches!(event.what, What::Fares { morale, .. } if morale > 0.0)
}

fn fares(event: &Happening) -> bool {
    matches!(event.what, What::Fares { .. })
}

fn is_a_lie(event: &Happening) -> bool {
    matches!(event.what, What::Writes { is_lie: true, .. })
}

fn is_a_sighting(event: &Happening) -> bool {
    matches!(event.what, What::ReportArrives(_, claim) if claim.sighting().is_some())
}

pub(super) static LINKS: &[Expected] = links![
    General: "sends an Order to a company" (is!(What::Orders(Who::Company(_), _))) => Company: "the Order arrives" (is!(What::OrderArrives(_)));
    General: "sends an Order to a company" (is!(What::Orders(Who::Company(_), _))) => Company: "a Runner takes it, because nothing else gets there" (is!(What::OrderGoesByRunner(_)));
    General: "sends an Order to a platoon" (is!(What::Orders(Who::Platoon(..), _))) => Platoon: "the Order arrives" (is!(What::OrderArrives(_)));
    General: "sends an Order to a platoon" (is!(What::Orders(Who::Platoon(..), _))) => Platoon: "a Runner takes it, because nothing else gets there" (is!(What::OrderGoesByRunner(_)));
    General: "calls for shells" (is!(What::CallsShells(_))) => General: "the guns fire" (is!(What::GunsFire(_)));
    General: "the guns fire" (is!(What::GunsFire(_))) => Soviets: "lose men" (loses_men);
    General: "the guns fire" (is!(What::GunsFire(_))) => Soviets: "lose Morale" (loses_morale);
    General: "the guns fire" (is!(What::GunsFire(_))) => Soviets: "tanks that are cut off are given up" (loses_tanks);
    General: "the guns fire" (is!(What::GunsFire(_))) => Platoon: "loses men or Morale to its own guns" (fares);
    General: "the guns fire" (is!(What::GunsFire(_))) => Squad: "loses men or Morale to its own guns" (fares);
    General: "the guns fire" (is!(What::GunsFire(_))) => Platoon: "a wire is cut by its own guns" (is!(What::WireIsCut));
    General: "the guns fire" (is!(What::GunsFire(_))) => General: "a truck with new shells is loaded" (is!(What::TruckIsLoaded { to: None, .. }));
    General: "the guns get shells" (is!(What::GunsAreSupplied(_))) => General: "the guns fire" (is!(What::GunsFire(_)));
    General: "sends engineers" (is!(What::SendsEngineers(_))) => Company: "the engineers arrive" (is!(What::EngineersArrive));
    General: "sends engineers" (is!(What::SendsEngineers(_))) => Platoon: "the engineers arrive" (is!(What::EngineersArrive));
    General: "sends a radio or its man" (is!(What::SendsRadio(..))) => Company: "the radio works again" (is!(What::RadioWorks));
    General: "sends a radio or its man" (is!(What::SendsRadio(..))) => Platoon: "the radio works again" (is!(What::RadioWorks));
    General: "sends the reserve" (is!(What::SendsTheReserve(_))) => Platoon: "new men arrive" (is!(What::IsSupplied { .. }));
    General: "gives a company priority" (is!(What::Prioritises(..))) => General: "a truck for it is loaded" (is!(What::TruckIsLoaded { .. }));
    General: "removes or executes a commander" (is!(What::Punishes(Who::Company(_), _))) => Company: "every commander is more afraid" (is!(What::Fears(before, now) if now > before));
    General: "removes or executes a commander" (is!(What::Punishes(Who::Company(_), _))) => Company: "commanders trust the Branch General less" (is!(What::Trusts(before, now) if now < before));
    General: "removes or executes a commander" (is!(What::Punishes(Who::Company(_), _))) => Company: "a Replacement takes over" (is!(What::ReplacementArrives));
    General: "removes or executes a commander" (is!(What::Punishes(Who::Company(_), _))) => Company: "the company obeys what its commander refused" (is!(What::Obeys(_)));
    General: "executes a commander who did nothing wrong" (is!(What::Punishes(Who::Company(_), Punishment::Execution))) => General: "their own Standing falls" (is!(What::Stands(before, now) if now < before));
    General: "reads a Report" (is!(What::ReportArrives(..))) => General: "sends an Order" (is!(What::Orders(..)));
    General: "reads of enemies" (is_a_sighting) => General: "calls for shells" (is!(What::CallsShells(_)));
    General: "reads that a wire is cut" (is!(What::ReportArrives(_, Claim::NeedEngineers))) => General: "sends engineers" (is!(What::SendsEngineers(_)));
    General: "reads that a radio is lost" (is!(What::ReportArrives(_, Claim::NeedRadio(_)))) => General: "sends a radio or its man" (is!(What::SendsRadio(..)));
    General: "reads that a company runs short" (is!(What::ReportArrives(_, Claim::NeedSupplies))) => General: "gives it priority" (is!(What::Prioritises(..)));
    General: "reads that a platoon needs help" (is!(What::ReportArrives(Who::Platoon(..), Claim::NeedHelp))) => General: "sends the reserve" (is!(What::SendsTheReserve(_)));
    General: "reads a Report" (is!(What::ReportArrives(..))) => General: "a truck for that company is loaded" (is!(What::TruckIsLoaded { .. }));
    General: "reads a Report" (is!(What::ReportArrives(..))) => General: "finds out that it was a lie" (is!(What::CatchesALie(_)));
    General: "reads a Report" (is!(What::ReportArrives(..))) => Company: "no truck gets through" (is!(What::NoWayThrough));
    General: "finds out about a lie" (is!(What::CatchesALie(_))) => Platoon: "its leader's Standing falls" (is!(What::Stands(before, now) if now < before));
    General: "the day ends" (is!(What::DayEnds(_))) => General: "their Standing changes" (is!(What::Stands(..)));
    General: "the day ends" (is!(What::DayEnds(_))) => Company: "its commander's Trust changes" (is!(What::Trusts(..)));
    General: "the day ends" (is!(What::DayEnds(_))) => Company: "its commander's Standing changes" (is!(What::Stands(..)));
    General: "the day ends" (is!(What::DayEnds(_))) => Platoon: "its leader's Standing changes" (is!(What::Stands(..)));
    General: "the day ends" (is!(What::DayEnds(_))) => Squad: "its leader's Standing changes" (is!(What::Stands(..)));
    General: "the day ends" (is!(What::DayEnds(_))) => General: "a side wins" (is!(What::Wins(..)));
    General: "the day ends" (is!(What::DayEnds(_))) => General: "the next day begins" (is!(What::DayBegins));
    General: "a side wins" (is!(What::Wins(..))) => General: "their Standing changes" (is!(What::Stands(..)));
    General: "a day begins" (is!(What::DayBegins)) => General: "the depots are filled" (is!(What::DepotsAreFilled { .. }));
    General: "a day begins" (is!(What::DayBegins)) => General: "sends the day's Orders" (is!(What::Orders(..)));
    General: "a day begins" (is!(What::DayBegins)) => General: "resets who has priority" (is!(What::Prioritises(..)));
    General: "a day begins" (is!(What::DayBegins)) => General: "the day ends" (is!(What::DayEnds(_)));
    General: "a day begins" (is!(What::DayBegins)) => SovietCommander: "makes a plan" (is!(What::Plans));
    General: "a day begins" (is!(What::DayBegins)) => Platoon: "its men trust their leader differently" (is!(What::Trusts(..)));
    General: "the depots are filled" (is!(What::DepotsAreFilled { .. })) => General: "a truck is loaded" (is!(What::TruckIsLoaded { .. }));
    General: "loses a depot" (is!(What::DepotIsLost(..))) => General: "the trucks there are lost" (is!(What::TruckIsLost(_)));
    General: "a truck is loaded" (is!(What::TruckIsLoaded { .. })) => Company: "gets supplies" (is!(What::IsSupplied { .. }));
    General: "a truck is loaded" (is!(What::TruckIsLoaded { .. })) => General: "the guns get shells" (is!(What::GunsAreSupplied(_)));
    General: "a truck is loaded" (is!(What::TruckIsLoaded { .. })) => General: "the truck is lost" (is!(What::TruckIsLost(_)));
    General: "a truck is lost" (is!(What::TruckIsLost(_))) => Company: "runs short" (is!(What::RunsShort(_)));
    General: "the War begins" (is!(What::Begins)) => SovietCommander: "makes a plan" (is!(What::Plans));
    General: "the War begins" (is!(What::Begins)) => General: "sends the first Orders" (is!(What::Orders(..)));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Company: "reaches the place" (is!(What::Arrives));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Company: "its commander refuses" (is!(What::Refuses(_)));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Company: "goes back" (is!(What::Withdraws { .. }));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Company: "confirms it" (is!(What::Writes { claim: Claim::Received(_), .. }));
    Company: "an Order for a Patrol arrives" (is!(What::OrderArrives(Task::Patrol(_)))) => Company: "sends a Patrol" (is!(What::SendsAPatrol(_)));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Platoon: "attacks" (is!(What::Attacks(_)));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Platoon: "is attacked where it was sent" (is!(What::IsAttacked { .. }));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Platoon: "takes a Strategic Point" (is!(What::TakesPoint(..)));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Company: "passes it on to the player's platoon" (is!(What::Orders(Who::Platoon(..), _)));
    Company: "passes on an Order" (is!(What::Orders(..))) => Platoon: "the Order arrives" (is!(What::OrderArrives(_)));
    Company: "passes on an Order" (is!(What::Orders(..))) => Platoon: "a Runner takes it, because nothing else gets there" (is!(What::OrderGoesByRunner(_)));
    Company: "a Runner takes an Order" (is!(What::OrderGoesByRunner(_))) => Company: "the Order arrives" (is!(What::OrderArrives(_)));
    Company: "a Runner takes an Order" (is!(What::OrderGoesByRunner(_))) => Company: "the Order is lost" (is!(What::OrderIsLost(_)));
    Company: "its commander refuses" (is!(What::Refuses(_))) => Company: "the commander's Standing falls" (is!(What::Stands(before, now) if now < before));
    Company: "its commander refuses" (is!(What::Refuses(_))) => Company: "the company obeys once they are punished" (is!(What::Obeys(_)));
    Company: "its commander lies" (is_a_lie) => Company: "the commander's Standing falls" (is!(What::Stands(before, now) if now < before));
    Company: "goes back without an Order" (is!(What::Withdraws { is_ordered: false })) => Company: "the commander's Standing falls" (is!(What::Stands(before, now) if now < before));
    Company: "its commander's Standing falls" (is!(What::Stands(before, now) if now < before)) => General: "removes them" (is!(What::Punishes(..)));
    Company: "goes back" (is!(What::Withdraws { .. })) => Company: "writes about it" (is!(What::Writes { .. }));
    Company: "goes back" (is!(What::Withdraws { .. })) => Company: "reaches the place" (is!(What::Arrives));
    Company: "goes back" (is!(What::Withdraws { .. })) => Platoon: "is attacked where it went" (is!(What::IsAttacked { .. }));
    Company: "goes back" (is!(What::Withdraws { .. })) => Company: "tells the player's platoon to go back" (is!(What::Orders(..)));
    Company: "reaches a place" (is!(What::Arrives)) => Company: "writes about it" (is!(What::Writes { .. }));
    Company: "writes a Report" (is!(What::Writes { .. })) => General: "reads it" (is!(What::ReportArrives(..)));
    Company: "writes a Report" (is!(What::Writes { .. })) => Company: "the Report is lost" (is!(What::ReportIsLost(_)));
    Company: "sends a Runner with a Report" (is!(What::Writes { .. })) => Platoon: "loses a man for it" (loses_men);
    Company: "its commander trusts the Branch General less" (is!(What::Trusts(before, now) if now < before)) => Company: "refuses an Order" (is!(What::Refuses(_)));
    Company: "its commander's Trust changes" (is!(What::Trusts(..))) => Platoon: "its Morale at rest changes" (fares);
    Company: "its commander is more afraid" (is!(What::Fears(before, now) if now > before)) => Company: "lies in a Report" (is_a_lie);
    Company: "its commander is more afraid" (is!(What::Fears(before, now) if now > before)) => Platoon: "men run later, but more at once" (is!(What::MenRun(_) | What::Runs));
    Company: "a wire is cut" (is!(What::WireIsCut)) => Company: "its Reports go by Runner" (is!(What::Writes { .. }));
    Company: "a wire is cut" (is!(What::WireIsCut)) => Company: "its Orders come by Runner" (is!(What::OrderGoesByRunner(_)));
    Company: "a wire is cut" (is!(What::WireIsCut)) => Company: "it is mended" (is!(What::WireIsMended));
    Company: "its radio is lost" (is!(What::RadioIsLost)) => Company: "its Reports go by Runner" (is!(What::Writes { .. }));
    Company: "its radio is lost" (is!(What::RadioIsLost)) => Company: "its Orders come by Runner" (is!(What::OrderGoesByRunner(_)));
    Company: "its radio is lost" (is!(What::RadioIsLost)) => Company: "it works again" (is!(What::RadioWorks));
    Company: "engineers arrive" (is!(What::EngineersArrive)) => Company: "the wire is mended" (is!(What::WireIsMended));
    Company: "engineers arrive" (is!(What::EngineersArrive)) => Company: "a bunker is rebuilt" (is!(What::BunkerIsRebuilt));
    Company: "engineers arrive" (is!(What::EngineersArrive)) => Company: "they go back once nothing is left to repair" (is!(What::EngineersGoBack));
    Company: "a bunker is rebuilt" (is!(What::BunkerIsRebuilt)) => Company: "the engineers go back" (is!(What::EngineersGoBack));
    Company: "the wire is mended" (is!(What::WireIsMended)) => Company: "the engineers go back" (is!(What::EngineersGoBack));
    Company: "sends a Patrol" (is!(What::SendsAPatrol(_))) => Company: "writes what it saw" (is!(What::Writes { .. }));
    Company: "sends a Patrol" (is!(What::SendsAPatrol(_))) => Company: "raids Soviets who rest" (is!(What::PatrolRaids(_)));
    Company: "sends a Patrol" (is!(What::SendsAPatrol(_))) => Company: "the Patrol is caught" (is!(What::PatrolIsCaught(_)));
    Company: "sends a Patrol" (is!(What::SendsAPatrol(_))) => Platoon: "gives men for it, and gets them back" (fares);
    Company: "its Patrol raids Soviets" (is!(What::PatrolRaids(_))) => Soviets: "lose men" (loses_men);
    Company: "its Patrol raids Soviets" (is!(What::PatrolRaids(_))) => Soviets: "lose Morale" (loses_morale);
    Company: "its Patrol raids Soviets" (is!(What::PatrolRaids(_))) => Company: "the Patrol is caught" (is!(What::PatrolIsCaught(_)));
    Company: "its Patrol raids Soviets or is caught" (is!(What::PatrolRaids(_) | What::PatrolIsCaught(_))) => Company: "writes about it" (is!(What::Writes { .. }));
    Company: "its Patrol raids Soviets or is caught" (is!(What::PatrolRaids(_) | What::PatrolIsCaught(_))) => Platoon: "gets back those who are left" (gets_men);
    Company: "gets supplies" (is!(What::IsSupplied { .. })) => Platoon: "gets new men" (gets_men);
    Company: "gets supplies" (is!(What::IsSupplied { .. })) => Platoon: "the player's platoon gets new men" (is!(What::IsSupplied { .. }));
    Company: "gets supplies" (is!(What::IsSupplied { .. })) => Company: "has enough again" (is!(What::HasEnough(_)));
    Company: "gets supplies" (is!(What::IsSupplied { .. })) => Company: "runs short later" (is!(What::RunsShort(_)));
    Company: "gets supplies" (is!(What::IsSupplied { .. })) => Company: "is less hungry or cold" (is!(What::Comfort(before, now) if now > before));
    Company: "no truck gets through" (is!(What::NoWayThrough)) => Company: "runs short" (is!(What::RunsShort(_)));
    Company: "runs short" (is!(What::RunsShort(_))) => Company: "asks for supplies" (is!(What::Writes { .. }));
    Company: "runs short of food or winter equipment" (is!(What::RunsShort(Good::Food | Good::Winter))) => Company: "is hungry or cold" (is!(What::Comfort(..)));
    Company: "runs short of rounds" (is!(What::RunsShort(Good::Ammunition))) => Platoon: "its fight ends another way" (is!(What::FightEnds(_)));
    Company: "runs short" (is!(What::RunsShort(_))) => Company: "has enough again" (is!(What::HasEnough(_)));
    Company: "is hungry or cold" (is!(What::Comfort(before, now) if now < before)) => Platoon: "loses Morale" (loses_morale);
    Company: "is still hungry or cold" (is!(What::Comfort(_, now) if now < 100)) => Platoon: "men fall sick" (loses_men);
    Company: "is fed and warm again" (is!(What::Comfort(before, now) if now > before)) => Platoon: "gains Morale" (gains_morale);
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "loses men" (loses_men);
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "loses Morale" (loses_morale);
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Soviets: "lose men" (loses_men);
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Soviets: "lose tanks" (loses_tanks);
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Soviets: "lose Morale" (loses_morale);
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Squad: "loses men or Morale" (fares);
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Squad: "runs" (is!(What::Runs));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "a bunker is lost" (is!(What::BunkerIsLost));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Company: "a wire is cut" (is!(What::WireIsCut));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "its own wire is cut" (is!(What::WireIsCut));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "its radio is lost" (is!(What::RadioIsLost));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "its leader falls" (is!(What::LeaderFalls));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Company: "runs short of rounds" (is!(What::RunsShort(Good::Ammunition)));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "the fight ends" (is!(What::FightEnds(_)));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Soviets: "their tanks shell it" (is!(What::TanksShell(_)));
    Platoon: "attacks" (is!(What::Attacks(_))) => Soviets: "lose men or Morale" (fares);
    Platoon: "attacks" (is!(What::Attacks(_))) => Platoon: "loses men or Morale" (fares);
    Platoon: "attacks" (is!(What::Attacks(_))) => Platoon: "the fight ends" (is!(What::FightEnds(_)));
    Platoon: "attacks" (is!(What::Attacks(_))) => Company: "runs short of rounds" (is!(What::RunsShort(Good::Ammunition)));
    Platoon: "attacks" (is!(What::Attacks(_))) => Soviets: "run short of rounds" (is!(What::RunsShort(Good::Ammunition)));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Soviets: "run short of rounds" (is!(What::RunsShort(Good::Ammunition)));
    Platoon: "loses men" (loses_men) => Platoon: "men run" (is!(What::MenRun(_) | What::Runs));
    Platoon: "loses Morale" (loses_morale) => Platoon: "men run" (is!(What::MenRun(_) | What::Runs));
    Platoon: "loses Morale" (loses_morale) => Platoon: "surrenders when it is surrounded" (is!(What::Surrenders(_)));
    Platoon: "loses men" (loses_men) => Company: "goes back without an Order" (is!(What::Withdraws { .. }));
    Platoon: "loses men" (loses_men) => Company: "its commander's Trust changes" (is!(What::Trusts(..)));
    Platoon: "loses men" (loses_men) => Company: "writes how many" (is!(What::Writes { .. }));
    Platoon: "loses men" (loses_men) => Company: "the radio or its man is lost" (is!(What::RadioIsLost));
    Platoon: "loses men" (loses_men) => General: "the day ends worse" (is!(What::DayEnds(_)));
    Platoon: "men run" (is!(What::MenRun(_) | What::Runs)) => Platoon: "fewer are left to fight" (loses_men);
    Platoon: "runs" (is!(What::Runs)) => Platoon: "others in the company lose Morale" (loses_morale);
    Platoon: "runs" (is!(What::Runs)) => Platoon: "the rest of the company runs" (is!(What::Runs));
    Platoon: "runs" (is!(What::Runs)) => Company: "writes about it" (is!(What::Writes { .. }));
    Platoon: "runs" (is!(What::Runs)) => Platoon: "goes back to its post when it is calm" (is!(What::GoesBack));
    Platoon: "surrenders" (is!(What::Surrenders(_))) => Company: "writes about it" (is!(What::Writes { .. }));
    Platoon: "surrenders" (is!(What::Surrenders(_))) => Platoon: "loses its men" (loses_men);
    Platoon: "beats off an attack" (is!(What::FightEnds(FightResult::Won))) => Platoon: "gains Morale" (gains_morale);
    Platoon: "beats off an attack" (is!(What::FightEnds(FightResult::Won))) => Soviets: "retreat" (is!(What::Moves(Move::Retreats, _)));
    Platoon: "beats off an attack" (is!(What::FightEnds(FightResult::Won))) => Soviets: "surrender when they are surrounded" (is!(What::Surrenders(_)));
    Platoon: "beats off an attack" (is!(What::FightEnds(FightResult::Won))) => Soviets: "their tanks go on alone" (is!(What::TanksGoOnFrom(_)));
    Platoon: "beats off an attack" (is!(What::FightEnds(FightResult::Won))) => SovietCommander: "plans something else" (is!(What::Plans));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Company: "writes about it" (is!(What::Writes { .. }));
    Platoon: "loses its position" (is!(What::FightEnds(FightResult::Overrun))) => Platoon: "loses Morale" (loses_morale);
    Platoon: "loses its position" (is!(What::FightEnds(FightResult::Overrun))) => Soviets: "gain Morale" (gains_morale);
    Platoon: "loses its position" (is!(What::FightEnds(FightResult::Overrun))) => Platoon: "surrenders when it is surrounded" (is!(What::Surrenders(_)));
    Platoon: "loses its position" (is!(What::FightEnds(FightResult::Overrun))) => Platoon: "goes back to its post later" (is!(What::GoesBack));
    Platoon: "strikes back at once" (is!(What::FightEnds(FightResult::StrikesBack))) => Platoon: "the second fight ends" (is!(What::FightEnds(_)));
    Platoon: "goes back to its post" (is!(What::GoesBack)) => Platoon: "is attacked there" (is!(What::IsAttacked { .. }));
    Platoon: "loses a bunker" (is!(What::BunkerIsLost)) => Platoon: "the fight ends" (is!(What::FightEnds(_)));
    Platoon: "its anti-tank gun fires" (is!(What::TankGunFires)) => Soviets: "lose tanks" (loses_tanks);
    Platoon: "its anti-tank gun fires" (is!(What::TankGunFires)) => Soviets: "lose men or Morale" (fares);
    Platoon: "its anti-tank gun fires" (is!(What::TankGunFires)) => Platoon: "tanks destroy the gun" (is!(What::TankGunIsLost));
    Platoon: "takes a Strategic Point" (is!(What::TakesPoint(..))) => Platoon: "gains Morale" (gains_morale);
    Platoon: "takes a Strategic Point" (is!(What::TakesPoint(..))) => General: "the depots get a different share" (is!(What::DepotsAreFilled { .. }));
    Platoon: "takes a Strategic Point" (is!(What::TakesPoint(..))) => SovietCommander: "loses a depot" (is!(What::DepotIsLost(..)));
    Platoon: "takes a Strategic Point" (is!(What::TakesPoint(..))) => General: "the day ends another way" (is!(What::DayEnds(_)));
    Platoon: "an Order arrives" (is!(What::OrderArrives(_))) => Platoon: "its leader tells the squads" (is!(What::TellsSquad(_)));
    Platoon: "an Order arrives" (is!(What::OrderArrives(_))) => Platoon: "writes back" (is!(What::Writes { .. }));
    Platoon: "an Order arrives" (is!(What::OrderArrives(_))) => Platoon: "goes back" (is!(What::Withdraws { .. }));
    Platoon: "a Runner takes an Order" (is!(What::OrderGoesByRunner(_))) => Platoon: "the Order arrives" (is!(What::OrderArrives(_)));
    Platoon: "a Runner takes an Order" (is!(What::OrderGoesByRunner(_))) => Platoon: "the Order is lost" (is!(What::OrderIsLost(_)));
    Platoon: "writes a Report" (is!(What::Writes { .. })) => General: "reads it" (is!(What::ReportArrives(..)));
    Platoon: "writes a Report" (is!(What::Writes { .. })) => Platoon: "the Report is lost" (is!(What::ReportIsLost(_)));
    Platoon: "its leader lies" (is_a_lie) => Platoon: "the leader's Standing falls" (is!(What::Stands(before, now) if now < before));
    Platoon: "its leader's Standing falls" (is!(What::Stands(before, now) if now < before)) => General: "punishes them" (is!(What::Punishes(..)));
    Platoon: "its leader commands a squad" (is!(What::Commands(_))) => Squad: "does it" (is!(What::CarriesOut(_)));
    Platoon: "its leader commands a squad" (is!(What::Commands(_))) => Squad: "refuses" (is!(What::Disobeys));
    Platoon: "its leader praises or blames a squad" (is!(What::Commands(Command::Judge(..)))) => Platoon: "the squads trust them differently" (is!(What::Trusts(..)));
    Platoon: "the squads trust their leader less" (is!(What::Trusts(before, now) if now < before)) => Squad: "refuses" (is!(What::Disobeys));
    Platoon: "the squads trust their leader differently" (is!(What::Trusts(..))) => Squad: "its Morale changes" (fares);
    Platoon: "its leader tells a squad something" (is!(What::TellsSquad(_))) => Squad: "the Order arrives" (is!(What::SquadOrderArrives(_)));
    Platoon: "its leader tells a squad something" (is!(What::TellsSquad(_))) => Platoon: "the Runner falls and the Order is lost" (is!(What::SquadOrderIsLost(_)));
    Platoon: "sends a squad more men" (is!(What::SendsTheReserve(_))) => Squad: "gets them" (gets_men);
    Platoon: "reads a squad's Report" (is!(What::ReportArrives(..))) => Platoon: "sends it more men" (is!(What::SendsTheReserve(_)));
    Platoon: "its wire is cut" (is!(What::WireIsCut)) => Platoon: "its messages go by Runner" (is!(What::Writes { .. } | What::OrderGoesByRunner(_)));
    Platoon: "its wire is cut" (is!(What::WireIsCut)) => Platoon: "it is mended" (is!(What::WireIsMended));
    Platoon: "its radio is lost" (is!(What::RadioIsLost)) => Platoon: "its messages go by Runner" (is!(What::Writes { .. } | What::OrderGoesByRunner(_)));
    Platoon: "its radio is lost" (is!(What::RadioIsLost)) => Platoon: "it works again" (is!(What::RadioWorks));
    Platoon: "engineers arrive" (is!(What::EngineersArrive)) => Platoon: "the wire is mended" (is!(What::WireIsMended));
    Platoon: "engineers arrive" (is!(What::EngineersArrive)) => Platoon: "they go back once it is mended" (is!(What::EngineersGoBack));
    Platoon: "its leader falls" (is!(What::LeaderFalls)) => Platoon: "a sergeant takes over" (is!(What::SergeantTakesOver));
    Platoon: "its leader falls" (is!(What::LeaderFalls)) => Platoon: "the player becomes another leader" (is!(What::TakesOver));
    Platoon: "new men arrive" (is!(What::IsSupplied { .. })) => Platoon: "there are more of them" (gets_men);
    Platoon: "new men arrive" (is!(What::IsSupplied { .. })) => Squad: "gets some of them" (gets_men);
    Platoon: "goes back" (is!(What::Withdraws { .. })) => Platoon: "writes about it" (is!(What::Writes { .. }));
    Squad: "loses men" (loses_men) => Platoon: "loses them too" (loses_men);
    Squad: "loses Morale" (loses_morale) => Platoon: "loses Morale too" (loses_morale);
    Squad: "loses men or Morale" (fares) => Squad: "runs" (is!(What::Runs));
    Squad: "loses men or Morale" (fares) => Platoon: "men run" (is!(What::MenRun(_)));
    Squad: "loses men or Morale" (fares) => Platoon: "goes back" (is!(What::Withdraws { .. }));
    Squad: "loses men or Morale" (fares) => Platoon: "writes about it" (is!(What::Writes { .. }));
    Squad: "runs" (is!(What::Runs)) => Platoon: "fewer are left to fight" (fares);
    Squad: "runs" (is!(What::Runs)) => Squad: "its leader's Standing falls" (is!(What::Stands(before, now) if now < before));
    Squad: "an Order arrives" (is!(What::SquadOrderArrives(_))) => Squad: "its leader answers" (is!(What::Answers(_)));
    Squad: "its leader answers" (is!(What::Answers(_))) => Squad: "their Standing changes" (is!(What::Stands(..)));
    Squad: "its leader writes a Report" (is!(What::Writes { .. })) => Platoon: "its leader reads it" (is!(What::ReportArrives(..)));
    Squad: "its leader writes a Report" (is!(What::Writes { .. })) => Squad: "the Report is lost" (is!(What::ReportIsLost(_)));
    Squad: "its leader lies" (is_a_lie) => Squad: "their Standing falls" (is!(What::Stands(before, now) if now < before));
    Squad: "its leader's Standing falls" (is!(What::Stands(before, now) if now < before)) => Platoon: "punishes them" (is!(What::Punishes(..)));
    Squad: "its leader falls" (is!(What::LeaderFalls)) => Squad: "the player becomes another leader" (is!(What::TakesOver));
    Squad: "its leader falls" (is!(What::LeaderFalls)) => Platoon: "the player becomes the leader of a squad elsewhere" (is!(What::TakesOver));
    Squad: "the player takes over there" (is!(What::TakesOver)) => Platoon: "the player goes on in another platoon" (is!(What::TakesOver));
    General: "the War begins" (is!(What::Begins)) => Squad: "its leader sends the player on a job" (is!(What::SendsOnAJob(_)));
    General: "a day begins" (is!(What::DayBegins)) => Squad: "its leader sends the player on a job" (is!(What::SendsOnAJob(_)));
    General: "the War begins" (is!(What::Begins)) => Squad: "their Standing rises" (is!(What::Stands(before, now) if now > before));
    General: "a day begins" (is!(What::DayBegins)) => Squad: "their Standing rises" (is!(What::Stands(before, now) if now > before));
    Squad: "the player does a job" (is!(What::DoesAJob(_))) => Squad: "their Standing rises" (is!(What::Stands(before, now) if now > before));
    Squad: "the player lets a job be" (is!(What::DodgesAJob(_))) => Squad: "their Standing falls" (is!(What::Stands(before, now) if now < before));
    Squad: "the player lets a job be" (is!(What::DodgesAJob(_))) => Platoon: "punishes them" (is!(What::Punishes(..)));
    Squad: "the player leaves the squad" (is!(What::Wanders)) => Squad: "their Standing falls" (is!(What::Stands(before, now) if now < before));
    Squad: "the player leaves the squad" (is!(What::Wanders)) => Platoon: "punishes them" (is!(What::Punishes(..)));
    Squad: "the player runs from the enemy" (is!(What::RunsFromTheEnemy)) => Squad: "their Standing falls" (is!(What::Stands(before, now) if now < before));
    Squad: "the player runs from the enemy" (is!(What::RunsFromTheEnemy)) => Platoon: "punishes them" (is!(What::Punishes(..)));
    SovietCommander: "makes a plan" (is!(What::Plans)) => Soviets: "new ones arrive" (is!(What::Arrives));
    SovietCommander: "makes a plan" (is!(What::Plans)) => Soviets: "move" (is!(What::Moves(..)));
    SovietCommander: "makes a plan" (is!(What::Plans)) => SovietCommander: "their guns fire" (is!(What::SovietGunsFire));
    SovietCommander: "makes a plan" (is!(What::Plans)) => SovietCommander: "a truck with shells is loaded" (is!(What::TruckIsLoaded { .. }));
    SovietCommander: "sends a group to defend a place" (is!(What::Sends(..))) => Soviets: "go there" (is!(What::Moves(..)));
    SovietCommander: "the guns get shells" (is!(What::GunsAreSupplied(_))) => SovietCommander: "the guns fire" (is!(What::SovietGunsFire));
    SovietCommander: "the guns fire" (is!(What::SovietGunsFire)) => Platoon: "a wire is cut" (is!(What::WireIsCut));
    SovietCommander: "the guns fire" (is!(What::SovietGunsFire)) => Platoon: "its radio is lost" (is!(What::RadioIsLost));
    Soviets: "move" (is!(What::Moves(..))) => Platoon: "its radio is lost when they come close" (is!(What::RadioIsLost));
    SovietCommander: "the guns fire" (is!(What::SovietGunsFire)) => Squad: "loses men or Morale" (fares);
    SovietCommander: "the guns fire" (is!(What::SovietGunsFire)) => Squad: "its leader falls" (is!(What::LeaderFalls));
    SovietCommander: "the guns fire" (is!(What::SovietGunsFire)) => Platoon: "its leader falls" (is!(What::LeaderFalls));
    SovietCommander: "a truck is loaded" (is!(What::TruckIsLoaded { .. })) => Soviets: "get supplies" (is!(What::IsSupplied { .. }));
    SovietCommander: "a truck is loaded" (is!(What::TruckIsLoaded { .. })) => SovietCommander: "the guns get shells" (is!(What::GunsAreSupplied(_)));
    SovietCommander: "a truck is loaded" (is!(What::TruckIsLoaded { .. })) => SovietCommander: "the truck is lost" (is!(What::TruckIsLost(_)));
    SovietCommander: "loses a depot" (is!(What::DepotIsLost(..))) => SovietCommander: "the trucks there are lost" (is!(What::TruckIsLost(_)));
    SovietCommander: "a truck is lost" (is!(What::TruckIsLost(_))) => Soviets: "run short" (is!(What::RunsShort(_)));
    Soviets: "new ones arrive" (is!(What::Arrives)) => Soviets: "there are more men" (gets_men);
    Soviets: "new ones arrive" (is!(What::Arrives)) => Soviets: "there are more tanks" (gets_tanks);
    Soviets: "new ones arrive" (is!(What::Arrives)) => Soviets: "gather for an attack" (is!(What::Moves(Move::Gathers, _)));
    Soviets: "gather" (is!(What::Moves(Move::Gathers, _))) => Soviets: "set out to attack" (is!(What::Moves(Move::Attacks, _)));
    Soviets: "move" (is!(What::Moves(..))) => Company: "writes that it sees them" (is!(What::Writes { .. }));
    Soviets: "attack" (is!(What::Moves(Move::Attacks, _))) => Platoon: "is attacked" (is!(What::IsAttacked { .. }));
    Soviets: "attack" (is!(What::Moves(Move::Attacks, _))) => Soviets: "take a Strategic Point" (is!(What::TakesPoint(..)));
    Soviets: "move" (is!(What::Moves(..))) => General: "a truck is lost" (is!(What::TruckIsLost(_)));
    Soviets: "attack" (is!(What::Moves(Move::Attacks, _))) => Soviets: "hold what they took" (is!(What::Moves(Move::Holds, _)));
    Soviets: "move" (is!(What::Moves(..))) => Platoon: "its anti-tank gun fires" (is!(What::TankGunFires));
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "their tanks shell someone" (is!(What::TanksShell(_)));
    Soviets: "move" (is!(What::Moves(..))) => SovietCommander: "a truck for them is loaded" (is!(What::TruckIsLoaded { .. }));
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "a group joins another" (is!(What::Joins(_)));
    Soviets: "move" (is!(What::Moves(..))) => Company: "meets them on a Patrol" (is!(What::PatrolRaids(_) | What::PatrolIsCaught(_)));
    Soviets: "move" (is!(What::Moves(..))) => Squad: "loses men or Morale to them" (fares);
    Soviets: "move" (is!(What::Moves(..))) => Squad: "runs" (is!(What::Runs));
    Soviets: "hold a place" (is!(What::Moves(Move::Holds, _))) => Platoon: "attacks them" (is!(What::Attacks(_)));
    Soviets: "lose men or Morale" (fares) => Platoon: "the fight ends" (is!(What::FightEnds(_)));
    Soviets: "lose men or Morale" (fares) => Soviets: "retreat" (is!(What::Moves(Move::Retreats, _)));
    Soviets: "retreat" (is!(What::Moves(Move::Retreats, _))) => Soviets: "wait until they are calm" (is!(What::Moves(Move::Waits, _)));
    Soviets: "retreat" (is!(What::Moves(Move::Retreats, _))) => Soviets: "leave" (is!(What::Moves(Move::Leaves, _)));
    Soviets: "wait" (is!(What::Moves(Move::Waits, _))) => Soviets: "gather again" (is!(What::Moves(Move::Gathers, _)));
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "those who are left wait behind the front" (is!(What::WaitsBehind));
    SovietCommander: "makes a plan" (is!(What::Plans)) => Soviets: "those who went back wait behind the front" (is!(What::WaitsBehind));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Squad: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan));
    General: "a day begins" (is!(What::DayBegins)) => Squad: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan));
    General: "the War begins" (is!(What::Begins)) => Squad: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan));
    Squad: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan)) => Squad: "loses men or Morale" (fares);
    Squad: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan)) => Platoon: "loses men or Morale" (fares);
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan));
    General: "a day begins" (is!(What::DayBegins)) => Platoon: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan));
    General: "the War begins" (is!(What::Begins)) => Platoon: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan));
    Platoon: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan)) => Squad: "loses men or Morale" (fares);
    Platoon: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan)) => Platoon: "loses men or Morale" (fares);
    Squad: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan)) => Squad: "their Standing falls" (is!(What::Stands(before, now) if now < before));
    Squad: "someone hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan)) => Platoon: "punishes them" (is!(What::Punishes(..)));
    Platoon: "its leader hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan)) => Platoon: "the squads trust them less" (is!(What::Trusts(before, now) if now < before));
    Platoon: "its leader hits a man of his own side" (is!(What::HitsAnOwnMan | What::MurdersAnOwnMan)) => General: "punishes them" (is!(What::Punishes(..)));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Squad: "its leader tells them to fire" (is!(What::TellsToFireAt(_)));
    Soviets: "move" (is!(What::Moves(..))) => Squad: "its leader tells them to fire" (is!(What::TellsToFireAt(_)));
    Soviets: "one group joins another" (is!(What::Joins(_))) => Soviets: "their men and tanks change groups" (fares);
    Soviets: "one group joins another" (is!(What::Joins(_))) => Soviets: "the group with nobody left leaves" (is!(What::Moves(Move::Leaves, _)));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Soviets: "they change groups" (fares);
    Soviets: "surrender" (is!(What::Surrenders(_))) => Soviets: "lose their men" (loses_men);
    Soviets: "their tanks shell a platoon" (is!(What::TanksShell(_))) => Platoon: "loses men" (loses_men);
    Soviets: "their tanks shell a platoon" (is!(What::TanksShell(_))) => Platoon: "a leader falls" (is!(What::LeaderFalls));
    Soviets: "their tanks shell a platoon" (is!(What::TanksShell(_))) => Squad: "its leader falls" (is!(What::LeaderFalls));
    Soviets: "their tanks shell a platoon" (is!(What::TanksShell(_))) => Platoon: "loses Morale" (loses_morale);
    Soviets: "their tanks shell a platoon" (is!(What::TanksShell(_))) => Squad: "loses men or Morale" (fares);
    Soviets: "take a Strategic Point" (is!(What::TakesPoint(..))) => Soviets: "gain Morale" (gains_morale);
    Soviets: "take a Strategic Point" (is!(What::TakesPoint(..))) => General: "the depots get a different share" (is!(What::DepotsAreFilled { .. }));
    Soviets: "take a Strategic Point" (is!(What::TakesPoint(..))) => General: "loses a depot" (is!(What::DepotIsLost(..)));
    Soviets: "take a Strategic Point" (is!(What::TakesPoint(..))) => Company: "no truck gets through" (is!(What::NoWayThrough));
    Soviets: "take a Strategic Point" (is!(What::TakesPoint(..))) => General: "the day ends another way" (is!(What::DayEnds(_)));
    Soviets: "take a Strategic Point" (is!(What::TakesPoint(..))) => Platoon: "takes it back" (is!(What::TakesPoint(..)));
    Platoon: "takes a Strategic Point" (is!(What::TakesPoint(..))) => Soviets: "take it back" (is!(What::TakesPoint(..)));
    Soviets: "get supplies" (is!(What::IsSupplied { .. })) => Soviets: "run short later" (is!(What::RunsShort(_)));
    Soviets: "run short of food or winter equipment" (is!(What::RunsShort(Good::Food | Good::Winter))) => Soviets: "are hungry or cold" (is!(What::Comfort(..)));
    Soviets: "run short of rounds" (is!(What::RunsShort(Good::Ammunition))) => Platoon: "the fight ends another way" (is!(What::FightEnds(_)));
    Soviets: "run short" (is!(What::RunsShort(_))) => SovietCommander: "a truck for them is loaded" (is!(What::TruckIsLoaded { .. }));
    Soviets: "are still hungry or cold" (is!(What::Comfort(_, now) if now < 100)) => Soviets: "lose men or Morale" (fares);
    Soviets: "get supplies" (is!(What::IsSupplied { .. })) => Soviets: "are less hungry or cold" (is!(What::Comfort(before, now) if now > before));
    Soviets: "are fed and warm again" (is!(What::Comfort(before, now) if now > before)) => Soviets: "gain Morale" (gains_morale);
    Soviets: "attack" (is!(What::Moves(..))) => Soviets: "go over into the next Sector" (is!(What::GoesOver(_)));
    Soviets: "come from the next Sector" (is!(What::ComesOver { .. })) => Soviets: "there are more men here" (fares);
    SovietCommander: "makes a plan" (is!(What::Plans)) => Soviets: "a group from the next Sector joins in" (is!(What::ComesOver { .. }));
    Soviets: "come from the next Sector" (is!(What::ComesOver { .. })) => Soviets: "go for what their new commander wants" (is!(What::Moves(..)));
    Soviets: "come from the next Sector" (is!(What::ComesOver { .. })) => Soviets: "use up the food and winter equipment they came with" (is!(What::RunsShort(Good::Food | Good::Winter)));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Soviets: "a group from the next Sector joins in" (is!(What::ComesOver { .. }));
    Company: "an Order has brought it here" (is!(What::OrderArrives(_))) => Soviets: "a group from the next Sector joins in" (is!(What::ComesOver { .. }));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Soviets: "a group from the next Sector joins in" (is!(What::ComesOver { .. }));
    Soviets: "go over into the next Sector" (is!(What::GoesOver(_))) => Soviets: "are gone from here" (loses_men);
    Platoon: "runs or surrenders" (is!(What::Runs | What::Surrenders(_))) => Company: "goes no further, because it is thrown back" (is!(What::StopsOnTheWay));
    General: "the War begins" (is!(What::Begins)) => Company: "those who cover the border go back when it is time to" (is!(What::Withdraws { .. }));
    General: "the War begins" (is!(What::Begins)) => General: "its first day ends" (is!(What::DayEnds(_)));
    General: "the War begins" (is!(What::Begins)) => Platoon: "its Morale settles" (fares);
    General: "the War begins" (is!(What::Begins)) => Squad: "its Morale settles" (fares);
    General: "the War begins" (is!(What::Begins)) => Company: "writes for the first time" (is!(What::Writes { .. }));
    General: "the War begins" (is!(What::Begins)) => Platoon: "its leader tells the squads" (is!(What::TellsSquad(_)));
    General: "the day ends" (is!(What::DayEnds(_))) => General: "punishes a Platoon Leader" (is!(What::Punishes(..)));
    General: "the day ends" (is!(What::DayEnds(_))) => Platoon: "its leader punishes a Squad Leader" (is!(What::Punishes(..)));
    Company: "writes a Report" (is!(What::Writes { .. })) => Company: "writes again when nothing new has happened" (is!(What::Writes { .. }));
    Company: "goes back" (is!(What::Withdraws { .. })) => Platoon: "those who ran come back to it" (is!(What::GoesBack));
    Company: "goes back" (is!(What::Withdraws { .. })) => Platoon: "its leader tells the squads" (is!(What::TellsSquad(_)));
    Platoon: "gains Morale" (gains_morale) => Platoon: "goes back to its post" (is!(What::GoesBack));
    Platoon: "loses men" (loses_men) => Platoon: "the radio or its man is lost" (is!(What::RadioIsLost));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "gains Morale while it holds" (gains_morale);
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "men run" (is!(What::MenRun(_) | What::Runs));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Squad: "its leader falls" (is!(What::LeaderFalls));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "its leader tells the squads" (is!(What::TellsSquad(_)));
    Platoon: "attacks" (is!(What::Attacks(_))) => Soviets: "their tanks shell it" (is!(What::TanksShell(_)));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Platoon: "its Morale settles" (fares);
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Soviets: "their Morale settles, and some are left behind" (fares);
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Platoon: "is attacked again" (is!(What::IsAttacked { .. }));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Platoon: "takes a Strategic Point" (is!(What::TakesPoint(..)));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Platoon: "goes back to its post" (is!(What::GoesBack));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => SovietCommander: "sends a group against it" (is!(What::Sends(..)));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => SovietCommander: "calls for shells" (is!(What::SovietGunsFire));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => SovietCommander: "a truck for that group is loaded" (is!(What::TruckIsLoaded { .. }));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Soviets: "their tanks shell someone else" (is!(What::TanksShell(_)));
    Platoon: "surrenders" (is!(What::Surrenders(_))) => Platoon: "others in the company lose Morale" (loses_morale);
    Platoon: "another leader takes over" (is!(What::TakesOver)) => Squad: "gets another leader too" (is!(What::TakesOver));
    Squad: "loses men or Morale, or recovers" (fares) => Platoon: "so does the platoon" (fares);
    Platoon: "its leader lies" (is_a_lie) => General: "punishes them" (is!(What::Punishes(..)));
    Platoon: "its leader answers an Order" (is!(What::Answers(_))) => General: "punishes them" (is!(What::Punishes(..)));
    Squad: "its leader lies" (is_a_lie) => Platoon: "punishes them" (is!(What::Punishes(..)));
    Squad: "its leader answers an Order" (is!(What::Answers(_))) => Platoon: "punishes them" (is!(What::Punishes(..)));
    Company: "an Order has brought it here" (is!(What::OrderArrives(_))) => SovietCommander: "sends a group against it" (is!(What::Sends(..)));
    SovietCommander: "makes a plan" (is!(What::Plans)) => SovietCommander: "sends a group to defend a place" (is!(What::Sends(..)));
    Soviets: "new ones arrive" (is!(What::Arrives)) => Soviets: "their Morale settles" (fares);
    Soviets: "new ones arrive" (is!(What::Arrives)) => Company: "writes that it sees them" (is!(What::Writes { .. }));
    Soviets: "new ones arrive" (is!(What::Arrives)) => Platoon: "loses men or Morale to them" (fares);
    Soviets: "new ones arrive" (is!(What::Arrives)) => Platoon: "is attacked" (is!(What::IsAttacked { .. }));
    Soviets: "new ones arrive" (is!(What::Arrives)) => Soviets: "their tanks shell someone" (is!(What::TanksShell(_)));
    Soviets: "new ones arrive" (is!(What::Arrives)) => SovietCommander: "a truck for them is loaded" (is!(What::TruckIsLoaded { .. }));
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "move on" (is!(What::Moves(..)));
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "lose men, tanks or Morale to Finns near them" (fares);
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "their tanks go on alone" (is!(What::TanksGoOnFrom(_)));
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "take a Strategic Point" (is!(What::TakesPoint(..)));
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "their anti-tank gun is lost" (is!(What::TankGunIsLost));
    Soviets: "move" (is!(What::Moves(..))) => Platoon: "loses men or Morale when they come close" (fares);
    Soviets: "move" (is!(What::Moves(..))) => Platoon: "is attacked where they are" (is!(What::IsAttacked { .. }));
    Soviets: "move" (is!(What::Moves(..))) => Platoon: "its leader falls" (is!(What::LeaderFalls));
    Soviets: "move" (is!(What::Moves(..))) => Squad: "its leader falls" (is!(What::LeaderFalls));
    General: "the guns fire" (is!(What::GunsFire(_))) => SovietCommander: "a truck is lost" (is!(What::TruckIsLost(_)));
    Company: "an Order has brought it here" (is!(What::OrderArrives(_))) => SovietCommander: "a truck is lost" (is!(What::TruckIsLost(_)));
    Company: "an Order has brought it here" (is!(What::OrderArrives(_))) => Company: "writes what it sees from there" (is!(What::Writes { .. }));
    Company: "an Order has brought it here" (is!(What::OrderArrives(_))) => Platoon: "its leader tells the squads" (is!(What::TellsSquad(_)));
    General: "sends an Order to a company" (is!(What::Orders(Who::Company(_), _))) => Company: "the Order is lost" (is!(What::OrderIsLost(_)));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Company: "goes no further, because it is thrown back" (is!(What::StopsOnTheWay));
    Company: "goes back" (is!(What::Withdraws { .. })) => Company: "goes no further, because it is thrown back" (is!(What::StopsOnTheWay));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Company: "goes no further, because it is thrown back" (is!(What::StopsOnTheWay));
    Company: "goes back" (is!(What::Withdraws { .. })) => Platoon: "takes a Strategic Point there" (is!(What::TakesPoint(..)));
    Platoon: "goes back to its post" (is!(What::GoesBack)) => Platoon: "takes a Strategic Point there" (is!(What::TakesPoint(..)));
    Platoon: "goes back to its post" (is!(What::GoesBack)) => Platoon: "attacks" (is!(What::Attacks(_)));
    Platoon: "goes back to its post" (is!(What::GoesBack)) => SovietCommander: "a truck is lost" (is!(What::TruckIsLost(_)));
    Company: "goes back" (is!(What::Withdraws { .. })) => SovietCommander: "a truck is lost" (is!(What::TruckIsLost(_)));
    Platoon: "runs" (is!(What::Runs)) => SovietCommander: "a truck is lost where the men come to rest" (is!(What::TruckIsLost(_)));
    Platoon: "runs" (is!(What::Runs)) => Platoon: "takes a Strategic Point that is empty" (is!(What::TakesPoint(..)));
    Platoon: "gets supplies" (is!(What::IsSupplied { .. })) => Platoon: "its leader asks for more" (is!(What::Writes { .. }));
    Platoon: "attacks" (is!(What::Attacks(_))) => Platoon: "men run" (is!(What::MenRun(_) | What::Runs));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "surrenders when it is surrounded" (is!(What::Surrenders(_)));
    Platoon: "loses men" (loses_men) => Platoon: "surrenders when it is surrounded" (is!(What::Surrenders(_)));
    Platoon: "loses men" (loses_men) => Platoon: "goes back" (is!(What::Withdraws { .. }));
    Platoon: "loses Morale" (loses_morale) => Platoon: "goes back" (is!(What::Withdraws { .. }));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => Platoon: "goes back" (is!(What::Withdraws { .. }));
    Platoon: "attacks" (is!(What::Attacks(_))) => Platoon: "goes back" (is!(What::Withdraws { .. }));
    Platoon: "sends a squad to help another" (is!(What::SendsTheReserve(_))) => Squad: "gives men for it" (loses_men);
    Soviets: "lose men or Morale" (fares) => Soviets: "surrender when they are surrounded" (is!(What::Surrenders(_)));
    Soviets: "move" (is!(What::Moves(..))) => Platoon: "attacks them where they are" (is!(What::Attacks(_)));
    Soviets: "get supplies" (is!(What::IsSupplied { .. })) => Soviets: "have enough again" (is!(What::HasEnough(_)));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Soviets: "they take a Strategic Point" (is!(What::TakesPoint(..)));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Soviets: "their anti-tank gun is lost" (is!(What::TankGunIsLost));
    Platoon: "another leader takes over" (is!(What::TakesOver)) => Platoon: "the next one takes over from them" (is!(What::TakesOver));
    Platoon: "another leader takes over" (is!(What::TakesOver)) => Platoon: "men who were away are back" (gets_men);
    Soviets: "move" (is!(What::Moves(..))) => Platoon: "men leave their line when they are too close" (is!(What::MenRun(_) | What::Runs));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Platoon: "its leader tells the squads" (is!(What::TellsSquad(_)));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Platoon: "its leader's Standing changes" (is!(What::Stands(..)));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Squad: "its leader's Standing changes" (is!(What::Stands(..)));
    Soviets: "move" (is!(What::Moves(..))) => Platoon: "its anti-tank gun is lost" (is!(What::TankGunIsLost));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => SovietCommander: "a truck is lost to those who fought" (is!(What::TruckIsLost(_)));
    General: "the War begins" (is!(What::Begins)) => Company: "reaches its first place" (is!(What::Arrives));
    Soviets: "new ones arrive" (is!(What::Arrives)) => Soviets: "a group joins another" (is!(What::Joins(_)));
    Soviets: "new ones arrive" (is!(What::Arrives)) => Soviets: "take a Strategic Point" (is!(What::TakesPoint(..)));
    Platoon: "runs" (is!(What::Runs)) => Platoon: "its leader tells the squads" (is!(What::TellsSquad(_)));
    General: "the War begins" (is!(What::Begins)) => Company: "uses up the food and winter equipment it began with" (is!(What::RunsShort(Good::Food | Good::Winter)));
    Soviets: "new ones arrive" (is!(What::Arrives)) => Soviets: "use up the food and winter equipment they came with" (is!(What::RunsShort(Good::Food | Good::Winter)));
    Platoon: "new men fill it again" (is!(What::Fares { from, men: 1.., .. } if from.men == 0)) => Platoon: "takes a Strategic Point that is empty" (is!(What::TakesPoint(..)));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Company: "goes back" (is!(What::Withdraws { .. }));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Platoon: "attacks" (is!(What::Attacks(_)));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Company: "reaches the place" (is!(What::Arrives));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Platoon: "is attacked where it was sent" (is!(What::IsAttacked { .. }));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Platoon: "takes a Strategic Point" (is!(What::TakesPoint(..)));
    General: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => General: "the depots get a different share" (is!(What::DepotsAreFilled { .. }));
    General: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => SovietCommander: "loses a depot" (is!(What::DepotIsLost(..)));
    General: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => General: "the day ends another way" (is!(What::DayEnds(_)));
    General: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => Soviets: "take it back" (is!(What::TakesPoint(..)));
    General: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => SovietCommander: "the next division takes it back" (is!(What::NeighboursTakePoint(..)));
    Soviets: "take a Strategic Point" (is!(What::TakesPoint(..))) => General: "the next division takes it back" (is!(What::NeighboursTakePoint(..)));
    SovietCommander: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => General: "the depots get a different share" (is!(What::DepotsAreFilled { .. }));
    SovietCommander: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => General: "loses a depot" (is!(What::DepotIsLost(..)));
    SovietCommander: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => General: "the day ends another way" (is!(What::DayEnds(_)));
    SovietCommander: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => Platoon: "takes it back" (is!(What::TakesPoint(..)));
    SovietCommander: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => General: "the next division takes it back" (is!(What::NeighboursTakePoint(..)));
    Platoon: "takes a Strategic Point" (is!(What::TakesPoint(..))) => SovietCommander: "the next division takes it back" (is!(What::NeighboursTakePoint(..)));
    General: "a day begins" (is!(What::Begins | What::DayBegins)) => General: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..)));
    General: "a day begins" (is!(What::Begins | What::DayBegins)) => SovietCommander: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..)));
    SovietCommander: "the next division takes a Strategic Point" (is!(What::NeighboursTakePoint(..))) => Company: "no truck gets through" (is!(What::NoWayThrough));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Platoon: "its leader tells the squads" (is!(What::TellsSquad(_)));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Company: "passes it on to the player's platoon" (is!(What::Orders(Who::Platoon(..), _)));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Company: "writes what it sees from there" (is!(What::Writes { .. }));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => Company: "goes no further, because it is thrown back" (is!(What::StopsOnTheWay));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => SovietCommander: "sends a group against it" (is!(What::Sends(..)));
    Company: "obeys once its commander is punished" (is!(What::Obeys(_))) => SovietCommander: "a truck is lost" (is!(What::TruckIsLost(_)));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => General: "a truck is lost" (is!(What::TruckIsLost(_)));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => SovietCommander: "a truck for them is loaded" (is!(What::TruckIsLoaded { .. }));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Soviets: "they break down" (is!(What::TanksBreakDown(_)));
    Soviets: "run short" (is!(What::RunsShort(_))) => Soviets: "have enough again" (is!(What::HasEnough(_)));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Soviets: "they move" (is!(What::Moves(..)));
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "their tanks break down" (is!(What::TanksBreakDown(_)));
    Soviets: "their tanks break down" (is!(What::TanksBreakDown(_))) => Soviets: "lose tanks" (loses_tanks);
    Tanks: "an Order arrives" (is!(What::OrderArrives(_))) => Tanks: "break down" (is!(What::TanksBreakDown(_)));
    Tanks: "break down" (is!(What::TanksBreakDown(_))) => Tanks: "lose tanks" (loses_tanks);
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Soviets: "they shell someone" (is!(What::TanksShell(_)));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Platoon: "loses men or Morale to them" (fares);
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Squad: "its men or Morale change" (fares);
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Platoon: "its leader falls" (is!(What::LeaderFalls));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Squad: "its leader falls" (is!(What::LeaderFalls));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Platoon: "its anti-tank gun fires" (is!(What::TankGunFires));
    Soviets: "tanks go on alone" (is!(What::TanksGoOnFrom(_))) => Company: "writes that it sees them" (is!(What::Writes { .. }));
    General: "a day begins" (is!(What::Begins | What::DayBegins)) => Tanks: "a higher Post lends them" (is!(What::Arrives));
    General: "a day begins" (is!(What::Begins | What::DayBegins)) => Tanks: "a higher Post wants them back" (is!(What::Moves(Move::Leaves, _)));
    Tanks: "a higher Post lends them" (is!(What::Arrives)) => Tanks: "there are more of them" (gets_tanks);
    Tanks: "a higher Post wants them back" (is!(What::Moves(Move::Leaves, _))) => Tanks: "there are fewer of them" (loses_tanks);
    General: "sends an Order to a tank company" (is!(What::Orders(Who::Tanks(_), _))) => Tanks: "the Order arrives" (is!(What::OrderArrives(_)));
    General: "sends an Order to a tank company" (is!(What::Orders(Who::Tanks(_), _))) => Tanks: "the Order is lost" (is!(What::OrderIsLost(_)));
    Tanks: "an Order arrives" (is!(What::OrderArrives(_))) => Tanks: "fire at enemy tanks" (is!(What::TanksFireAt(_)));
    Tanks: "an Order arrives" (is!(What::OrderArrives(_))) => Tanks: "shell infantry" (is!(What::TanksShell(_)));
    Tanks: "an Order arrives" (is!(What::OrderArrives(_))) => Soviets: "their tanks fire at them" (is!(What::TanksFireAt(_)));
    Tanks: "a higher Post lends them" (is!(What::Arrives)) => Tanks: "fire at enemy tanks" (is!(What::TanksFireAt(_)));
    Tanks: "a higher Post lends them" (is!(What::Arrives)) => Tanks: "shell infantry" (is!(What::TanksShell(_)));
    Tanks: "a higher Post lends them" (is!(What::Arrives)) => Soviets: "their tanks fire at them" (is!(What::TanksFireAt(_)));
    Tanks: "fire at enemy tanks" (is!(What::TanksFireAt(_))) => Soviets: "lose tanks" (loses_tanks);
    Soviets: "fire at enemy tanks" (is!(What::TanksFireAt(_))) => Tanks: "lose tanks" (loses_tanks);
    Tanks: "shell infantry" (is!(What::TanksShell(_))) => Soviets: "lose men" (loses_men);
    Tanks: "shell infantry" (is!(What::TanksShell(_))) => Soviets: "lose Morale" (loses_morale);
    Tanks: "shell infantry" (is!(What::TanksShell(_))) => Soviets: "go back" (is!(What::Moves(Move::Retreats, _)));
    General: "a day begins" (is!(What::Begins | What::DayBegins)) => Above: "orders the division to do something" (is!(What::Directs(..)));
    General: "an Order from above arrives" (is!(What::IsDirected(_))) => Above: "orders the division to do something" (is!(What::Directs(..)));
    Above: "orders the division to do something" (is!(What::Directs(..))) => General: "the Order from above arrives" (is!(What::IsDirected(_)));
    General: "an Order from above arrives" (is!(What::IsDirected(_))) => General: "sends Orders for it" (is!(What::Orders(..)));
    General: "a day begins" (is!(What::DayBegins)) => General: "is replaced" (is!(What::ReplacementArrives));
    General: "the War begins" (is!(What::Begins)) => General: "the front moves to another line" (is!(What::MovesTheFront(_)));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => General: "the front moves to another line" (is!(What::MovesTheFront(_)));
    Company: "goes back" (is!(What::Withdraws { .. })) => General: "the front moves to another line" (is!(What::MovesTheFront(_)));
    General: "the War begins" (is!(What::Begins)) => SovietCommander: "is told what to do" (is!(What::IsToldTo(_)));
    SovietCommander: "makes a plan" (is!(What::Plans)) => SovietCommander: "is told what to do" (is!(What::IsToldTo(_)));
    General: "the War begins" (is!(What::Begins)) => SovietCommander: "is told to go on to another place" (is!(What::IsSentOn(_)));
    SovietCommander: "makes a plan" (is!(What::Plans)) => SovietCommander: "is told to go on to another place" (is!(What::IsSentOn(_)));
    SovietCommander: "a new division arrives" (is!(What::IsReinforced(_))) => SovietCommander: "is told to go on to another place" (is!(What::IsSentOn(_)));
    Platoon: "beats off an attack" (is!(What::FightEnds(FightResult::Won))) => SovietCommander: "is told to go on to another place" (is!(What::IsSentOn(_)));
    SovietCommander: "is told to go on to another place" (is!(What::IsSentOn(_))) => SovietCommander: "makes a plan" (is!(What::Plans));
    General: "the division surrenders" (is!(What::Surrenders(_))) => Platoon: "surrenders with it" (is!(What::Surrenders(_)));
    SovietCommander: "makes a plan" (is!(What::Plans)) => SovietCommander: "sends men to another division" (is!(What::SendsMenAway(_)));
    SovietCommander: "makes a plan" (is!(What::Plans)) => SovietCommander: "gets men from another division" (is!(What::GetsMen(_)));
    Platoon: "beats off an attack" (is!(What::FightEnds(FightResult::Won))) => SovietCommander: "is told what to do" (is!(What::IsToldTo(_)));
    Platoon: "beats off an attack" (is!(What::FightEnds(FightResult::Won))) => SovietCommander: "sends men to another division" (is!(What::SendsMenAway(_)));
    Platoon: "beats off an attack" (is!(What::FightEnds(FightResult::Won))) => SovietCommander: "gets men from another division" (is!(What::GetsMen(_)));
    SovietCommander: "is told what to do" (is!(What::IsToldTo(_))) => SovietCommander: "makes a plan" (is!(What::Plans));
    SovietCommander: "gets men from another division" (is!(What::GetsMen(_))) => SovietCommander: "makes a plan" (is!(What::Plans));
    General: "a day begins" (is!(What::DayBegins)) => Above: "someone else commands from above" (is!(What::ReplacementArrives));
    General: "a day begins" (is!(What::DayBegins)) => SovietCommander: "is replaced" (is!(What::ReplacementArrives));
    General: "a day begins" (is!(What::Begins | What::DayBegins)) => SovietCommander: "a new division arrives" (is!(What::IsReinforced(_)));
    General: "a day begins" (is!(What::Begins | What::DayBegins)) => SovietCommander: "gets new men for the fallen" (is!(What::GetsNewMen(_)));
    General: "a day begins" (is!(What::Begins | What::DayBegins)) => General: "a bunker is ready" (is!(What::BunkerIsBuilt(_)));
    General: "asks for relief" (is!(What::AsksForRelief)) => Above: "orders the division to do something" (is!(What::Directs(..)));
    General: "asks a coastal fort for fire" (is!(What::AsksAFort(_))) => General: "the guns fire" (is!(What::GunsFire(_)));
    General: "orders a village to be burnt" (is!(What::OrdersToBurn(_))) => General: "houses burn" (is!(What::HousesBurn(_)));
    General: "the guns fire" (is!(What::GunsFire(_))) => General: "houses burn" (is!(What::HousesBurn(_)));
    SovietCommander: "the guns fire" (is!(What::SovietGunsFire)) => General: "houses burn" (is!(What::HousesBurn(_)));
    SovietCommander: "a new division arrives" (is!(What::IsReinforced(_))) => SovietCommander: "is told what to do" (is!(What::IsToldTo(_)));
    General: "a day begins" (is!(What::DayBegins)) => General: "asks for relief" (is!(What::AsksForRelief));
    General: "reads a Report" (is!(What::ReportArrives(..))) => General: "asks a coastal fort for fire" (is!(What::AsksAFort(_)));
    General: "an Order from above arrives" (is!(What::IsDirected(_))) => General: "orders a village to be burnt" (is!(What::OrdersToBurn(_)));
    Platoon: "is attacked" (is!(What::IsAttacked { .. })) => General: "houses burn" (is!(What::HousesBurn(_)));
    General: "the War begins" (is!(What::Begins)) => Platoon: "has dug a trench" (is!(What::DigsATrench(_)));
    Company: "an Order arrives" (is!(What::OrderArrives(_))) => Platoon: "has dug a trench" (is!(What::DigsATrench(_)));
    Company: "goes back" (is!(What::Withdraws { .. })) => Platoon: "has dug a trench" (is!(What::DigsATrench(_)));
    Company: "goes no further, because it is thrown back" (is!(What::StopsOnTheWay)) => Platoon: "has dug a trench" (is!(What::DigsATrench(_)));
    Platoon: "a fight ends" (is!(What::FightEnds(_))) => Platoon: "has dug a trench" (is!(What::DigsATrench(_)));
    Platoon: "loses or gets men or Morale" (fares) => Platoon: "has dug a trench" (is!(What::DigsATrench(_)));
    Soviets: "new ones arrive" (is!(What::Arrives)) => Soviets: "have dug a trench" (is!(What::DigsATrench(_)));
    Soviets: "move" (is!(What::Moves(..))) => Soviets: "have dug a trench" (is!(What::DigsATrench(_)));
    Platoon: "loses men or Morale" (fares) => Company: "goes no further, because it is thrown back" (is!(What::StopsOnTheWay));
    Soviets: "are fed and warm again" (is!(What::Comfort(before, now) if now > before)) => Soviets: "their Morale settles" (loses_morale);
];
