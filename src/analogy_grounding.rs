//! Declared apparatus roles are admissible endpoints for a hypothesis.
use super::{field, fields, name, Json, Triple};
use std::collections::{BTreeMap, BTreeSet};

#[derive(PartialEq)]
pub(super) struct Grounding {
    pub(super) intervention: BTreeSet<String>,
    pub(super) measurement: BTreeSet<String>,
    pub(super) conditions: BTreeMap<String, String>,
}

fn symbol(value: &str) -> Result<&str, String> {
    if value.is_empty() || value.len() > 128 || value.trim() != value {
        return Err("grounding symbols must be nonempty, trimmed and at most 128 bytes".into());
    }
    Ok(value)
}

fn entity(value: &Json, entities: &BTreeSet<&str>) -> Result<String, String> {
    let id = symbol(
        value
            .as_str()
            .ok_or("grounding endpoints must name entities")?,
    )?;
    if !entities.contains(id) {
        return Err("grounding endpoint does not occur in the facts".into());
    }
    Ok(id.into())
}

fn endpoints(
    value: &Json,
    entities: &BTreeSet<&str>,
    source: bool,
) -> Result<BTreeSet<String>, String> {
    if let Json::Arr(items) = value {
        if source || items.is_empty() || items.len() > 192 {
            return Err(
                "source grounding needs one entity per role; target lists require 1..=192 entities"
                    .into(),
            );
        }
        let mut allowed = BTreeSet::new();
        for item in items {
            if !allowed.insert(entity(item, entities)?) {
                return Err("duplicate grounding endpoint in role".into());
            }
        }
        Ok(allowed)
    } else {
        Ok(BTreeSet::from([entity(value, entities)?]))
    }
}

impl Grounding {
    pub(super) fn source_json(&self) -> Json {
        // Source parsing guarantees exactly one entity for each observed role.
        let mut result = vec![
            (
                "intervention".into(),
                Json::Str(self.intervention.first().unwrap().clone()),
            ),
            (
                "measurement".into(),
                Json::Str(self.measurement.first().unwrap().clone()),
            ),
        ];
        if !self.conditions.is_empty() {
            result.push((
                "conditions".into(),
                Json::Obj(
                    self.conditions
                        .iter()
                        .map(|(key, value)| (key.clone(), Json::Str(value.clone())))
                        .collect(),
                ),
            ));
        }
        Json::Obj(result)
    }

    pub(super) fn parse(
        input: &Json,
        facts: &[Triple],
        observed: Option<&Triple>,
    ) -> Result<Option<Self>, String> {
        let Some(value) = input.get("grounding") else {
            return Ok(None);
        };
        let mut conditions = BTreeMap::new();
        if let Some(raw) = value.get("conditions") {
            fields(value, &["intervention", "measurement", "conditions"])?;
            let Json::Obj(pairs) = raw else {
                return Err("grounding conditions must map names to categorical values".into());
            };
            if pairs.len() > 16 {
                return Err("at most 16 grounding conditions are supported".into());
            }
            for (key, category) in pairs {
                let key = symbol(key)?;
                let value = symbol(
                    category
                        .as_str()
                        .ok_or("condition values must be strings")?,
                )?;
                if conditions
                    .insert(key.to_owned(), value.to_owned())
                    .is_some()
                {
                    return Err("duplicate grounding condition".into());
                }
            }
        } else {
            fields(value, &["intervention", "measurement"])?;
        }
        // Checking source endpoints directly also rejects arrays in a source record.
        if let Some(observed) = observed {
            if name(value, "intervention")? != observed[0]
                || name(value, "measurement")? != observed[2]
            {
                return Err("source grounding must name the observed subject as intervention and object as measurement".into());
            }
        }
        let entities = facts
            .iter()
            .flat_map(|t| [t[0].as_str(), t[2].as_str()])
            .collect();
        let intervention = endpoints(field(value, "intervention")?, &entities, observed.is_some())?;
        let measurement = endpoints(field(value, "measurement")?, &entities, observed.is_some())?;
        Ok(Some(Self {
            intervention,
            measurement,
            conditions,
        }))
    }
}
