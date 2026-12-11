---
type: definition
kind: object
family: trained-model
summary: "The Allen Institute for AI's 7B-parameter hybrid language model of January 2026, whose 32 blocks interleave three Gated DeltaNet layers with one attention layer, released with open weights."
axis: architecture
source: "[[merrill2026olmohybrid]]"
locator: "Sections 2.1-2.2"
# Release
developer: "Allen Institute for AI"
released: "2026-01"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/allenai/Olmo-Hybrid-7B/raw/main/config.json
# Size
parameters: 7430870688
layers: 32
width: 3840
ffn-width: 11008
head-dimension: 128
attention-heads: 30
key-value-heads: 30
vocabulary: 100352
context-length: 65536
tied-embeddings: false
# Attention
token-mixer: ["[[Gated DeltaNet]]", "[[Multi-head attention]]"]
layer-pattern: "3 linear : 1 full"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
# Pretraining
training-tokens: 5.5e12
schedule: "[[Cosine decay]]"
batch-size: "4.19M tokens"
precision: bf16
data: "Dolma 3 (dolma3_6T_mix) for pretraining, Dolma 3 Dolmino Mix for mid-training and Dolma 3 Longmino Mix for long-context extension"
review: draft
---

**Olmo Hybrid 7B** is a dense autoregressive language model released by the Allen Institute for AI with open weights, in which three of every four of its 32 blocks use [[Gated DeltaNet]] heads in place of attention heads, in the variant that the report calls Gated DeltaNet with negative eigenvalues. Each block holds a token-mixing sub-layer followed by a SwiGLU feed-forward block of width 11008, with [[RMSNorm]] before each sub-layer and QK-norm on the queries and keys of the attention layers; the hidden size is 3840, and the 30 query heads of dimension 128 have as many key-value heads as queries. The model was pretrained on 5.5 trillion tokens of the Dolma 3 mix with a cosine decay to 10% of the peak learning rate, then mid-trained on two separate 100B-token subsets of Dolma 3 Dolmino Mix and extended to a 65,536-token context on 100B tokens of Dolma 3 Longmino Mix; the long-context stage drops the rotary position embeddings (DroPE), so the released attention layers have no explicit positional encoding. The report gives the model 7.0B parameters, and the released weights hold 7,430,870,688. In the report's comparison the model reaches the same MMLU accuracy as Olmo 3 7B with 49% fewer training tokens.

```quote
Our architecture matches that of Olmo 3 7B (see Olmo Team, 2025 for details), except that 75% of layers use GDN heads in place of attention heads. The layers alternate so that 3 GDN layers are followed by 1 multi-head attention layer. In particular, each GDN head uses GDN (Yang et al., 2025a) extended with negative eigenvalues (Grazzi et al., 2025): [...] Overall, Olmo Hybrid aims to use the same hyperparameters and training configuration as Olmo 3 to maximize comparability, though we made a few small changes where warranted. In particular, since GDN has more parameters than a transformer with the same hyperparameters, we reduced the number of heads in Olmo Hybrid from 32 to 30 and set the key and query head dimension to 96 and the value head dimension to 192. This yielded an Olmo Hybrid 7B model with 7.0B parameters (compared to 6.8B for Olmo 3) that closely matched—in fact, slightly outperformed—Olmo 3 7B in early training throughput benchmarks.
```

## Remarks

- The release details are those of the model card, and the release date is that of the repository record, which dates its creation to 28 January 2026; the pretraining token budget is the card's 5.50T, while the long-context stage follows the report's 100B tokens (the card gives 50B).
- The numbers of the architecture are those of the configuration file of the released weights: 32 layers, a hidden size of 3840, a feed-forward width of 11008, 30 query and 30 key-value heads, a vocabulary of 100352 tokens, a longest position of 65536, untied embeddings and `silu` as the hidden activation. It agrees with the report on the depth of 32 (Appendix D.3, the same depth as Olmo 3), the key and query head dimension of 96 and the value head dimension of 192 (Section 2.1), and the vocabulary of 100352 and the untied embedding and language-model head (Appendix D.3); the width of 3840 and the 30 heads are those of Table 9 in Appendix A.1.
- The entry follows the configuration where it and the report differ. The report states 7.0B parameters, while the released weights hold 7,430,870,688; the entry uses the count of the released weights. The report speaks of a 6T-token training run and of training on up to 6T tokens, while the model card gives 5.50T tokens for the first stage and the entry uses that.
- The configuration's `hidden_act` is `silu`, the gate of the SwiGLU block that the report names as the activation of the feed-forward layers (Appendix D.3).
- `positional-encoding` is left empty. Pretraining uses rotary position embeddings, and long-context extension drops them with DroPE, so the released attention layers have none. The catalogue has no entry for DroPE.
- `connection` is left empty: the report describes each block as a token-mixing sub-layer followed by a feed-forward block, with RMSNorm before each sub-layer, and neither it nor the Olmo 3 report that it follows names residual connections; the only mention of a residual stream is in a proof (Appendix B.2, for a result of Section 3).
- `optimizer` is left empty: neither the report nor the model card names the optimizer of pretraining. The batch size and the precision are those of Olmo 3 7B, whose training configuration the report says the model follows (Section 2.2); [[olmo2025olmo3]] gives 4,194,304 tokens per batch and bfloat16 throughout.
- `token-mixer` names the base [[Gated DeltaNet]]; the negative-eigenvalue variant that the model uses has no entry of its own, and the report's name for the layers is Gated DeltaNet throughout.
- The entry describes the base checkpoint. The report applies the Olmo 3 post-training recipe to Olmo Hybrid as a proof of concept (Section 5.3), and the post-trained variants are separate releases; `post-training` is therefore empty.
