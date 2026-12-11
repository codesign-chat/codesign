use crate::components::{ComponentSpec, PropSpec, SlotSpec};
use crate::registry::plugin::{ComponentPack, ComponentPlugin};
use crate::registry::{core_pack, dashboard_pack};
use crate::ComponentDetail;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock, RwLock};
use strsim::jaro_winkler;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    DuplicateComponent(String),
    PackConflict(String),
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegistryError::DuplicateComponent(name) => {
                write!(f, "Component '{name}' is already registered")
            }
            RegistryError::PackConflict(name) => write!(f, "Component '{name}' pack conflict"),
        }
    }
}

impl std::error::Error for RegistryError {}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentSearchMatch {
    pub name: &'static str,
    pub pack: ComponentPack,
    pub when_to_use: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub when_not_to_use: Option<&'static str>,
    pub variants: &'static [&'static str],
    pub props_schema: &'static [PropSpec],
    pub slots: &'static [SlotSpec],
    pub example: serde_json::Value,
    pub reason: String,
    #[serde(skip_serializing)]
    pub score: f64,
}

pub struct ComponentRegistry {
    plugins: BTreeMap<String, Arc<dyn ComponentPlugin>>,
    order: Vec<String>,
}

impl Default for ComponentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ComponentRegistry {
    pub fn new() -> Self {
        Self {
            plugins: BTreeMap::new(),
            order: Vec::new(),
        }
    }

    pub fn register(&mut self, plugin: Arc<dyn ComponentPlugin>) -> Result<(), RegistryError> {
        let name = plugin.name().to_string();
        if self.plugins.contains_key(&name) {
            return Err(RegistryError::DuplicateComponent(name));
        }
        self.order.push(name.clone());
        self.plugins.insert(name, plugin);
        Ok(())
    }

    pub fn register_idempotent(
        &mut self,
        plugin: Arc<dyn ComponentPlugin>,
    ) -> Result<bool, RegistryError> {
        let name = plugin.name().to_string();
        if let Some(existing) = self.plugins.get(&name) {
            if existing.pack() != plugin.pack() {
                return Err(RegistryError::PackConflict(name));
            }
            return Ok(false);
        }
        self.order.push(name.clone());
        self.plugins.insert(name, plugin);
        Ok(true)
    }

    pub fn register_pack(
        &mut self,
        plugins: Vec<Arc<dyn ComponentPlugin>>,
    ) -> Result<(), RegistryError> {
        for p in plugins {
            self.register(p)?;
        }
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn ComponentPlugin>> {
        self.plugins.get(name).cloned()
    }

    pub fn all_plugins(&self) -> Vec<Arc<dyn ComponentPlugin>> {
        self.order
            .iter()
            .filter_map(|name| self.plugins.get(name).cloned())
            .collect()
    }

    pub fn all_specs(&self) -> Vec<ComponentSpec> {
        self.all_plugins().into_iter().map(|p| p.spec()).collect()
    }

    pub fn get_compact_summaries(&self, packs: Option<&[ComponentPack]>) -> Vec<String> {
        let explicit = packs.map(|l| !l.is_empty()).unwrap_or(false);
        let active_packs: Vec<ComponentPack> = match packs {
            Some(list) if !list.is_empty() => list.to_vec(),
            _ => vec![ComponentPack::Core],
        };
        self.all_plugins()
            .into_iter()
            .filter(|p| active_packs.contains(&p.pack()))
            .map(|p| {
                let spec = p.spec();
                if explicit {
                    if let Some(avoid) = p.when_not_to_use() {
                        return format!("{} [avoid: {}]", spec.compact_signature, avoid);
                    }
                }
                spec.compact_signature.to_string()
            })
            .collect()
    }

    pub fn get_detailed_specs(
        &self,
        names: &[String],
        include_examples: bool,
    ) -> Vec<ComponentDetail> {
        self.all_plugins()
            .into_iter()
            .filter(|p| names.iter().any(|n| n.eq_ignore_ascii_case(p.name())))
            .map(|p| {
                let spec = p.spec();
                let example_props = if include_examples {
                    serde_json::from_str(spec.example_props_json).unwrap_or_else(|_| serde_json::json!({}))
                } else {
                    serde_json::json!({})
                };
                ComponentDetail { spec, example_props }
            })
            .collect()
    }

    pub fn search(
        &self,
        query: &str,
        pack: Option<ComponentPack>,
        limit: usize,
    ) -> Vec<ComponentSearchMatch> {
        let q = query.trim().to_ascii_lowercase();
        let cap = limit.clamp(1, 8);
        let tokens: Vec<&str> = q
            .split(|c: char| c.is_whitespace() || c == ',' || c == '/' || c == '、')
            .filter(|t| !t.is_empty())
            .collect();

        let mut matches: Vec<ComponentSearchMatch> = self
            .all_plugins()
            .into_iter()
            .filter(|p| pack.map(|pk| p.pack() == pk).unwrap_or(true))
            .filter_map(|p| {
                let name_lower = p.name().to_ascii_lowercase();
                let when_lower = p.when_to_use().to_ascii_lowercase();
                let tags = p.tags();

                let mut score = 0.0_f64;
                let mut reasons: Vec<String> = Vec::new();

                if q.is_empty() {
                    score = 1.0;
                    reasons.push("all components".to_string());
                } else {
                    if name_lower == q {
                        score += 120.0;
                        reasons.push(format!("exact name '{}'", p.name()));
                    } else if name_lower.contains(&q) {
                        score += 65.0;
                        reasons.push(format!("name matches '{}'", q));
                    }

                    for tok in &tokens {
                        if name_lower == *tok {
                            score += 90.0;
                            reasons.push(format!("name '{}'", p.name()));
                        } else if name_lower.contains(tok) {
                            score += 45.0;
                            reasons.push(format!("name contains '{}'", tok));
                        }

                        for tag in tags {
                            let tag_l = tag.to_ascii_lowercase();
                            if tag_l == *tok {
                                score += 60.0;
                                reasons.push(format!("tag '{}'", tag));
                            } else if tag_l.contains(tok) || tok.contains(&tag_l) {
                                score += 38.0;
                                reasons.push(format!("tag '{}'", tag));
                            }
                        }

                        if when_lower.contains(tok) {
                            score += 24.0;
                            reasons.push(format!("usage matches '{}'", tok));
                        }
                    }

                    // Full-query substring match on tags / when_to_use (helps CJK queries without spaces)
                    for tag in tags {
                        let tag_l = tag.to_ascii_lowercase();
                        if tag_l == q {
                            score += 80.0;
                            reasons.push(format!("tag '{}'", tag));
                        } else if tag_l.contains(&q) || q.contains(&tag_l) {
                            score += 48.0;
                            reasons.push(format!("tag '{}'", tag));
                        }
                    }
                    if when_lower.contains(&q) {
                        score += 30.0;
                        reasons.push("whenToUse match".to_string());
                    }

                    let sim = jaro_winkler(&name_lower, &q);
                    if sim >= 0.72 {
                        score += 28.0 * sim;
                        reasons.push(format!("fuzzy name ({:.0}%)", sim * 100.0));
                    }
                }

                if score <= 0.0 {
                    return None;
                }

                reasons.dedup();
                let spec = p.spec();
                let example = serde_json::to_value(p.example_node()).unwrap_or_else(|_| serde_json::json!({}));
                Some(ComponentSearchMatch {
                    name: p.name(),
                    pack: p.pack(),
                    when_to_use: p.when_to_use(),
                    when_not_to_use: p.when_not_to_use(),
                    variants: spec.variants,
                    props_schema: spec.props,
                    slots: spec.slots,
                    example,
                    reason: reasons.into_iter().take(3).collect::<Vec<_>>().join("; "),
                    score,
                })
            })
            .collect();

        matches.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.cmp(b.name))
        });
        matches.truncate(cap);
        matches
    }
}

static GLOBAL_REGISTRY: OnceLock<RwLock<ComponentRegistry>> = OnceLock::new();

/// Global component registry.
///
/// # Locking invariant
///
/// The underlying [`RwLock`] is writer-preferring: once a writer is queued, a
/// thread that already holds a read guard and tries to acquire the read lock
/// *again* blocks, which deadlocks the queued writer against that held guard.
/// Callers must therefore never hold a read guard across a call that re-enters
/// the registry (`get_component_plugin`, `search_components`, `all_component_names`,
/// ...); scope the guard to the smallest possible block instead.
pub fn global_registry() -> &'static RwLock<ComponentRegistry> {
    GLOBAL_REGISTRY.get_or_init(|| {
        let mut reg = ComponentRegistry::new();
        reg.register_pack(core_pack::core_plugins())
            .expect("core pack registration must succeed");
        reg.register_pack(dashboard_pack::dashboard_plugins())
            .expect("dashboard pack registration must succeed");
        RwLock::new(reg)
    })
}

pub fn register_component_plugin(plugin: Arc<dyn ComponentPlugin>) -> Result<(), RegistryError> {
    global_registry().write().unwrap().register(plugin)
}

pub fn get_component_plugin(name: &str) -> Option<Arc<dyn ComponentPlugin>> {
    global_registry().read().unwrap().get(name)
}

pub fn search_components(
    query: &str,
    pack: Option<ComponentPack>,
    limit: usize,
) -> Vec<ComponentSearchMatch> {
    global_registry()
        .read()
        .unwrap()
        .search(query, pack, limit)
}
