---
type: definition
kind: object
family: trained-model
summary: "Anthropic's fast small model of October 2024, which matches Claude 3 Opus on many evaluations at the speed of the previous Haiku generation."
axis: architecture
source: "[[Anthropic 2024 Haiku announcement]]"
locator: "Section \"Claude 3.5 Haiku: State-of-the-art meets affordability and speed\""
# Release
developer: Anthropic
released: "2024-10"
open-weights:
license:
modalities: [text]
config:
# Size
parameters:
active-parameters:
layers:
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary:
context-length: 200000
tied-embeddings:
# Attention
token-mixer:
layer-pattern:
positional-encoding:
qk-norm:
# Feed-forward
activation:
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization:
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data:
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Claude 3.5 Haiku** is Anthropic's small fast model, announced on 22 October 2024 together with the upgraded Claude 3.5 Sonnet and the computer use capability, and the next generation of the Haiku line. Anthropic reports that at a speed similar to Claude 3 Haiku it improves across every skill set and surpasses Claude 3 Opus, the largest model of the previous generation, on many intelligence benchmarks, and that it is particularly strong on coding: it scores 40.6% on SWE-bench Verified, outperforming many agents built on publicly available state-of-the-art models, including the original [[Claude 3.5 Sonnet]] and GPT-4o ([[Anthropic 2024 Haiku announcement]]). The October model card addendum places its performance among models in its class: it improves over its predecessor and in many cases performs comparably to the original Claude 3.5 Sonnet and Claude 3 Opus, particularly on tasks requiring reasoning and instruction following, with a knowledge cutoff of July 2024, 51.0% in the retail and 22.8% in the airline domain of TAU-bench, and 74% on an internal agentic coding evaluation ([[Anthropic 2024 Haiku model card]], Sections 1, 1.1, 2.2). The announcement says the model launched initially as a text-only model with image input to follow; Anthropic's documentation of December 2024 records it without vision and with a context window of 200,000 tokens ([[Anthropic 2024 models docs]]). Anthropic describes it as suited to user-facing products, specialized sub-agent tasks and generating personalized experiences from large volumes of data, and gives no parameter count or architectural detail for it.

```quote
Claude 3.5 Haiku is the next generation of our fastest model. For a similar speed to Claude 3 Haiku, Claude 3.5 Haiku improves across every skill set and surpasses even Claude 3 Opus, the largest model in our previous generation, on many intelligence benchmarks. Claude 3.5 Haiku is particularly strong on coding tasks. For example, it scores 40.6% on SWE-bench Verified, outperforming many agents using publicly available state-of-the-art models—including the original Claude 3.5 Sonnet and GPT-4o.
```

## Remarks

- None of the announcement, the model card addendum or Anthropic's documentation gives a parameter count, depth, width, attention mechanism, vocabulary size, number of pretraining tokens, optimizer, schedule, batch size, precision, pretraining data or post-training procedure for the model, and none publishes a configuration file, so the properties of size, attention, feed-forward, residual stream, pretraining and post-training are left empty. The properties of the catalogue that a developer has not disclosed are left out.
- The announcement says the model "will be made available later this month" on Anthropic's API, Amazon Bedrock and Google Cloud's Vertex AI and gives the page date 22 October 2024; its snapshot names carry the date 20241022 ([[Anthropic 2024 models docs]]), but no source states the day each platform made it available, so `released` records the month "2024-10".
- The announcement says the model launches initially as a text-only model with image input to follow, and the model card addendum says it launches as a text-only model and reports no multimodal evaluation results, so `modalities` records text only; Anthropic's documentation of December 2024 still lists no vision for it (model comparison table).
- The announcement and the model card do not publish the weights or a licence, so `open-weights` and `license` are left empty, as in the entry of [[Claude 3.5 Sonnet]]; unlike [[Claude 3 Opus]], no source of this change says whether the weights are offered for download.
- The documentation page of December 2024 gives the context window as 200K tokens, so `context-length` is 200000; the announcement and the addendum say nothing about it.
- The card says nothing about a reasoning mode or about distillation, so `reasoning-mode` and `distilled-from` are left empty.
