---
type: definition
kind: object
family: trained-model
summary: "Anthropic's large language model of February 2026, a frontier model for software engineering, agentic tasks, long context reasoning and knowledge work, deployed under its AI Safety Level 3 Standard and described in its system card."
axis: architecture
source: "[[Claude Opus 4.6 system card]]"
locator: "Section 1, Section 1.1.1, Section 1.1.2, Section 1.2.3, Section 1.2.4, Table 2.3.A and Section 2.19"
# Release
developer: Anthropic
released: "2026-02"
open-weights: no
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
context-length:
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
data: "A proprietary mix of publicly available information from the internet up to May 2025, non-public data from third parties, data provided by data-labeling services and paid contractors, data from Claude users who have opted in to have their data used for training, and data generated internally at Anthropic."
# Post-training
post-training: ["[[Reinforcement learning from human feedback]]", "[[Reinforcement learning from AI feedback]]"]
reasoning-mode: switchable
distilled-from:
review: draft
---

**Claude Opus 4.6** is a large language model from Anthropic, released in February 2026 and described in its system card as a frontier model with strong capabilities in software engineering, agentic tasks, long context reasoning and knowledge work, including financial analysis, document creation and multi-step research workflows ([[Claude Opus 4.6 system card]]). It retains an extended thinking mode, in which it spends more time reasoning through a request than in its default thinking mode, and adds a new adaptive thinking mode, available for API customers, in which the model calibrates its own depth of reasoning to the task at hand; this interacts with an effort parameter that now has four settings, low, medium, high and max, with high the default ([[Claude Opus 4.6 system card]], Section 1.1.2). Anthropic states that the model was trained on a proprietary mix of publicly available information from the internet up to May 2025, non-public third-party data, data from labeling services and paid contractors, data from users who opted in to have their data used for training, and data generated internally, and that after pretraining it underwent substantial post-training and fine-tuning involving a variety of techniques, including reinforcement learning from human feedback and reinforcement learning from AI feedback; informed by its testing, Anthropic deployed the model under the AI Safety Level 3 Standard ([[Claude Opus 4.6 system card]], Sections 1.1.1 and 1.2.3).

```quote
Claude Opus 4.6 is a new large language model developed by Anthropic. In this system card, we describe its characteristics, capabilities, and safety proﬁle. Our capabilities evaluations showed that Claude Opus 4.6 is in almost all cases an upgrade—sometimes substantially—on Claude Opus 4.5.
```

## Remarks

- The system card is a safety and deployment document, not a technical report. It gives no number of parameters, no width, depth, head count or feed-forward configuration, no number of pretraining tokens, and no optimizer, schedule, batch size or number format of pretraining, and it names no weights, no licence and no configuration file, so those properties are left empty rather than filled from anything the card does not state. The card never says whether the weights can be downloaded; the hub line for this entry, "Anthropic's closed model of February 2026, whose weights were not released", is what `open-weights: no` rests on, as it does for the other closed Claude entries.
- The card names no fixed context length for the model and does not state one as a maximum: it reports that the context window sizes of its evaluations "are eval-dependent, but do not ever exceed 1M" (Table 2.3.A), which are evaluation settings rather than a stated maximum, so `context-length` is left empty rather than filled from an evaluation setting.
- The card states no input modalities: every hit for "multimodal" in it is about a benchmark or an evaluation, never about what the model takes as input. `modalities: [text, image]` is drawn from the card's evaluations, which read images as input—scientific figures (LAB-Bench FigQA), college-level questions embedded directly within images (MMMU-Pro) and charts (CharXiv Reasoning) (Section 2.19)—and from the model documentation, which lists the input as text and images; the card itself leaves the property unstated, as it does the others above.
- `reasoning-mode: switchable`: the card says the model retains an extended thinking mode, "the ability to spend more time reasoning through a request compared to its default thinking mode, where it provides an answer more rapidly", and adds an adaptive thinking mode in which the model calibrates its own depth of reasoning, steered by an effort parameter with four settings (Section 1.1.2); the model can thus be run with or without extended thinking.
- Its post-training is described as involving "a variety of techniques including reinforcement learning from human feedback (RLHF) and reinforcement learning from AI feedback" (Section 1.1.1); the wiki has an entry for both, so `post-training` links to both. `distilled-from` is left empty: the card names no model whose outputs trained Claude Opus 4.6.
- The card reports that Anthropic deployed Claude Opus 4.6 under the AI Safety Level 3 Standard, informed by the testing described in the card (Abstract, Section 1), and that after its AI Safety Level determination process it decided to release the model under the ASL-3 Standard (Section 1.2.3); its determination is that the model does not cross either the AI R&D-4 or the CBRN-4 capability threshold (Section 1.2.4).
- `variant-of` is left empty: the card describes Claude Opus 4.6 as "an upgrade—sometimes substantially—on Claude Opus 4.5" (Section 1) but names no architectural change that the property could record. The card says nothing more about Claude Opus 4.5 or about any other model as a base; the two entries of this family that fill `variant-of` do so from their own sources, [[Claude Opus 4.1]] from its card calling it "an updated version of Claude Opus 4", and [[Claude 2.1]] from its appendix saying it "builds on top of Claude 2.0 and is not a new base model".