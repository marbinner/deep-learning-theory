---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's 141-billion-parameter sparse mixture-of-experts language model of April 2024, in which 39 billion parameters act on each token, released with open weights under Apache 2.0."
axis: architecture
source: "[[Cheaper, Better, Faster, Stronger]]"
locator: "Opening paragraph"
# Release
developer: Mistral AI
released: "2024-04"
open-weights: yes
license: Apache 2.0
modalities: text
config: https://huggingface.co/mistralai/Mixtral-8x22B-v0.1/raw/main/config.json
# Size
parameters: 141e9
active-parameters: 39e9
layers: 56
width: 6144
ffn-width: 16384
head-dimension: 128
attention-heads: 48
key-value-heads: 8
vocabulary: 32000
context-length: 65536
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 8
active-experts: 2
shared-experts:
routing: "[[Sparsely-gated mixture of experts]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision: bf16
multi-token-prediction:
data:
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Mixtral 8x22B** is the sparse mixture-of-experts language model that Mistral AI announced in April 2024 under Apache 2.0: the announcement describes it as a sparse Mixture-of-Experts model that uses 39 billion active parameters out of 141 billion in all. Its architecture is the one its released configuration gives and that the Mixtral 8x7B paper [[jiang2024mixtral]] documents for the family it belongs to: 56 transformer blocks, each holding a mixture of 8 [[SwiGLU]] experts of 16384 hidden units, with a router that sends every token to two of them, grouped-query attention over 8 key and value heads, [[RoPE]], [[RMSNorm]] and residual connections, a dense context of 65536 tokens, and the feed-forward blocks replaced by experts of the sparse gated kind.

```quote
Mixtral 8x22B is our latest open model. It sets a new standard for performance and efficiency within the AI community. It is a sparse Mixture-of-Experts (SMoE) model that uses only 39B active parameters out of 141B, offering unparalleled cost efficiency for its size.
```

## Remarks

- Mixtral 8x22B has no technical report of its own: the announcement [[Cheaper, Better, Faster, Stronger]] introduces the model and gives the two parameter counts, and the paper [[jiang2024mixtral]] describes the Mixtral 8x7B, the model of the same family whose architecture the configuration of the released weights follows. The entry reads the model's own numbers from its published configuration file: where the 8x7B paper's numbers differ (32 layers of 4096, a context of 32768, 8 key and value heads of a 4096-wide model), the configuration of the released weights prevails: 56 layers of 6144, a context of 65536, 48 query heads and 8 key and value heads.
- The parameter counts are the announcement's: 39B active parameters out of 141B in all. The configuration does not count them.
- The configuration has no key for the head dimension; 128 follows from the width 6144 over 48 query heads. The 8x7B paper's Table 1 gives head dimension 128 for that model.
- The paper sets the number of experts per token, $K=2$, and the configuration agrees: 8 experts of which 2 act on a token. The paper does not mention a shared expert, and the configuration has no key for one, so the entry leaves `shared-experts` empty.
- Mistral 7B uses [[Sliding-window attention|sliding-window attention]], the modifications [[jiang2024mixtral]] refers to in its reference [18]; the Mixtral paper marks its fully dense context as an exception to them, and the Mixtral 8x7B paper reports no window. The configuration of Mixtral-8x22B-v0.1 sets `sliding_window: null`; on these three facts the entry links only grouped-query attention and leaves the window out, which is the entry's own reading, not a statement of any one source.
- The precision of pre-training is not stated anywhere: the entry gives the format of the released weights, `bfloat16`, from the configuration; the training tokens, the optimizer, the schedule, the batch size and the data are not disclosed for this model, and those properties are left out. The model is a base model: no post-training is stated for the weights this entry describes.
- The configuration sets the router's auxiliary loss coefficient, `router_aux_loss_coef: 0.001`, and has no router-noise setting.
