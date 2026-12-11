---
type: definition
kind: object
family: trained-model
summary: "Anthropic's model of June 2024, the first of the Claude 3.5 family, with a 200,000-token context window that reads text and images."
axis: architecture
source: "[[Anthropic 2024 announcement]]"
locator: "Opening paragraph"
# Release
developer: Anthropic
released: "2024-06"
open-weights:
license:
modalities: [text, image]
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

**Claude 3.5 Sonnet** is Anthropic's model of June 2024 and the first release of the Claude 3.5 family. It takes text and images as input and has a context window of 200,000 tokens. Anthropic reports that it outperforms [[Claude 3 Opus]], its previous most capable model, on evaluations of graduate-level reasoning, undergraduate-level knowledge, coding and vision, while running at twice the speed of Claude 3 Opus and at the cost of the mid-tier Claude 3 Sonnet. It is a model trained to be helpful, honest and harmless (HHH), and Anthropic classifies it at AI Safety Level 2 (ASL-2); it calls the model an evolution of the Claude 3 family and gives an addendum to the Claude 3 model card rather than a new model card ([[Anthropic 2024 model card]], Sections 1, 3.1 and 3.2).

```quote
Today, we’re launching Claude 3.5 Sonnet—our first release in the forthcoming Claude 3.5 model family. Claude 3.5 Sonnet raises the industry bar for intelligence, outperforming competitor models and Claude 3 Opus on a wide range of evaluations, with the speed and cost of our mid-tier model, Claude 3 Sonnet. [...] The model costs \$3 per million input tokens and \$15 per million output tokens, with a 200K token context window.
```

## Remarks

- Neither source gives a parameter count, depth, width, attention mechanism, pretraining data or pretraining procedure for the model, and neither publishes a configuration file. The entry therefore leaves the properties of size and architecture empty, and also leaves `open-weights` and `license` empty, since neither source says whether the weights can be downloaded or under which licence the model is offered.
- The announcement gives the context window as 200K tokens, and the addendum reports recall on the Needle In A Haystack task at context lengths up to 200k tokens (Table 5); the entry writes the exact 200,000.