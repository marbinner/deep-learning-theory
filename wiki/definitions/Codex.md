---
type: definition
kind: object
family: trained-model
summary: "OpenAI's family of GPT models fine-tuned on publicly available code from GitHub, whose descendants power GitHub Copilot and the Codex models in the OpenAI API."
axis: architecture
source: "[[chen2021evaluating]]"
locator: "Sections 1, 3, 3.1, 3.2, 4 and 4.4"
# Release
developer: OpenAI
released:
open-weights:
license:
modalities: [text, code]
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
training-tokens: 1e11
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size:
precision:
multi-token-prediction:
data: "159 GB of Python files under 1 MB from 54 million public GitHub repositories, collected in May 2020 and filtered of likely auto-generated files"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Codex** is OpenAI's family of GPT models fine-tuned on publicly available code from GitHub, presented with the report that introduces [[HumanEval]] ([[chen2021evaluating]], Section 3); the fine-tuning dataset is 179 GB of unique Python files under 1 MB collected in May 2020 from 54 million public GitHub repositories, reduced to 159 GB after filtering ([[chen2021evaluating]], Section 3.1). The suite runs from Codex-12M to Codex-12B — the report fine-tunes "GPT models containing up to 12B parameters" — and each model is fine-tuned from the GPT-3 model family, because models fine-tuned from GPT converge more quickly ([[chen2021evaluating]], Sections 1 and 3.2). Codex was trained for a total of 100 billion tokens with the [[Adam]] optimizer at the decay rates $\beta_1 = 0.9$ and $\beta_2 = 0.95$ of its two running averages, the small constant $\xi = 10^{-8}$ of its denominator and a weight decay coefficient of $0.1$, a 175-step linear warmup and a [[Cosine decay|cosine learning rate decay]], at the same learning rate as the corresponding GPT model ([[chen2021evaluating]], Section 3.2); its lexer is based on the GPT-3 text tokenizer with added tokens for whitespace runs, which represents code with about 30% fewer tokens ([[chen2021evaluating]], Section 3.2). A further supervised fine-tuning on problems built from correctly implemented standalone functions gives Codex-S, trained at one tenth of the learning rate until the validation loss plateaus, in less than 10 billion tokens ([[chen2021evaluating]], Sections 4 and 4.4). The report says that the descendants of these early Codex models power GitHub Copilot and the Codex models in the OpenAI API ([[chen2021evaluating]], Section 1).

```quote
We fine-tune GPT models containing up to 12B parameters on code to produce Codex. [...] Our training dataset was collected in May 2020 from 54 million public software repositories hosted on GitHub, containing 179 GB of unique Python files under 1 MB. [...] After filtering, our final dataset totaled 159 GB. [...] We train Codex using the same learning rate as the corresponding GPT model, with a 175 step linear warmup and cosine learning rate decay. We train for a total of 100 billion tokens, using the Adam optimizer with $\beta_{1}=0.9$, $\beta_{2}=0.95$, $\epsilon=10^{-8}$, and a weight decay coefficient of $0.1$.
```

## Remarks

- Codex is a family, not one model: the report's Table 1 lists Codex-12M, -25M, -42M, -85M, -300M, -679M, -2.5B and -12B, and says Codex-S and Codex-D are fine-tunings of the same models (Section 3.4, Sections 4.4 and 5). The entry describes the family; no single model of it has an entry of its own.
- No source states the architecture of the Codex models: the report says only that they are GPT models fine-tuned on code. `parameters`, `layers`, `width`, `ffn-width`, `head-dimension`, `attention-heads`, `key-value-heads`, `vocabulary`, `context-length`, `tied-embeddings`, `token-mixer`, `layer-pattern`, `positional-encoding`, `qk-norm`, `activation`, the mixture-of-experts properties, the residual-stream properties and `config` are left empty rather than guessed; the report says nothing beyond the facts it gives about its own training.
- `parameters` is left empty: the report gives no parameter count of its own for any Codex model. It says it fine-tunes "GPT models containing up to 12B parameters" (Section 3) and that fine-tuning GPT-3-12B to create Codex-12B consumed a similar amount of compute to the original training of GPT-3-12B (Section 7.6), but it never states the size of the GPT model each Codex model is fine-tuned from. The suite runs from Codex-12M to Codex-12B (Table 1, Section 3.4).
- `training-tokens` is the 100 billion tokens of the code fine-tuning (Section 3.2), not a pretraining count: Codex is fine-tuned from GPT models, and the report gives no count for that stage. The supervised fine-tuning of Codex-S runs for less than 10 billion more tokens (Section 4.4).
- `optimizer` is [[Adam]] as the report names it, with $\beta_1 = 0.9$, $\beta_2 = 0.95$, the small constant $\xi = 10^{-8}$ of its denominator and a weight decay coefficient of $0.1$ (Section 3.2; the report writes the constant `ε`); the report does not say whether the decay is decoupled, so the entry names Adam and not AdamW. `schedule` names the cosine decay of the report's "cosine learning rate decay" (Section 3.2), which follows a 175-step linear warmup; the wiki has no entry for a warmup followed by a cosine decay as one schedule. `batch-size` and `precision` are left empty: the report states neither.
- `multi-token-prediction` is left empty: the report does not say whether the fine-tuning objective predicts only the next token. It does say Codex is trained like other large language models trained on a next-token prediction objective (Section 7), but that sentence describes the model class, not the fine-tuning loss of Codex.
- `data` is the code fine-tuning data of Section 3.1, the one stated in numbers: 179 GB of unique Python files under 1 MB from 54 million public GitHub repositories, collected in May 2020 and reduced to 159 GB after filtering. The report gives no count for the GPT stage the models are fine-tuned from.
- `post-training`, `reasoning-mode` and `distilled-from` are left empty: the report names no post-training method beyond the supervised fine-tunings it describes, and Codex-S and Codex-D are further fine-tunings of Codex rather than models it was distilled from. The report names no reasoning mode.
- `released` and `open-weights` are left empty: the report gives no release date and does not say whether the weights were released. It says only that the descendants of these early Codex models power GitHub Copilot and the Codex models in the OpenAI API (Section 1); for a model made available as a service it discusses risk-mitigation policies, without saying that these weights are withheld (Section 7.8). `license` is left empty for the same reason: no source names a licence.
- `modalities` is text and code: the model takes a docstring or a natural-language command as text and generates code, which is the task the report sets it (Section 2).
