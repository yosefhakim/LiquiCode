use fluid_ast::{FluidNode, MergeOutcome};

#[derive(Debug, Clone)]
pub struct GeminiConfig {
    pub api_key: String,
    pub model: String,
}

impl GeminiConfig {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: "gemini-2.5-flash".to_string(),
        }
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }

    pub fn endpoint(&self) -> String {
        format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiMergePlan {
    pub source_id: String,
    pub target_id: String,
    pub suggested_binding_key: String,
    pub suggested_binding_value: String,
    pub prompt_sent: String,
}

pub struct GeminiBridge {
    pub config: GeminiConfig,
}

impl GeminiBridge {
    pub fn new(config: GeminiConfig) -> Self {
        Self { config }
    }

    pub fn build_merge_prompt(&self, source: &FluidNode, target: &FluidNode, reason: &str) -> String {
        format!(
            "You are the LiquiCode Fluid AST merge engine. Suggest a concise functional binding key and value to merge source node '{}' ({:?}) into target node '{}' ({:?}). Context: {}. Reply as KEY=VALUE.",
            source.label, source.kind, target.label, target.kind, reason
        )
    }

    pub fn build_request_json(&self, prompt: &str) -> String {
        let escaped = prompt.replace('\\', "\\\\").replace('"', "\\\"");
        format!(
            "{{\"contents\":[{{\"parts\":[{{\"text\":\"{}\"}}]}}]}}",
            escaped
        )
    }

    pub fn parse_key_value_reply(
        &self,
        source_id: impl Into<String>,
        target_id: impl Into<String>,
        prompt_sent: impl Into<String>,
        reply: &str,
    ) -> Option<AiMergePlan> {
        let line = reply.lines().find(|l| l.contains('='))?;
        let (k, v) = line.split_once('=')?;
        Some(AiMergePlan {
            source_id: source_id.into(),
            target_id: target_id.into(),
            suggested_binding_key: k.trim().to_string(),
            suggested_binding_value: v.trim().to_string(),
            prompt_sent: prompt_sent.into(),
        })
    }

    pub fn prepare_for_outcome(
        &self,
        outcome: &MergeOutcome,
        source: &FluidNode,
        target: &FluidNode,
    ) -> Option<String> {
        match outcome {
            MergeOutcome::NeedsAiBridge { reason, .. } => {
                let prompt = self.build_merge_prompt(source, target, reason);
                Some(self.build_request_json(&prompt))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluid_ast::{NodeKind, SpatialRect};

    #[test]
    fn builds_payload_when_needs_ai_bridge() {
        let bridge = GeminiBridge::new(GeminiConfig::new("test-key"));
        let source = FluidNode::new("btn1", NodeKind::Button, "Pay", SpatialRect::new(0.0, 0.0, 80.0, 36.0));
        let target = FluidNode::new("crd1", NodeKind::Card, "Plan", SpatialRect::new(0.0, 0.0, 200.0, 120.0));
        let outcome = MergeOutcome::NeedsAiBridge {
            source_id: "btn1".into(),
            target_id: "crd1".into(),
            reason: "No deterministic rule".into(),
        };

        let payload = bridge.prepare_for_outcome(&outcome, &source, &target).unwrap();
        assert!(payload.contains("LiquiCode Fluid AST"));
        assert!(payload.contains("Pay"));
    }

    #[test]
    fn parses_ai_binding_reply() {
        let bridge = GeminiBridge::new(GeminiConfig::new("test-key"));
        let plan = bridge
            .parse_key_value_reply("btn1", "crd1", "prompt", "on_click = open_checkout")
            .unwrap();
        assert_eq!(plan.suggested_binding_key, "on_click");
        assert_eq!(plan.suggested_binding_value, "open_checkout");
    }
}
