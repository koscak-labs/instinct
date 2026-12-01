//! Feedback belongs to one source and target domain. A narrower scope is earned
//! only from complete, pre-prediction categorical metadata on a grounded case.
use super::{number, object, row, string, Bank, Counts, Json, Observation, Rule, Target};
use std::collections::BTreeMap;

type Conditions = BTreeMap<String, String>;

#[derive(Clone, Copy)]
pub(super) enum Scope<'a> {
    Domain,
    Unknown,
    Exact(&'a Conditions, &'a str),
}

fn measured(value: &str) -> bool {
    ![
        "?",
        "unknown",
        "ambiguous",
        "unmeasured",
        "missing",
        "unspecified",
        "unavailable",
        "unresolved",
        "n/a",
        "null",
    ]
    .iter()
    .any(|reserved| value.eq_ignore_ascii_case(reserved))
}

pub(super) fn scope<'a>(rule: &Rule, target: &'a Target) -> Scope<'a> {
    let Some(source) = rule
        .grounding
        .as_ref()
        .map(|g| &g.conditions)
        .filter(|c| !c.is_empty())
    else {
        return Scope::Domain;
    };
    let Some(actual) = target.grounding.as_ref().map(|g| &g.conditions) else {
        return Scope::Unknown;
    };
    if source.keys().eq(actual.keys())
        && source.values().chain(actual.values()).all(|v| measured(v))
    {
        Scope::Exact(actual, &target.relation)
    } else {
        Scope::Unknown
    }
}

impl Counts {
    pub(super) fn record(&mut self, confirmed: bool) {
        if confirmed {
            self.confirmed += 1;
        } else {
            self.refuted += 1;
        }
    }
}

#[derive(Default)]
struct Bucket {
    counts: Counts,
    first_refutation: Option<String>,
}

#[derive(Default)]
pub(super) struct Feedback {
    pub(super) total: Counts,
    broad: Bucket,
    conditional: BTreeMap<Conditions, BTreeMap<String, Bucket>>,
}

impl Feedback {
    pub(super) fn record(
        &mut self,
        conditions: Option<(&Conditions, &str)>,
        case: &str,
        observed: &Observation,
    ) {
        self.total.record(observed.confirmed);
        let bucket = match conditions {
            Some((c, relation)) => self
                .conditional
                .entry(c.clone())
                .or_default()
                .entry(relation.to_owned())
                .or_default(),
            None => &mut self.broad,
        };
        bucket.counts.record(observed.confirmed);
        if !observed.confirmed && bucket.first_refutation.is_none() {
            bucket.first_refutation = Some(case.into());
        }
    }
}

pub(super) struct Assessment<'a> {
    pub(super) counts: Counts,
    pub(super) total: Counts,
    profile: Scope<'a>,
    blocked: Option<(&'static str, &'a str)>,
}

impl<'a> Assessment<'a> {
    pub(super) fn rejection(&self) -> Option<&'static str> {
        self.blocked
            .map(|(why, _)| why)
            .or_else(|| matches!(self.profile, Scope::Unknown).then_some("condition_scope_unknown"))
    }

    pub(super) fn refuted(&self) -> bool {
        self.blocked.is_some()
    }

    pub(super) fn details(&self) -> Vec<(&'static str, Json)> {
        let mut fields = vec![
            ("lesson_domain_confirmed", number(self.total.confirmed)),
            ("lesson_domain_refuted", number(self.total.refuted)),
        ];
        match self.profile {
            Scope::Domain => {}
            Scope::Unknown => fields.push(("count_scope", string("unresolved_conditions"))),
            Scope::Exact(c, relation) => {
                fields.push(("outcome_relation", string(relation)));
                fields.push(("count_scope", string("lesson_target_domain_and_conditions")));
                fields.push((
                    "conditions",
                    Json::Obj(c.iter().map(|(k, v)| (k.clone(), string(v))).collect()),
                ));
            }
        }
        fields
    }

    pub(super) fn decline(&self, bank: &Bank, id: &str, domain: &str, reason: &str) -> String {
        let mut details = self.details();
        details.push(("reason", string(reason)));
        if let Some((blocked, case_id)) = self.blocked.filter(|(r, _)| *r == reason) {
            let case = &bank.cases[&(domain.into(), case_id.into())];
            let ticket = &case.tickets[id];
            let obs = ticket
                .outcome
                .as_ref()
                .expect("counterexample index points to an observation");
            let mut fields = vec![
                ("id", string(id)),
                ("domain", string(domain)),
                ("case", string(case_id)),
                ("claim", row(&ticket.claim)),
                ("evidence", string(&obs.evidence)),
            ];
            if blocked == "refuted_in_target_conditions" {
                fields.push(("refutation_scope", string("conditions")));
                fields.push(("outcome_relation", string(&case.target.relation)));
                if let Scope::Exact(c, _) = self.profile {
                    fields.push((
                        "conditions",
                        Json::Obj(c.iter().map(|(k, v)| (k.clone(), string(v))).collect()),
                    ));
                }
            } else {
                fields.push(("refutation_scope", string("domain")));
            }
            details.push(("counterexample", object(fields)));
        }
        super::reply("abstain", Some(id), domain, self.counts, details)
    }
}

impl Bank {
    pub(super) fn assessment<'a>(
        &'a self,
        id: &str,
        domain: &str,
        target: &'a Target,
    ) -> Assessment<'a> {
        let profile = scope(&self.rules[id], target);
        let feedback = self.feedback.get(&(id.into(), domain.into()));
        let total = feedback.map(|f| f.total).unwrap_or_default();
        let scoped = match (feedback, profile) {
            (Some(f), Scope::Exact(c, relation)) => f
                .conditional
                .get(c)
                .and_then(|by_relation| by_relation.get(relation)),
            _ => None,
        };
        // A broad refutation always applies. Broad confirmations cannot be
        // attributed to a specific setup unless that setup was recorded.
        let broad = feedback.map(|f| &f.broad);
        let mut counts = scoped.map(|s| s.counts).unwrap_or_default();
        if matches!(profile, Scope::Domain) {
            counts = total;
        } else {
            counts.refuted += broad.map_or(0, |b| b.counts.refuted);
        }
        let blocked = broad
            .and_then(|b| b.first_refutation.as_deref())
            .map(|case| ("refuted_in_target_domain", case))
            .or_else(|| {
                scoped
                    .and_then(|b| b.first_refutation.as_deref())
                    .map(|case| ("refuted_in_target_conditions", case))
            });
        Assessment {
            counts,
            total,
            profile,
            blocked,
        }
    }
}
