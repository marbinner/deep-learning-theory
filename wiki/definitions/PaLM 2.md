---
type: definition
kind: object
family: trained-model
summary: "Google's Transformer language model of May 2023, trained on a multilingual corpus with a mixture of objectives, whose architecture and size the report withholds."
axis: architecture
source: "[[anil2023palm]]"
locator: "Abstract; Sections 1, 3 and 4; Appendix D.10, Table 31"
# Release
developer: Google
released: "2023-05"
open-weights: false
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
data: "Web documents, books, code, mathematics and conversational data, with a higher percentage of non-English data than previous large language models and parallel data covering hundreds of languages; significantly larger than the corpus PaLM was trained on (Section 3)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**PaLM 2** is Google's language model of May 2023, the successor to [[PaLM]]: a Transformer-based model trained using a mixture of objectives, in three sizes, Small (S), Medium (M) and Large (L), with "PaLM 2" referring to the Large version unless indicated otherwise ([[anil2023palm]], Abstract and Section 4). The report says the architecture follows [[UL2]] in using "a tuned mixture of different pre-training objectives" rather than a single causal or masked language modeling objective, to train the model to understand different aspects of language (Section 1), and that the model was trained to increase the context length significantly beyond that of PaLM, without giving a number (Section 3). Its pretraining corpus is web documents, books, code, mathematics and conversational data, significantly larger than PaLM's, with a higher percentage of non-English data and parallel data covering hundreds of languages (Section 3). The model card withholds the numbers: it says the three variants use stacked layers based on the Transformer architecture with varying parameters, and that "further details of model size and architecture are withheld from external publication" (Appendix D.10, Table 31), so the entry records no architectural or training number. The model takes text as input and generates text as output (Table 31). The report also describes an instruction-tuned variant, Flan-PaLM 2, fine-tuned on the Flan dataset with the general recipe of Chung et al. (2022), and a code-focused variant, PaLM 2-S*, trained by continuing to train PaLM 2-S on a code-heavy multilingual mixture (Sections 4.3, 4.4 and Appendix A.2); these are separate models, and the report describes no reinforcement learning from human feedback, so `post-training` is left empty.

```quote
We introduce PaLM 2, the successor to PaLM (Chowdhery et al., 2022), a language model unifying modeling advances, data improvements, and scaling insights. [...] PaLM 2 is a Transformer-based model trained using a mixture of objectives. [...] We evaluate the performance of three variants of PaLM 2: a Small (S), Medium (M), and Large (L) version. Unless indicated otherwise, PaLM 2 refers to the Large version.
```

## Remarks

- The report is the source of the entry and withholds the model's numbers: the model card says "further details of model size and architecture are withheld from external publication" (Appendix D.10, Table 31). Every property of the entry that would hold an architectural or training number — `parameters`, `layers`, `width`, `ffn-width`, `head-dimension`, `attention-heads`, `key-value-heads`, `vocabulary`, `context-length`, `tied-embeddings`, the attention, feed-forward, residual-stream and pretraining properties — is left empty, and empty means that the source does not state it. The report publishes no configuration file, so `config` is empty, and the numbers of the scaling-law study of Section 2 are stated not to reflect the models used in PaLM 2.
- `open-weights` is `false`: the report neither releases the weights nor names a licence, and the model card says the services and products built on PaLM 2 are made available to external developers through MakerSuite and APIs (Table 31), not the model itself. `license` is left empty.
- `released` is May 2023: the report says it refers to the version of PaLM 2 announced in May 2023, and its first arXiv version is dated 17 May 2023. The report also says the research and development of PaLM 2 continues, with version updates as it is implemented into products.
- The model card gives the inputs as text and the outputs as generated text (Table 31), so `modalities` is `[text]`.
- `context-length` is left empty: the report says PaLM 2 was trained to increase the context length significantly beyond that of PaLM but gives no number of tokens (Section 3).
- `data` records what Section 3 states of the corpus: web documents, books, code, mathematics and conversational data; a higher percentage of non-English data than previous large language models; parallel data covering hundreds of languages; cleaning and filtering including de-duplication and removal of sensitive PII; and a corpus significantly larger than PaLM's. The report gives no token count and no share of each source.
- `multi-token-prediction` is left empty: the report says the model was trained with a tuned mixture of different pre-training objectives following UL2 (Section 1) but does not say whether it predicts more than the next token.
- The report describes instruction tuning on the Flan dataset (Appendix A.2) and the code-focused PaLM 2-S* (Section 4.4), but the wiki holds no entry of the families `rl-algorithm` or `loss` for instruction tuning, so `post-training` is left empty. `reasoning-mode` and `distilled-from` are left empty: the report describes no reasoning mode and no distillation.
- The report does not name the attention mechanism, the positional encoding, the activation, the normalization or the optimizer of the model, so those properties name no entry; it calls the model Transformer-based without further detail (Abstract, Table 31).
