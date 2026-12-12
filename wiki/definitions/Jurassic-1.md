---
type: definition
kind: object
family: trained-model
summary: "AI21 Labs' J1-Jumbo, the 178-billion-parameter decoder Transformer of Jurassic-1 (2021), with 76 layers and a 256K-token vocabulary."
axis: architecture
source: "[[Jurassic-1 white paper]]"
locator: "Table 1; Sections 2.1-2.3"
# Release
developer: AI21 Labs
released: "2021-08"
open-weights: false
license:
modalities: text
config:
# Size
parameters: 1.78e11
active-parameters:
layers: 76
width: 13824
ffn-width:
head-dimension: 144
attention-heads: 96
key-value-heads:
vocabulary: 256000
context-length: 2048
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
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
training-tokens: 3e11
optimizer:
schedule: "[[Linear warmup]]"
batch-size: "3.2 M tokens"
precision:
multi-token-prediction: false
data: "300 billion tokens drawn from publicly available resources, a mix of English corpora structured in part after the training data reported by Brown et al. (2020)"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Jurassic-1** is a pair of auto-regressive language models released by AI21 Labs in 2021, J1-Jumbo with 178 billion parameters and J1-Large with 7.5 billion; this entry is J1-Jumbo, the 178-billion-parameter model ([[Jurassic-1 white paper]], [[AI21 Studio launch]]). It is a language model built on the decoder module of the [[Transformers|Transformer]] architecture with the modifications of Radford et al. (2019), with 76 blocks, a hidden dimension of 13,824, 96 attention heads of dimension 144 and a 256K-token SentencePiece vocabulary that mixes word pieces, whole words and multi-word expressions ([[Jurassic-1 white paper]], Table 1, Sections 2.1 and 2.2). Its depth and width diverge from GPT-3 175B — 76 layers instead of 96, and a hidden dimension of 13,824 instead of 12,288 — a choice the paper makes from a theory of the depth-to-width tradeoff in self-attention networks that puts the best depth near 80 layers at a parameter budget of 175 billion not including the embedding matrix ([[Jurassic-1 white paper]], Section 2.1). It was trained with the conventional auto-regressive objective on 300 billion tokens drawn from publicly available resources, with a base learning rate of $0.6 \times 10^{-4}$, a batch size of 3.2 million tokens and a linear warm-up over roughly the first 375 million tokens ([[Jurassic-1 white paper]], Section 2.3). AI21 made the models available through its AI21 Studio API, and neither source publishes weights ([[AI21 Studio launch]]).

```quote
Jurassic-1 is a pair of auto-regressive language models recently released by AI21 Labs, consisting of J1-Jumbo, a 178B-parameter model, and J1-Large, a 7B-parameter model. We describe their architecture and training, and evaluate their performance relative to GPT-3. [...] We based our models on the decoder module of the Transformer architecture (Vaswani et al., 2017) with the modifications proposed by Radford et al. (2019). [...] The architecture is composed of $n_{\text{layers}}$ Transformer layers using a hidden dimension $d_{\text{model}}$, each equipped with a self-attention module with $n_{\text{heads}}$ attention heads of size $d_{\text{head}}$ and a feed-forward module.
```

## Remarks

- This entry is J1-Jumbo, the model the catalogue names by its 178 billion parameters. The white paper describes Jurassic-1 as a pair: Table 1 also gives J1-Large 32 layers, a hidden dimension of 4,096, 32 heads of dimension 128 and the same 256K vocabulary, and the abstract calls it a 7B-parameter model while Table 1 gives 7.5B (Abstract, Table 1).
- The paper describes the architecture only as the Transformer decoder with the modifications of Radford et al. (2019), and gives no feed-forward width, activation function, normalization, positional encoding or tied-embedding choice; it mentions half-precision only for the memory needed to store the parameters (Section 2.3), not a format used in training, so `ffn-width`, `activation`, `normalization`, `positional-encoding`, `tied-embeddings` and `precision` are left empty (Section 2.1, Table 1).
- `vocabulary` is 256,000. Table 1 and Section 2.2 write the vocabulary as `256K`; the announcement describes it as a 250,000-token vocabulary ([[AI21 Studio launch]]). The entry records the paper's figure, and the exact count is not published.
- `context-length` is 2,048. Section 2.2 states "if we use the same maximal sequence length of 2048 tokens", which is the model's maximal sequence length; the paper gives no separate context length.
- `key-value-heads` is empty. The paper gives 96 attention heads of size 144 and no separate count of key and value heads, and names no grouped-query or multi-query attention (Table 1, Section 2.1).
- `open-weights` is `no` and `license` is empty: the white paper publishes no weights and no licence, and the announcement makes the models available through the AI21 Studio API ([[AI21 Studio launch]]). No configuration file is published either, so `config` is empty.
- `released` is 2021-08. The white paper carries no date; the announcement of AI21 Studio and Jurassic-1 is dated 4 August 2021 on AI21's blog ([[AI21 Studio launch]]).
- `optimizer` is empty. The paper says it followed the hyper-parameters of Brown et al. (2020) for each model size and gives the learning rate and the batch size, but it does not name the optimizer (Section 2.3).
- `schedule` names [[Linear warmup]] and no decay: the paper states a linear warm-up over roughly the first 375 million tokens, but not the decay that followed it (Section 2.3).
- `multi-token-prediction` is `no`: the model was trained with "the conventional self-supervised auto-regressive training objective" (Section 2.3).
- `active-parameters` and `experts` are empty. Every block has a feed-forward module and the paper describes no mixture of experts, so every parameter acts on every token, but the paper gives no active count; as for other dense models in the catalogue, `active-parameters` is left empty and `experts` is left out.
- `post-training`, `reasoning-mode` and `distilled-from` are empty: the white paper describes no fine-tuning or alignment, and the announcement offers only custom training that users run on their own examples ([[AI21 Studio launch]]).
- `modalities` is text: the models are auto-regressive language models trained on English corpora and evaluated on text completion and question answering (Sections 1-3).
