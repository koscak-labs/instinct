//! An analogy issues a testable claim. Observations are keyed to the exact case
//! that produced it. Grounded refutations can be scoped to measured conditions.
#[path = "analogy_feedback.rs"]
mod feedback;
#[path = "analogy_grounding.rs"]
mod grounding;
use super::analogy_match::{self, Match, Triple};
use super::{eligibility, journal, json_out, parse_json, Json};
use grounding::Grounding;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const KIND: &str = "analogy/v1";
const DISCOVER_LIMIT: usize = 16;

fn field<'a>(v: &'a Json, key: &str) -> Result<&'a Json, String> {
    v.get(key).ok_or_else(|| format!("missing {key}"))
}

fn fields(v: &Json, keys: &[&str]) -> Result<(), String> {
    let Json::Obj(pairs) = v else {
        return Err("analogy input must be an object".into());
    };
    if pairs.len() != keys.len() || keys.iter().any(|k| v.get(k).is_none()) {
        return Err(format!("expected exactly {}", keys.join(", ")));
    }
    Ok(())
}

fn fields_with_grounding(v: &Json, keys: &[&str]) -> Result<(), String> {
    if v.get("grounding").is_none() {
        return fields(v, keys);
    }
    let mut keys = keys.to_vec();
    keys.push("grounding");
    fields(v, &keys)
}

fn text(v: &Json) -> Result<&str, String> {
    v.as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "expected a nonempty string".into())
}

fn name<'a>(v: &'a Json, key: &str) -> Result<&'a str, String> {
    text(field(v, key)?).map_err(|_| format!("{key} must be a nonempty string"))
}

fn triple(v: &Json) -> Result<Triple, String> {
    let Json::Arr(items) = v else {
        return Err("expected a triple".into());
    };
    let [s, p, o] = items.as_slice() else {
        return Err("a triple needs exactly three strings".into());
    };
    Ok([text(s)?.into(), text(p)?.into(), text(o)?.into()])
}

fn triples(v: &Json) -> Result<Vec<Triple>, String> {
    let Json::Arr(items) = v else {
        return Err("expected an array of triples".into());
    };
    let mut rows = items.iter().map(triple).collect::<Result<Vec<_>, _>>()?;
    // Sets of facts describe the same case after reordering.
    rows.sort_unstable();
    if rows.windows(2).any(|p| p[0] == p[1]) {
        return Err("duplicate triples are not allowed".into());
    }
    Ok(rows)
}

fn roles(v: &Json) -> Result<BTreeMap<String, String>, String> {
    let Json::Obj(fields) = v else {
        return Err("roles must map source relations to target relations".into());
    };
    let mut map = BTreeMap::new();
    for (from, to) in fields {
        if from.trim().is_empty() || map.insert(from.clone(), text(to)?.into()).is_some() {
            return Err("empty or duplicate role name".into());
        }
    }
    Ok(map)
}

fn string(s: &str) -> Json {
    Json::Str(s.into())
}
fn number(n: usize) -> Json {
    Json::Num(n as f64)
}
fn row(t: &Triple) -> Json {
    Json::Arr(t.iter().cloned().map(Json::Str).collect())
}
fn object(fields: Vec<(&str, Json)>) -> Json {
    Json::Obj(fields.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

// An injective embedding needs a distinct target for each source entity,
// predicate and triple. Binding the observed predicate reserves its target
// predicate, even if neither predicate occurs among the premises.
#[derive(PartialEq)]
struct Shape {
    entities: usize,
    other_predicates: usize,
    shared_outcome: bool,
    loops: usize,
    nonloops: usize,
}

impl Shape {
    fn new(facts: &[Triple], outcome: &str) -> Self {
        let mut entities = BTreeSet::new();
        let mut predicates = BTreeSet::new();
        let mut loops = 0;
        for [s, p, o] in facts {
            entities.insert(s.as_str());
            entities.insert(o.as_str());
            predicates.insert(p.as_str());
            if s == o {
                loops += 1;
            }
        }
        let shared_outcome = predicates.remove(outcome);
        Self {
            entities: entities.len(),
            other_predicates: predicates.len(),
            shared_outcome,
            loops,
            nonloops: facts.len() - loops,
        }
    }

    fn could_fit(&self, target: &Self) -> bool {
        self.entities <= target.entities
            && self.other_predicates <= target.other_predicates
            && (!self.shared_outcome || target.shared_outcome)
            && self.loops <= target.loops
            && self.nonloops <= target.nonloops
    }
}

#[derive(PartialEq)]
struct Rule {
    grounding: Option<Grounding>,
    shape: Shape,
    domain: String,
    context: Vec<Triple>,
    observed: Triple,
    evidence: String,
}

impl Rule {
    fn parse(v: &Json) -> Result<Self, String> {
        fields_with_grounding(v, &["id", "domain", "context", "observed", "evidence"])?;
        let context = triples(field(v, "context")?)?;
        let observed = triple(field(v, "observed")?)?;
        let rule = Self {
            grounding: Grounding::parse(v, &context, Some(&observed))?,
            shape: Shape::new(&context, &observed[1]),
            domain: name(v, "domain")?.into(),
            context,
            observed,
            evidence: name(v, "evidence")?.into(),
        };
        analogy_match::validate_source(&rule.context, &rule.observed)?;
        Ok(rule)
    }
}

#[derive(PartialEq)]
struct Target {
    grounding: Option<Grounding>,
    facts: Vec<Triple>,
    relation: String,
}

impl Target {
    fn parse(v: &Json) -> Result<Self, String> {
        let facts = triples(field(v, "facts")?)?;
        let relation = name(v, "outcome_relation")?.to_owned();
        analogy_match::validate_target(&facts, &relation)?;
        Ok(Self {
            grounding: Grounding::parse(v, &facts, None)?,
            facts,
            relation,
        })
    }
}

impl Rule {
    fn match_target(
        &self,
        target: &Target,
        anchors: &BTreeMap<String, String>,
    ) -> Result<Match, String> {
        if self.grounding.is_some() && target.grounding.is_none() {
            return Ok(Match::Abstain("target_grounding_required"));
        }
        analogy_match::predict(
            &self.context,
            &self.observed,
            &target.facts,
            anchors,
            &target.relation,
            target
                .grounding
                .as_ref()
                .map(|g| (&g.intervention, &g.measurement)),
        )
    }
}

#[derive(PartialEq)]
struct Observation {
    global: bool,
    confirmed: bool,
    evidence: String,
}

impl Observation {
    fn parse(v: &Json) -> Result<Self, String> {
        let global = if v.get("refutation_scope").is_some() {
            fields(
                v,
                &[
                    "id",
                    "domain",
                    "case",
                    "claim",
                    "confirmed",
                    "evidence",
                    "refutation_scope",
                ],
            )?;
            if name(v, "refutation_scope")? != "global" {
                return Err("refutation_scope must be global when specified".into());
            }
            true
        } else {
            fields(
                v,
                &["id", "domain", "case", "claim", "confirmed", "evidence"],
            )?;
            false
        };
        let Json::Bool(confirmed) = field(v, "confirmed")? else {
            return Err("confirmed must be a boolean".into());
        };
        if global && *confirmed {
            return Err("refutation_scope requires confirmed=false".into());
        }
        Ok(Self {
            global,
            confirmed: *confirmed,
            evidence: name(v, "evidence")?.into(),
        })
    }
}

struct Ticket {
    discovered: bool,
    anchors: BTreeMap<String, String>,
    claim: Triple,
    outcome: Option<Observation>,
}

struct Case {
    target: Target,
    tickets: BTreeMap<String, Ticket>,
}

#[derive(Default, Clone, Copy)]
struct Counts {
    confirmed: usize,
    refuted: usize,
}

#[derive(Default)]
struct Bank {
    rules: BTreeMap<String, Rule>,
    cases: BTreeMap<(String, String), Case>, // (target domain, case ID)
    feedback: BTreeMap<(String, String), feedback::Feedback>, // (lesson ID, target domain)
}

// v1 portable records predate the optional machine field. An invalid
// explicit scope must never fall back to those portable records.
fn stored_machine(event: &Json) -> Result<&str, String> {
    let Json::Obj(fields) = event else {
        return Err("invalid analogy event".into());
    };
    let mut values = fields
        .iter()
        .filter(|(key, _)| key == "machine")
        .map(|(_, value)| value);
    let Some(value) = values.next() else {
        return Ok("");
    };
    if values.next().is_some() {
        return Err("duplicate stored analogy machine".into());
    }
    value
        .as_str()
        .filter(|s| !s.is_empty() && s.trim() == *s)
        .ok_or_else(|| "invalid stored analogy machine".into())
}

impl Bank {
    fn read(path: &PathBuf, scope: &eligibility::Scope) -> Result<Self, String> {
        let mut bank = Self::default();
        for (i, line) in journal::read(path)?.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let event = parse_json(line).map_err(|e| format!("bank event {}: {e}", i + 1))?;
            if event.get("kind").and_then(Json::as_str) != Some(KIND) {
                continue;
            }
            let project = field(&event, "project")?
                .as_str()
                .ok_or("invalid stored project")?;
            let persona = field(&event, "persona")?
                .as_str()
                .ok_or("invalid stored persona")?;
            let machine = stored_machine(&event)?;
            if project != scope.project || persona != scope.persona || machine != scope.machine {
                continue;
            }
            bank.fold(&event)
                .map_err(|e| format!("analogy event {}: {e}", i + 1))?;
        }
        Ok(bank)
    }

    fn fold(&mut self, event: &Json) -> Result<(), String> {
        let op = name(event, "op")?;
        let input = field(event, "input")?;
        let id = name(event, "id")?.to_owned();
        if op != "discover" && name(input, "id")? != id {
            return Err("inconsistent stored lesson ID".into());
        }
        if op == "learn" {
            let rule = Rule::parse(input)?;
            if self.rules.insert(id, rule).is_some() {
                return Err("duplicate stored lesson".into());
            }
            return Ok(());
        }
        if !self.rules.contains_key(&id) {
            return Err("event without a stored lesson".into());
        }
        let domain = name(input, "domain")?.to_owned();
        let key = (domain.clone(), name(input, "case")?.into());
        match op {
            "predict" | "discover" => {
                let target = Target::parse(input)?;
                let anchors = if op == "predict" {
                    roles(field(input, "roles")?)?
                } else {
                    BTreeMap::new()
                };
                let claim = triple(field(event, "claim")?)?;
                let case = match self.cases.entry(key) {
                    std::collections::btree_map::Entry::Vacant(slot) => slot.insert(Case {
                        target,
                        tickets: BTreeMap::new(),
                    }),
                    std::collections::btree_map::Entry::Occupied(slot)
                        if slot.get().target == target =>
                    {
                        slot.into_mut()
                    }
                    _ => return Err("inconsistent stored case data".into()),
                };
                if case
                    .tickets
                    .insert(
                        id,
                        Ticket {
                            discovered: op == "discover",
                            anchors,
                            claim,
                            outcome: None,
                        },
                    )
                    .is_some()
                {
                    return Err("duplicate stored prediction".into());
                }
            }
            "observe" => {
                let observed = Observation::parse(input)?;
                let claim = triple(field(input, "claim")?)?;
                let case = self
                    .cases
                    .get_mut(&key)
                    .ok_or("observation without issued case")?;
                let ticket = case
                    .tickets
                    .get_mut(&id)
                    .ok_or("observation without issued claim")?;
                if ticket.claim != claim || ticket.outcome.is_some() {
                    return Err("invalid or duplicate stored observation".into());
                }
                // Absence of the marker means historical, domain-wide feedback.
                // A later reader must never silently narrow a recorded global miss.
                if let Json::Obj(fields) = event {
                    if fields.iter().filter(|(k, _)| k == "feedback_scope").count() > 1 {
                        return Err("duplicate stored observation scope".into());
                    }
                }
                let conditions = match event.get("feedback_scope") {
                    None => None,
                    Some(Json::Str(version)) if version == "conditions/v1" && !observed.global => {
                        match feedback::scope(&self.rules[&id], &case.target) {
                            feedback::Scope::Exact(c, relation) => Some((c, relation)),
                            _ => {
                                return Err(
                                    "conditional observation lacks the complete original setup"
                                        .into(),
                                )
                            }
                        }
                    }
                    _ => return Err("invalid stored observation scope".into()),
                };
                self.feedback
                    .entry((id, domain))
                    .or_default()
                    .record(conditions, &key.1, &observed);
                ticket.outcome = Some(observed);
            }
            _ => return Err("unknown analogy journal operation".into()),
        }
        Ok(())
    }

    fn counts(&self, id: &str, domain: &str) -> Counts {
        self.feedback
            .get(&(id.into(), domain.into()))
            .map(|f| f.total)
            .unwrap_or_default()
    }

    fn domain_counts(&self, domain: &str) -> Counts {
        let mut totals = Counts::default();
        for ((_, d), record) in &self.feedback {
            let counts = record.total;
            if d == domain {
                totals.confirmed += counts.confirmed;
                totals.refuted += counts.refuted;
            }
        }
        totals
    }
}

fn save(
    path: &PathBuf,
    scope: &eligibility::Scope,
    op: &str,
    id: &str,
    input: &Json,
    claim: Option<&Triple>,
    scoped_feedback: bool,
) -> Result<(), String> {
    let mut fields = vec![
        ("kind", string(KIND)),
        ("project", string(&scope.project)),
        ("persona", string(&scope.persona)),
        ("op", string(op)),
        ("id", string(id)),
        ("input", input.clone()),
    ];
    if scoped_feedback {
        fields.push(("feedback_scope", string("conditions/v1")));
    }
    if !scope.machine.is_empty() {
        fields.push(("machine", string(&scope.machine)));
    }
    if let Some(t) = claim {
        fields.push(("claim", row(t)));
    }
    journal::append(path, &json_out(&object(fields)))
}

fn reply(
    decision: &str,
    id: Option<&str>,
    domain: &str,
    counts: Counts,
    mut extra: Vec<(&str, Json)>,
) -> String {
    extra.extend([
        ("decision", string(decision)),
        ("domain", string(domain)),
        ("confirmed", number(counts.confirmed)),
        ("refuted", number(counts.refuted)),
    ]);
    if !extra.iter().any(|(key, _)| *key == "count_scope") {
        extra.push((
            "count_scope",
            string(if id.is_some() {
                "lesson_and_target_domain"
            } else {
                "all_lessons_in_target_domain"
            }),
        ));
    }
    if let Some(id) = id {
        extra.push(("id", string(id)));
    }
    json_out(&object(extra))
}

fn abstain(id: Option<&str>, domain: &str, counts: Counts, reason: &str) -> String {
    reply(
        "abstain",
        id,
        domain,
        counts,
        vec![("reason", string(reason))],
    )
}

fn names(v: &Json, key: &str) -> Result<Vec<String>, String> {
    let Json::Arr(items) = field(v, key)? else {
        return Err(format!("{key} must be an array of strings"));
    };
    items
        .iter()
        .map(|item| text(item).map(str::to_owned))
        .collect()
}

fn contrast(bank: &Bank, input: &Json, id: &str, domain: &str) -> Result<String, String> {
    fields(input, &["id", "domain", "measurements", "holdouts"])?;
    let measurements = names(input, "measurements")?;
    let holdouts = names(input, "holdouts")?;
    if !bank.rules.contains_key(id) {
        return Ok(abstain(
            Some(id),
            domain,
            Counts::default(),
            "unknown_lesson",
        ));
    }
    let mut samples = Vec::new();
    for ((d, case_id), case) in &bank.cases {
        if d != domain {
            continue;
        }
        let Some(ticket) = case.tickets.get(id) else {
            continue;
        };
        let Some(outcome) = &ticket.outcome else {
            continue;
        };
        samples.push(super::analogy_contrast::Sample {
            case_id: case_id.clone(),
            facts: case.target.facts.clone(),
            claim: ticket.claim.clone(),
            confirmed: outcome.confirmed,
        });
    }
    let mut result = super::analogy_contrast::explain(&samples, &measurements, &holdouts)?;
    let Json::Obj(details) = &mut result else {
        return Err("contrast checker did not return an object".into());
    };
    details.push(("id".into(), string(id)));
    details.push(("domain".into(), string(domain)));
    Ok(json_out(&result))
}

pub(super) fn run(
    path: &std::path::PathBuf,
    op: &str,
    input: &super::Json,
) -> Result<String, String> {
    let mut scope = eligibility::env_scope();
    // INSTINCT_MACHINE is ordinary harness context. This partition is opt-in.
    scope.machine = match std::env::var("INSTINCT_ANALOGY_MACHINE") {
        Ok(v) if v.trim() == v => v,
        Ok(_) => return Err("INSTINCT_ANALOGY_MACHINE cannot have surrounding whitespace".into()),
        Err(std::env::VarError::NotPresent) => String::new(),
        Err(std::env::VarError::NotUnicode(_)) => {
            return Err("INSTINCT_ANALOGY_MACHINE must be valid Unicode".into())
        }
    };
    run_scoped(path, op, input, &scope)
}

fn run_scoped(
    path: &PathBuf,
    op: &str,
    input: &Json,
    scope: &eligibility::Scope,
) -> Result<String, String> {
    let domain = name(input, "domain")?;
    let id = if op == "discover" {
        None
    } else {
        Some(name(input, "id")?)
    };
    if op == "contrast" {
        // The native read already takes a consistent snapshot. Contrast never
        // issues a hypothesis or alters its observations.
        return contrast(&Bank::read(path, scope)?, input, id.unwrap(), domain);
    }
    // Keep the entire check, state transition and verified append atomic across cooperating processes.
    let _guard = journal::identity_lock(path)?;
    let bank = Bank::read(path, scope)?;
    if op == "learn" {
        let id = id.unwrap();
        let rule = Rule::parse(input)?;
        let previous = bank.rules.get(id);
        if let Some(old) = previous {
            if old != &rule {
                return Err("lesson ID already has different source data or evidence".into());
            }
        } else {
            save(path, scope, op, id, input, None, false)?;
        }
        return Ok(reply(
            "learned",
            Some(id),
            domain,
            bank.counts(id, domain),
            vec![("stored", Json::Bool(previous.is_none()))],
        ));
    }
    let case_key = (domain.into(), name(input, "case")?.into());
    let case = bank.cases.get(&case_key);
    if op == "observe" {
        let id = id.unwrap();
        let outcome = Observation::parse(input)?;
        let claim = triple(field(input, "claim")?)?;
        let ticket = case
            .and_then(|c| c.tickets.get(id))
            .ok_or("no prediction was issued for this lesson, domain and case")?;
        if ticket.claim != claim {
            return Err("observation claim differs from issued prediction".into());
        }
        let issued_target = &case.expect("issued case").target;
        let mut assessment = bank.assessment(id, domain, issued_target);
        let scoped = matches!(
            feedback::scope(&bank.rules[id], issued_target),
            feedback::Scope::Exact(_, _)
        ) && !outcome.global;
        if let Some(previous) = &ticket.outcome {
            if previous != &outcome {
                return Err(
                    "case already has different feedback, evidence or refutation scope".into(),
                );
            }
        } else {
            save(path, scope, op, id, input, None, scoped)?;
            assessment.total.record(outcome.confirmed);
            if scoped
                || !outcome.confirmed
                || matches!(
                    feedback::scope(&bank.rules[id], issued_target),
                    feedback::Scope::Domain
                )
            {
                assessment.counts.record(outcome.confirmed);
            }
        }
        let mut details = assessment.details();
        details.push(("stored", Json::Bool(ticket.outcome.is_none())));
        return Ok(reply(
            "recorded",
            Some(id),
            domain,
            assessment.counts,
            details,
        ));
    }
    let anchors = match op {
        "predict" => {
            fields_with_grounding(
                input,
                &["id", "domain", "case", "facts", "roles", "outcome_relation"],
            )?;
            roles(field(input, "roles")?)?
        }
        "discover" => {
            fields_with_grounding(input, &["domain", "case", "facts", "outcome_relation"])?;
            BTreeMap::new()
        }
        _ => return Err("unknown analogy operation".into()),
    };
    let target = Target::parse(input)?;
    if case.is_some_and(|c| c.target != target) {
        return Err(
            "case ID is already bound to different facts, outcome relation or grounding".into(),
        );
    }
    let mut considered = 0;
    let mut screened_out = 0;
    let mut selected: Option<(&str, Triple)> = None;
    if let Some(id) = id {
        let counts = bank.counts(id, domain);
        let Some(source) = bank.rules.get(id) else {
            return Ok(abstain(Some(id), domain, counts, "unknown_lesson"));
        };
        let assessment = bank.assessment(id, domain, &target);
        if let Some(t) = case.and_then(|c| c.tickets.get(id)) {
            if t.anchors != anchors {
                return Err("case already bound to different role anchors for this lesson".into());
            }
            if t.outcome.is_some() {
                return Ok(assessment.decline(&bank, id, domain, "case_already_observed"));
            }
        }
        if let Some(reason) = assessment.rejection() {
            return Ok(assessment.decline(&bank, id, domain, reason));
        }
        considered += 1;
        match source.match_target(&target, &anchors)? {
            Match::Candidate(t) => selected = Some((id, t)),
            Match::Abstain(reason) => return Ok(assessment.decline(&bank, id, domain, reason)),
        }
    } else {
        let totals = bank.domain_counts(domain);
        if case.is_some_and(|c| c.tickets.values().any(|t| t.outcome.is_some())) {
            return Ok(abstain(None, domain, totals, "case_already_observed"));
        }
        // Preserve the issuing source on a retry even if another, lexically
        // earlier agreeing rule has since been learned. A new disagreement
        // still withdraws the suggestion; no second ticket earns credit.
        let prior = case
            .and_then(|c| c.tickets.iter().find(|(_, ticket)| ticket.discovered))
            .map(|(id, _)| id);
        if let Some(id) = prior {
            let assessment = bank.assessment(id, domain, &target);
            if let Some(reason) = assessment.rejection() {
                return Ok(assessment.decline(&bank, id, domain, reason));
            }
        }
        let target_shape = Shape::new(&target.facts, &target.relation);
        let mut eligible = Vec::new();
        let mut plausible = 0;
        let mut suspended = 0;
        let mut unknown_conditions = 0;
        for (id, source) in &bank.rules {
            let assessment = bank.assessment(id, domain, &target);
            if assessment.refuted() {
                suspended += 1;
                continue;
            }
            if assessment.rejection().is_some() {
                unknown_conditions += 1;
                continue;
            }
            if (source.grounding.is_some() && target.grounding.is_none())
                || !source.shape.could_fit(&target_shape)
            {
                screened_out += 1;
                continue;
            }
            plausible += 1;
            if plausible <= DISCOVER_LIMIT {
                eligible.push((id, source));
            }
        }
        if plausible > DISCOVER_LIMIT {
            return Ok(reply(
                "abstain",
                None,
                domain,
                totals,
                vec![
                    ("reason", string("too_many_lessons_use_explicit_predict")),
                    ("considered", number(0)),
                    ("screened_out", number(screened_out)),
                    ("plausible", number(plausible)),
                ],
            ));
        }
        for (id, source) in eligible {
            considered += 1;
            match source.match_target(&target, &anchors)? {
                Match::Candidate(t) if selected.as_ref().is_some_and(|(_, other)| *other != t) => {
                    return Ok(abstain(
                        None,
                        domain,
                        totals,
                        "conflicting_source_hypotheses",
                    ))
                }
                Match::Candidate(t) => {
                    if selected.is_none() || prior == Some(id) {
                        selected = Some((id, t));
                    }
                }
                Match::Abstain(reason @ ("ambiguous" | "search_budget_exhausted")) => {
                    return Ok(abstain(None, domain, totals, reason))
                }
                Match::Abstain(_) => {}
            }
        }
        if selected.is_none() {
            let details = vec![
                ("reason", string("no_usable_source")),
                ("considered", number(considered)),
                ("screened_out", number(screened_out)),
                ("suspended_sources", number(suspended)),
                ("unknown_condition_sources", number(unknown_conditions)),
            ];
            return Ok(reply("abstain", None, domain, totals, details));
        }
    }
    let (id, claim) = selected.expect("candidate or early abstention");
    let ticket = case.and_then(|c| c.tickets.get(id));
    if let Some(t) = ticket {
        if t.anchors != anchors || t.claim != claim {
            return Err("case already has a different prediction".into());
        }
    } else {
        save(path, scope, op, id, input, Some(&claim), false)?;
    }
    let source = &bank.rules[id];
    let mut provenance = vec![
        ("domain", string(&source.domain)),
        ("observed", row(&source.observed)),
        ("evidence", string(&source.evidence)),
    ];
    if let Some(grounding) = &source.grounding {
        provenance.push(("grounding", grounding.source_json()));
    }
    let assessment = bank.assessment(id, domain, &target);
    let mut details = assessment.details();
    details.extend([
        ("case", string(&case_key.1)),
        ("source", object(provenance)),
        (
            "endpoint_basis",
            string(if target.grounding.is_some() {
                "declared_roles"
            } else {
                "structure_only"
            }),
        ),
        ("claim", row(&claim)),
        ("issued", Json::Bool(ticket.is_none())),
        ("considered", number(considered)),
        ("screened_out", number(screened_out)),
    ]);
    Ok(reply(
        "hypothesis",
        Some(id),
        domain,
        assessment.counts,
        details,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::Path,
        sync::atomic::{AtomicU64, Ordering},
    };

    struct NativeBank(PathBuf);
    impl NativeBank {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "instinct-analogy-bank-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            Self(dir.join("test.hxdb"))
        }
        fn call(&self, op: &str, input: &Json) -> Result<Json, String> {
            parse_json(&run_scoped(
                &self.0,
                op,
                input,
                &eligibility::Scope::default(),
            )?)
        }
    }
    impl Drop for NativeBank {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.0.parent().unwrap_or(Path::new("")));
        }
    }

    fn source(id: &str, reverse: bool) -> Json {
        let observed = if reverse {
            ["C", "end", "A"]
        } else {
            ["A", "end", "C"]
        };
        object(vec![
            ("id", string(id)),
            ("domain", string("source")),
            (
                "context",
                parse_json(r#"[["A","left","B"],["B","right","C"]]"#).unwrap(),
            ),
            (
                "observed",
                Json::Arr(observed.iter().map(|s| string(s)).collect()),
            ),
            ("evidence", string("Measured once.")),
        ])
    }
    fn target(domain: &str, case: &str) -> Json {
        object(vec![
            ("domain", string(domain)),
            ("case", string(case)),
            ("outcome_relation", string("arrives")),
            (
                "facts",
                parse_json(r#"[["1","led","2"],["2","took","3"]]"#).unwrap(),
            ),
        ])
    }
    fn add(mut v: Json, k: &str, value: Json) -> Json {
        let Json::Obj(f) = &mut v else { unreachable!() };
        f.push((k.into(), value));
        v
    }
    fn edit(mut v: Json, k: &str, value: Json) -> Json {
        let Json::Obj(f) = &mut v else { unreachable!() };
        f.iter_mut().find(|f| f.0 == k).unwrap().1 = value;
        v
    }
    fn explicit(domain: &str, case: &str) -> Json {
        add(
            add(target(domain, case), "id", string("rule")),
            "roles",
            Json::Obj(vec![]),
        )
    }
    fn feedback(domain: &str, case: &str, claim: Json, confirmed: bool) -> Json {
        object(vec![
            ("id", string("rule")),
            ("domain", string(domain)),
            ("case", string(case)),
            ("claim", claim),
            ("confirmed", Json::Bool(confirmed)),
            ("evidence", string("Observed by direct inspection.")),
        ])
    }

    #[test]
    fn observable_roles_apply_to_grounded_and_legacy_lessons_on_both_paths() {
        let bank = NativeBank::new();
        let endpoints = |subject: &str, object_id: &str| {
            object(vec![
                ("intervention", string(subject)),
                ("measurement", string(object_id)),
            ])
        };
        let rule = add(source("rule", false), "grounding", endpoints("A", "C"));
        bank.call("learn", &rule).unwrap();
        let target = explicit("dst", "no-metadata");
        assert_eq!(
            name(&bank.call("predict", &target).unwrap(), "reason").unwrap(),
            "target_grounding_required"
        );
        let target = self::target("dst", "discovery-no-metadata");
        assert_eq!(
            name(&bank.call("discover", &target).unwrap(), "decision").unwrap(),
            "abstain"
        );
        // Both directed chains 1→2→3 and 4→2→3 fit the source. Only 1 is an actuator.
        let two = parse_json(r#"[["1","led","2"],["4","led","2"],["2","took","3"]]"#).unwrap();
        let target = add(
            edit(explicit("dst", "anchored"), "facts", two.clone()),
            "grounding",
            endpoints("1", "3"),
        );
        assert_eq!(
            bank.call("predict", &target).unwrap().get("claim"),
            Some(&row(&["1".into(), "arrives".into(), "3".into()]))
        );
        let target = add(
            edit(
                self::target("dst", "discovery-anchored"),
                "facts",
                two.clone(),
            ),
            "grounding",
            endpoints("1", "3"),
        );
        assert_eq!(
            bank.call("discover", &target).unwrap().get("claim"),
            Some(&row(&["1".into(), "arrives".into(), "3".into()]))
        );
        let mut both = endpoints("1", "3");
        both = edit(both, "intervention", parse_json(r#"["4","1"]"#).unwrap());
        let target = add(
            edit(self::target("dst", "ambiguous"), "facts", two),
            "grounding",
            both,
        );
        assert_eq!(
            name(&bank.call("discover", &target).unwrap(), "reason").unwrap(),
            "ambiguous"
        );

        let legacy = NativeBank::new();
        legacy.call("learn", &source("rule", false)).unwrap();
        for (op, target) in [
            ("discover", self::target("old", "a")),
            ("predict", explicit("old", "b")),
        ] {
            let input = add(target, "grounding", endpoints("2", "3"));
            assert_eq!(
                name(&legacy.call(op, &input).unwrap(), "decision").unwrap(),
                "abstain"
            );
        }
    }

    #[test]
    fn discovery_validates_target_before_eligibility_screening() {
        let bank = NativeBank::new();
        let target = target("dst", "no-lessons");
        for bad in [
            edit(target.clone(), "outcome_relation", string(&"x".repeat(129))),
            edit(
                target.clone(),
                "facts",
                Json::Arr(
                    (0..97)
                        .map(|n| row(&["a".into(), "p".into(), n.to_string()]))
                        .collect(),
                ),
            ),
            add(
                target.clone(),
                "grounding",
                parse_json(r#"{"intervention":"absent","measurement":"3"}"#).unwrap(),
            ),
            add(
                target.clone(),
                "grounding",
                parse_json(r#"{"intervention":"1","measurement":"3","unknown":1}"#).unwrap(),
            ),
        ] {
            assert!(bank.call("discover", &bad).is_err());
        }
    }

    #[test]
    fn grounding_validates_metadata_and_freezes_the_issued_case() {
        let bank = NativeBank::new();
        let ground = |literal: &str| parse_json(literal).unwrap();
        for invalid in [
            r#"{"intervention":"C","measurement":"A"}"#,
            r#"{"intervention":"A"}"#,
            r#"{"intervention":"A","measurement":"C","extra":{}}"#,
            r#"{"intervention":"A","measurement":"C","conditions":{"temperature":3}}"#,
        ] {
            assert!(bank
                .call(
                    "learn",
                    &add(source("rule", false), "grounding", ground(invalid))
                )
                .is_err());
        }
        bank.call("learn", &source("rule", false)).unwrap();
        for invalid in [
            r#"{"intervention":"not-a-node","measurement":"3"}"#,
            r#"{"intervention":[],"measurement":"3"}"#,
            r#"{"intervention":["1","1"],"measurement":"3"}"#,
        ] {
            assert!(bank
                .call(
                    "discover",
                    &add(target("dst", "bad"), "grounding", ground(invalid))
                )
                .is_err());
        }
        let target = target("dst", "case");
        let narrow = ground(r#"{"intervention":"1","measurement":"3","conditions":{"mode":"on"}}"#);
        assert_eq!(
            name(
                &bank
                    .call("discover", &add(target.clone(), "grounding", narrow))
                    .unwrap(),
                "decision"
            )
            .unwrap(),
            "hypothesis"
        );
        let same =
            ground(r#"{"intervention":["1"],"measurement":["3"],"conditions":{"mode":"on"}}"#);
        assert_eq!(
            bank.call("discover", &add(target.clone(), "grounding", same))
                .unwrap()
                .get("issued"),
            Some(&Json::Bool(false))
        );
        let different =
            ground(r#"{"intervention":"1","measurement":["2","3"],"conditions":{"mode":"on"}}"#);
        assert!(bank
            .call("discover", &add(target.clone(), "grounding", different))
            .is_err());
        assert!(bank.call("discover", &target).is_err());
    }

    #[test]
    fn native_bank_preserves_case_and_scope_across_retries() {
        let bank = NativeBank::new();
        let request = explicit("train", "one");
        assert_eq!(
            name(&bank.call("predict", &request).unwrap(), "decision").unwrap(),
            "abstain"
        );
        let s = source("rule", false);
        bank.call("learn", &s).unwrap();
        bank.call("learn", &s).unwrap();
        assert!(bank.call("learn", &source("rule", true)).is_err());
        let hypothesis = bank.call("predict", &request).unwrap();
        let provenance = field(&hypothesis, "source").unwrap();
        assert_eq!(name(provenance, "domain").unwrap(), "source");
        assert_eq!(name(provenance, "evidence").unwrap(), "Measured once.");
        assert_eq!(provenance.get("observed"), s.get("observed"));
        let claim = field(&hypothesis, "claim").unwrap().clone();
        assert_eq!(claim, parse_json(r#"["1","arrives","3"]"#).unwrap());
        let mut reordered = field(&request, "facts").unwrap().clone();
        let Json::Arr(rows) = &mut reordered else {
            unreachable!()
        };
        rows.reverse();
        assert_eq!(
            bank.call("predict", &edit(request.clone(), "facts", reordered))
                .unwrap()
                .get("issued"),
            Some(&Json::Bool(false))
        );
        assert!(bank
            .call(
                "predict",
                &edit(request.clone(), "facts", Json::Arr(vec![]))
            )
            .is_err());
        assert!(bank
            .call("observe", &feedback("train", "two", claim.clone(), true))
            .is_err());
        assert!(bank
            .call(
                "observe",
                &feedback(
                    "train",
                    "one",
                    row(&["wrong".into(), "arrives".into(), "3".into()]),
                    true
                )
            )
            .is_err());
        let obs = feedback("train", "one", claim.clone(), true);
        let rec = bank.call("observe", &obs).unwrap();
        assert_eq!(rec.get("confirmed"), Some(&number(1)));
        assert_eq!(
            bank.call("observe", &obs).unwrap().get("stored"),
            Some(&Json::Bool(false))
        );
        assert!(bank
            .call(
                "observe",
                &edit(obs.clone(), "evidence", string("Changed evidence."))
            )
            .is_err());
        assert!(bank
            .call("observe", &edit(obs, "confirmed", Json::Bool(false)))
            .is_err());
        assert_eq!(
            name(&bank.call("predict", &request).unwrap(), "reason").unwrap(),
            "case_already_observed"
        );
        for scope in [
            eligibility::Scope {
                project: "different".into(),
                ..Default::default()
            },
            eligibility::Scope {
                persona: "different".into(),
                ..Default::default()
            },
        ] {
            let response =
                parse_json(&run_scoped(&bank.0, "predict", &request, &scope).unwrap()).unwrap();
            assert_eq!(name(&response, "reason").unwrap(), "unknown_lesson");
        }
        bank.call("predict", &explicit("train", "two")).unwrap();
        bank.call("observe", &feedback("train", "two", claim, false))
            .unwrap();
        let blocked = bank.call("predict", &explicit("train", "three")).unwrap();
        assert_eq!(
            name(&blocked, "reason").unwrap(),
            "refuted_in_target_domain"
        );
        assert_eq!(
            (blocked.get("confirmed"), blocked.get("refuted")),
            (Some(&number(1)), Some(&number(1)))
        );
        assert_eq!(
            name(
                &bank.call("predict", &explicit("other", "three")).unwrap(),
                "decision"
            )
            .unwrap(),
            "hypothesis"
        );
        let counterexample = field(&blocked, "counterexample").unwrap();
        assert_eq!(name(counterexample, "case").unwrap(), "two");
        assert_eq!(name(counterexample, "id").unwrap(), "rule");
        assert_eq!(
            name(counterexample, "evidence").unwrap(),
            "Observed by direct inspection."
        );
        let auto = bank.call("discover", &target("train", "unused")).unwrap();
        assert_eq!(auto.get("suspended_sources"), Some(&number(1)));
        assert!(auto.get("counterexample").is_none());
        assert_eq!(
            name(&auto, "count_scope").unwrap(),
            "all_lessons_in_target_domain"
        );
        assert!(!json_out(&auto).contains("Observed by direct inspection."));
        assert!(super::super::load(&bank.0).unwrap().is_empty());
        assert_eq!(journal::read(&bank.0).unwrap().lines().count(), 6);
    }

    #[test]
    fn discovery_persists_one_consensus_and_abstains_on_conflict_or_cap() {
        let bank = NativeBank::new();
        bank.call("learn", &source("z", false)).unwrap();
        let one = target("train", "one");
        let first = bank.call("discover", &one).unwrap();
        assert_eq!(name(&first, "id").unwrap(), "z");
        bank.call("learn", &source("a", false)).unwrap();
        let retry = bank.call("discover", &one).unwrap();
        assert_eq!(name(&retry, "id").unwrap(), "z");
        assert_eq!(retry.get("issued"), Some(&Json::Bool(false)));
        let next = bank.call("discover", &target("train", "two")).unwrap();
        assert_eq!(name(&next, "id").unwrap(), "a");
        bank.call("learn", &source("reverse", true)).unwrap();
        let snapshot = journal::read(&bank.0).unwrap();
        let clash = bank.call("discover", &target("train", "three")).unwrap();
        assert_eq!(
            name(&clash, "reason").unwrap(),
            "conflicting_source_hypotheses"
        );
        assert_eq!(snapshot, journal::read(&bank.0).unwrap());
        for i in 0..14 {
            bank.call("learn", &source(&format!("extra-{i}"), false))
                .unwrap();
        }
        let limit = bank.call("discover", &target("train", "three")).unwrap();
        assert_eq!(
            name(&limit, "reason").unwrap(),
            "too_many_lessons_use_explicit_predict"
        );
    }

    #[test]
    fn screen_discards_impossible_rules_before_charging_matcher_budget() {
        let bank = NativeBank::new();
        for n in 0..20 {
            let rule = edit(
                edit(
                    source(&format!("loop-{n}"), false),
                    "context",
                    parse_json(r#"[["P","linked","P"]]"#).unwrap(),
                ),
                "observed",
                parse_json(r#"["P","end","P"]"#).unwrap(),
            );
            bank.call("learn", &rule).unwrap();
        }
        bank.call("learn", &source("chain", false)).unwrap();
        let result = bank.call("discover", &target("train", "one")).unwrap();
        assert_eq!(name(&result, "id").unwrap(), "chain");
        assert_eq!(result.get("considered"), Some(&number(1)));
        assert_eq!(result.get("screened_out"), Some(&number(20)));
    }

    #[test]
    fn outcome_predicate_filter_uses_local_relation_names() {
        let source = Shape::new(&[["a".into(), "feeds".into(), "b".into()]], "feeds");
        let facts = [["x".into(), "lights".into(), "y".into()]];
        assert!(source.could_fit(&Shape::new(&facts, "lights")));
        assert!(!source.could_fit(&Shape::new(&facts, "heats")));
        let other = Shape::new(&[["a".into(), "feeds".into(), "b".into()]], "powers");
        assert!(other.could_fit(&Shape::new(&facts, "heats")));
        assert!(!other.could_fit(&Shape::new(&facts, "lights")));
    }

    #[test]
    fn contrast_sees_only_adjudicated_cases_for_the_named_source_and_target() {
        let bank = NativeBank::new();
        bank.call("learn", &source("rule", false)).unwrap();
        bank.call("learn", &source("sibling", false)).unwrap();
        for (domain, case, id, observed) in [
            ("train", "completed", "rule", true),
            ("train", "pending", "rule", false),
            ("different", "other-domain", "rule", true),
            ("train", "other-source", "sibling", true),
        ] {
            let prediction = edit(explicit(domain, case), "id", string(id));
            let h = bank.call("predict", &prediction).unwrap();
            if observed {
                let obs = edit(
                    feedback(domain, case, field(&h, "claim").unwrap().clone(), true),
                    "id",
                    string(id),
                );
                bank.call("observe", &obs).unwrap();
            }
        }
        let snapshot = journal::read(&bank.0).unwrap();
        let request = object(vec![
            ("id", string("rule")),
            ("domain", string("train")),
            ("measurements", Json::Arr(vec![string("colour")])),
            ("holdouts", Json::Arr(vec![])),
        ]);
        let result = bank.call("contrast", &request).unwrap();
        assert_eq!(result.get("train_confirmed"), Some(&number(1)));
        assert_eq!(result.get("train_refuted"), Some(&number(0)));
        for unknown in ["pending", "other-domain", "other-source"] {
            assert!(bank
                .call(
                    "contrast",
                    &edit(
                        request.clone(),
                        "holdouts",
                        Json::Arr(vec![string(unknown)])
                    )
                )
                .is_err());
        }
        assert_eq!(journal::read(&bank.0).unwrap(), snapshot);
    }

    #[test]
    fn two_machine_partitions_and_portable_history_reuse_ids_without_crossing() {
        let bank = NativeBank::new();
        let scoped = |machine: &str, op: &str, input: &Json| -> Result<Json, String> {
            let scope = eligibility::Scope {
                machine: machine.into(),
                ..Default::default()
            };
            parse_json(&run_scoped(&bank.0, op, input, &scope)?)
        };
        let request = explicit("train", "one");
        scoped("A", "learn", &source("rule", false)).unwrap();
        let h = scoped("A", "predict", &request).unwrap();
        let claim = field(&h, "claim").unwrap().clone();
        let outcome = feedback("train", "one", claim.clone(), false);
        for machine in ["B", ""] {
            assert_eq!(
                name(&scoped(machine, "predict", &request).unwrap(), "reason").unwrap(),
                "unknown_lesson"
            );
            assert!(scoped(machine, "observe", &outcome).is_err());
        }
        scoped("A", "observe", &outcome).unwrap();
        for (machine, reverse) in [("B", true), ("", false)] {
            scoped(machine, "learn", &source("rule", reverse)).unwrap();
            let h = scoped(machine, "discover", &target("train", "one")).unwrap();
            assert_eq!(name(&h, "decision").unwrap(), "hypothesis");
            assert_eq!(h.get("refuted"), Some(&number(0)));
            assert_eq!(field(&h, "claim").unwrap() == &claim, !reverse);
        }
        let contrast = object(vec![
            ("id", string("rule")),
            ("domain", string("train")),
            ("measurements", Json::Arr(vec![string("colour")])),
            ("holdouts", Json::Arr(vec![])),
        ]);
        let a = scoped("A", "contrast", &contrast).unwrap();
        assert_eq!(a.get("train_refuted"), Some(&number(1)));
        for machine in ["B", ""] {
            assert!(scoped(machine, "contrast", &contrast).is_err());
        }
        let stopped = scoped("A", "predict", &explicit("train", "new")).unwrap();
        assert_eq!(
            name(&stopped, "reason").unwrap(),
            "refuted_in_target_domain"
        );
        let records = journal::read(&bank.0).unwrap();
        let tags: Vec<_> = records
            .lines()
            .map(|line| parse_json(line).unwrap().get("machine").cloned())
            .collect();
        assert_eq!(tags.iter().filter(|v| v.is_none()).count(), 2);
        assert_eq!(tags.iter().filter(|v| **v == Some(string("A"))).count(), 3);
        assert_eq!(tags.iter().filter(|v| **v == Some(string("B"))).count(), 2);
    }

    #[test]
    fn corrupt_machine_tags_never_fall_back_to_portable() {
        for value in [Json::Null, Json::Bool(false), string(""), string(" A ")] {
            let b = NativeBank::new();
            b.call("learn", &source("rule", false)).unwrap();
            let event = parse_json(journal::read(&b.0).unwrap().lines().next().unwrap()).unwrap();
            journal::append(&b.0, &json_out(&add(event, "machine", value))).unwrap();
            assert!(b
                .call("discover", &target("train", "one"))
                .unwrap_err()
                .contains("machine"));
        }
        let duplicate = object(vec![("machine", string("A")), ("machine", string("B"))]);
        assert!(stored_machine(&duplicate).is_err());
    }

    #[test]
    fn simultaneous_native_observations_count_once() {
        let bank = NativeBank::new();
        bank.call("learn", &source("rule", false)).unwrap();
        let h = bank.call("predict", &explicit("train", "one")).unwrap();
        let o = feedback("train", "one", field(&h, "claim").unwrap().clone(), true);
        std::thread::scope(|s| {
            let mut workers = Vec::new();
            for _ in 0..8 {
                workers.push(s.spawn(|| bank.call("observe", &o).unwrap()));
            }
            let writes = workers
                .into_iter()
                .map(|t| t.join().unwrap())
                .filter(|r| r.get("stored") == Some(&Json::Bool(true)))
                .count();
            assert_eq!(writes, 1);
        });
        let next = bank.call("predict", &explicit("train", "two")).unwrap();
        assert_eq!(next.get("confirmed"), Some(&number(1)));
    }

    fn in_setup(request: Json, actuator: &str, meter: &str, values: &[(&str, &str)]) -> Json {
        let categories = Json::Obj(
            values
                .iter()
                .map(|(k, v)| (k.to_string(), string(v)))
                .collect(),
        );
        add(
            request,
            "grounding",
            object(vec![
                ("intervention", string(actuator)),
                ("measurement", string(meter)),
                ("conditions", categories),
            ]),
        )
    }

    #[test]
    fn feedback_counts_only_matching_complete_setups_and_preserves_a_global_refutation() {
        let b = NativeBank::new();
        let source = in_setup(
            source("rule", false),
            "A",
            "C",
            &[("carrier", "wire"), ("regime", "steady")],
        );
        b.call("learn", &source).unwrap();
        let timed = [("carrier", "rail"), ("regime", "timed")];
        let direct = [("carrier", "rail"), ("regime", "direct")];
        let ask = |c: &str, conditions: &[(&str, &str)]| {
            in_setup(explicit("train", c), "1", "3", conditions)
        };
        let discover = |c: &str, conditions: &[(&str, &str)]| {
            in_setup(target("train", c), "1", "3", conditions)
        };
        let claim = b
            .call("predict", &ask("old", &timed))
            .unwrap()
            .get("claim")
            .unwrap()
            .clone();
        b.call("observe", &feedback("train", "old", claim.clone(), true))
            .unwrap();
        b.call("predict", &ask("delay", &timed)).unwrap();
        let negative = edit(
            feedback("train", "delay", claim.clone(), false),
            "evidence",
            string("Missed connection."),
        );
        b.call("observe", &negative).unwrap();
        assert_eq!(
            b.call("observe", &negative).unwrap().get("stored"),
            Some(&Json::Bool(false))
        );
        assert!(b
            .call(
                "observe",
                &add(negative.clone(), "refutation_scope", string("global"))
            )
            .is_err());
        let next = b.call("predict", &ask("new", &timed)).unwrap();
        assert_eq!(
            name(&next, "reason").unwrap(),
            "refuted_in_target_conditions"
        );
        assert_eq!(
            (next.get("confirmed"), next.get("refuted")),
            (Some(&number(1)), Some(&number(1)))
        );
        assert_eq!(
            name(field(&next, "counterexample").unwrap(), "evidence").unwrap(),
            "Missed connection."
        );
        for incomplete in [
            vec![("carrier", "bus")],
            vec![("carrier", "bus"), ("different_key", "fast")],
            vec![("carrier", "bus"), ("regime", "UNKNOWN")],
            vec![
                ("carrier", "rail"),
                ("regime", "timed"),
                ("nonce", "different"),
            ],
        ] {
            let open = b.call("predict", &ask("probe", &incomplete)).unwrap();
            assert_eq!(name(&open, "reason").unwrap(), "condition_scope_unknown");
            assert!(open.get("counterexample").is_none());
        }
        let other = b.call("discover", &discover("fast", &direct)).unwrap();
        assert_eq!(name(&other, "decision").unwrap(), "hypothesis");
        assert_eq!(
            (other.get("confirmed"), other.get("refuted")),
            (Some(&number(0)), Some(&number(0)))
        );
        assert_eq!(
            (
                other.get("lesson_domain_confirmed"),
                other.get("lesson_domain_refuted")
            ),
            (Some(&number(1)), Some(&number(1)))
        );
        assert!(b.call("predict", &ask("delay", &direct)).is_err());
        assert!(b
            .call(
                "observe",
                &add(
                    feedback("train", "fast", claim.clone(), true),
                    "refutation_scope",
                    string("global")
                )
            )
            .is_err());
        let global = add(
            edit(
                feedback("train", "fast", claim.clone(), false),
                "evidence",
                string("All rail modes lack the required edge."),
            ),
            "refutation_scope",
            string("global"),
        );
        b.call("observe", &global).unwrap();
        let remaining = b
            .call(
                "predict",
                &edit(
                    ask("branch", &[("carrier", "bus"), ("regime", "direct")]),
                    "outcome_relation",
                    string("new-metric"),
                ),
            )
            .unwrap();
        assert_eq!(
            name(&remaining, "reason").unwrap(),
            "refuted_in_target_domain"
        );
        assert_eq!(
            name(field(&remaining, "counterexample").unwrap(), "case").unwrap(),
            "fast"
        );
        let generic = b.call("discover", &discover("other", &direct)).unwrap();
        assert_eq!(generic.get("suspended_sources"), Some(&number(1)));
        assert!(generic.get("counterexample").is_none());
        let another = in_setup(explicit("other", "T"), "1", "3", &timed);
        assert_eq!(
            name(&b.call("predict", &another).unwrap(), "decision").unwrap(),
            "hypothesis"
        );
    }

    #[test]
    fn replay_never_reinterprets_an_unversioned_negative_as_narrow() {
        let b = NativeBank::new();
        b.call(
            "learn",
            &in_setup(source("rule", false), "A", "C", &[("mode", "wet")]),
        )
        .unwrap();
        let req = in_setup(explicit("train", "before"), "1", "3", &[("mode", "dry")]);
        let claim = b
            .call("predict", &req)
            .unwrap()
            .get("claim")
            .unwrap()
            .clone();
        let historical = object(vec![
            ("kind", string(KIND)),
            ("project", string("")),
            ("persona", string("")),
            ("op", string("observe")),
            ("id", string("rule")),
            ("input", feedback("train", "before", claim, false)),
        ]);
        journal::append(&b.0, &json_out(&historical)).unwrap();
        let changed = in_setup(
            edit(
                explicit("train", "later"),
                "outcome_relation",
                string("other-metric"),
            ),
            "1",
            "3",
            &[("mode", "wet")],
        );
        let no = b.call("predict", &changed).unwrap();
        assert_eq!(name(&no, "reason").unwrap(), "refuted_in_target_domain");
        assert_eq!(
            name(field(&no, "counterexample").unwrap(), "case").unwrap(),
            "before"
        );
        for scope in [
            eligibility::Scope {
                project: "other".into(),
                ..Default::default()
            },
            eligibility::Scope {
                machine: "other".into(),
                ..Default::default()
            },
        ] {
            let unseen =
                parse_json(&run_scoped(&b.0, "predict", &changed, &scope).unwrap()).unwrap();
            assert_eq!(name(&unseen, "reason").unwrap(), "unknown_lesson");
        }
    }

    #[test]
    fn feedback_on_output_bytes_does_not_disqualify_recipe_reruns() {
        let bank = NativeBank::new();
        let setup = [("mode", "stable")];
        bank.call("learn", &in_setup(source("rule", false), "A", "C", &setup))
            .unwrap();
        let ask = |case: &str, relation: &str| {
            let prediction = edit(
                explicit("recipes", case),
                "outcome_relation",
                string(relation),
            );
            in_setup(prediction, "1", "3", &setup)
        };
        let output = "changes-output-bytes";
        let execution = "reruns-recipe";
        let first = bank.call("predict", &ask("unchanged", output)).unwrap();
        let claim = field(&first, "claim").unwrap().clone();
        bank.call("observe", &feedback("recipes", "unchanged", claim, false))
            .unwrap();

        let next = bank.call("predict", &ask("second", execution)).unwrap();
        assert_eq!(name(&next, "decision").unwrap(), "hypothesis");
        assert_eq!(name(&next, "outcome_relation").unwrap(), execution);
        assert_eq!(next.get("refuted"), Some(&number(0)));
        assert_eq!(next.get("lesson_domain_refuted"), Some(&number(1)));
        assert!(next.get("counterexample").is_none());
        let next_claim = field(&next, "claim").unwrap().clone();
        bank.call("observe", &feedback("recipes", "second", next_claim, true))
            .unwrap();

        let original = bank.call("predict", &ask("check-again", output)).unwrap();
        assert_eq!(
            name(&original, "reason").unwrap(),
            "refuted_in_target_conditions"
        );
        assert_eq!(original.get("confirmed"), Some(&number(0)));
        assert_eq!(original.get("lesson_domain_confirmed"), Some(&number(1)));
        let example = field(&original, "counterexample").unwrap();
        assert_eq!(name(example, "outcome_relation").unwrap(), output);
        assert_eq!(name(example, "case").unwrap(), "unchanged");
    }
}
