---
type: definition
kind: object
family: trained-model
summary: "Google's sparse mixture-of-experts encoder-decoder language model, one expert per token, 2021: the paper's family, described here by its representative released checkpoint, switch-base-8."
axis: architecture
source: "[[fedus2021switch]]"
locator: "Section 2.1, Equations (1)-(2); Section 2.2, Equation (4); Section 5.6, Table 9"
# Release
developer: Google
released: "2021-01"
open-weights: yes
license: "Apache 2.0"
modalities: [text]
config: https://huggingface.co/google/switch-base-8/raw/main/config.json
# Size
parameters:
active-parameters:
layers: 24
width: 768
ffn-width: 3072
head-dimension: 64
attention-heads: 12
key-value-heads:
vocabulary: 32128
context-length:
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[T5 relative position bias]]"
qk-norm:
# Feed-forward
activation: "[[ReLU]]"
experts: 8
active-experts: 1
shared-experts: 0
routing: "[[Switch routing]]"
dense-layers: 0
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "The C4 corpus of cleaned English web text, with a masked language modeling objective that drops out 15% of the tokens and replaces each masked sequence with a single sentinel token"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Switch Transformer** is Google's sparsely-activated encoder-decoder language model, introduced by [[fedus2021switch|Fedus, Zoph and Shazeer 2021]], in which every other feed-forward layer of a [[T5]]-style transformer is replaced by a mixture of experts that sends each token to a single expert. In a layer with $N$ experts $\{E_i\}_{i=1}^{N}$, the router reads a token representation $u$ (written `x` in the source), forms the logits $h(u) = W_r\, u$ over the $N$ experts, and takes their softmax,

$$g_i(u) = \frac{\mathrm{e}^{h(u)_i}}{\sum_{j=1}^{N} \mathrm{e}^{h(u)_j}},$$

and the token is sent to the one expert $i^\star = \arg\max_i\, g_i(u)$ with the highest gate value; the layer returns that expert's computation on the token, weighted by its gate,

$$r = g_{i^\star}(u)\, E_{i^\star}(u).$$

The gate value keeps the router differentiable, although Shazeer et al. (2017) had conjectured that routing to $k>1$ experts was necessary for non-trivial gradients to the routing functions. The load is not balanced by the assignment but by an auxiliary loss added to the training loss, the scaled dot product between the fraction of tokens dispatched to each expert and the fraction of router probability allocated to it,

$$\ell_{\mathrm{aux}} = \alpha\, N \sum_{i=1}^{N} q_i\, c_i,$$

where $q_i$ is the fraction of tokens dispatched to expert $i$ and $c_i$ the fraction of router probability allocated to it; it is minimized under uniform routing, and the paper uses coefficient $\alpha = 10^{-2}$. Each expert has a fixed capacity — the tokens of the batch divided over the experts, times a capacity factor — and a token that overflows it is passed through the residual connection unprocessed. The paper studies a family of models — Switch-Base, Switch-Large, Switch-XXL and Switch-C — built on the T5 recipe and pretrained on the [[C4]] corpus under a masked language modeling objective that drops out 15% of the tokens and replaces each masked sequence with a single sentinel token; this entry describes its representative released checkpoint, `google/switch-base-8`, whose configuration gives a 12-layer encoder and a 12-layer decoder of [[Multi-head attention]] with 12 heads and a [[T5 relative position bias]], 8 experts of which 1 acts on each token in every other feed-forward layer, a feed-forward width of 3072 and a vocabulary of 32,128 tokens.

> [!notation]
> - $N$ — the number of experts of the layer.
> - $u$ — the token representation the router reads.
> - $E_i$ — the computation of expert $i$; the source writes `E_{i}(x)`.
> - $h(u)$ — the router logits of the token; the source writes `h(x) = W_{r}\cdot x`.
> - $g_i(u)$ — the gate value of expert $i$ for the token, its softmax probability; the source writes `p_{i}(x)`.
> - $i^\star$ — the index of the expert with the highest gate value, $\arg\max_i g_i(u)$.
> - $r$ — the routing layer's output on the token.
> - $q_i$ — the fraction of the tokens of the batch dispatched to expert $i$; the source writes `f_{i}`.
> - $c_i$ — the fraction of the router probability allocated to expert $i$, over all the tokens of the batch; the source writes `P_{i}`.
> - $\alpha$ — the coefficient of the auxiliary load-balancing loss; the paper uses $10^{-2}$.

```quote
Switch Routing: Rethinking Mixture-of-Experts. [...] Contrary to these ideas, we instead use a simplified strategy where we route to only a single expert. We show this simplification preserves model quality, reduces routing computation and performs better. This $k=1$ routing strategy is later referred to as a Switch layer. Note that for both MoE and Switch Routing, the gate value $p_{i}(x)$ in Equation 2 permits differentiability of the router.
```

## Remarks

- The paper releases a family of models, Switch-Base, Switch-Large, Switch-XXL and Switch-C, whose configurations differ from one another; the paper's footnote gives its JAX code and all of its model checkpoints. This entry describes the representative released checkpoint, `google/switch-base-8`, whose configuration is the address in `config`; the released Switch checkpoints are collected on Hugging Face under `google/switch-base-8`, `google/switch-base-16`, ... and `google/switch-c-2048`.
- The released `config.json` of `google/switch-base-8` gives `d_model` 768, `d_ff` 3072, `d_kv` 64, `num_heads` 12, `num_layers` 12 (12 encoder and 12 decoder layers, so 24 blocks in all), `num_experts` 8, `num_selected_experts` 1, `encoder_sparse_step` 2 and `decoder_sparse_step` 2, `vocab_size` 32128, `feed_forward_proj` `relu`, `is_encoder_decoder` true, `torch_dtype` `bfloat16` and `layer_norm_epsilon` 1e-6. The `layers` property counts every block of the encoder-decoder, 24 in all, as the encoder-decoder entries of this family do; the `width` is the 768 of `d_model`, the `ffn-width` the 3072 of `d_ff`, and the `head-dimension` the 64 of `d_kv`.
- The paper's Table 9 gives Switch-Base as 7B parameters with 128 experts and an expert frequency of $1/2$, that is experts at every other feed-forward layer, as the caption of its Table 1 says; the released `switch-base-8` checkpoint has 8 experts, the smaller of the released family, and its configuration does not count parameters, so `parameters` and `active-parameters` are left empty. The number of experts is a property of the checkpoint, not of the architecture, and the paper scales it from 2 to 256 experts.
- The paper's Table 9 marks the feed-forward layer of the Switch variants as `FFN_GEGLU`, a gated linear unit; the released `switch-base-8` configuration instead sets `feed_forward_proj` to `relu`, and the released Base checkpoint's configuration file uses ReLU activations, so the entry gives the [[ReLU]] of the released weights and not the gated unit of the paper. The released `switch-xxl-128` configuration sets `feed_forward_proj` to `gelu` with `is_gated_act` `false`, a plain GELU and not a gated unit.
- Every other feed-forward layer is a mixture of experts and the layers in between are dense, so no block's feed-forward layer is the first: `dense-layers`, which counts the first layers that have a dense block in place of experts, is 0. The released configuration's `num_sparse_encoder_layers` and `num_sparse_decoder_layers` are 6 each, so the 12 encoder layers and 12 decoder layers each hold 6 MoE and 6 dense feed-forward blocks, alternating. No expert acts on every token, so `shared-experts` is 0. The token mixer is the same in every block, [[Multi-head attention]], so `layer-pattern` is left empty.
- The `released` date is the month the paper first appeared on arXiv and the code and checkpoints were released (the arXiv v1 of January 2021); the `google/switch-base-8` weights were committed to Hugging Face in 2022, and the model card states the Apache 2.0 licence.
- The paper does not name the optimizer or the learning-rate schedule of pre-training in its text, so `optimizer` and `schedule` are left empty; the paper reports a pre-training of $2^{20}$ tokens per batch for 550k steps, amounting to 576B total tokens, for the downstream models, but this is the paper's protocol and not a property of the released Base checkpoint, so `batch-size` is left empty. It also states no context length for the released checkpoint, so `context-length` is left empty.
- The paper does not state a post-training method that the `post-training` property can take; its downstream results are per-task fine-tuning, which the wiki has no entry for, so `post-training` is left empty. The `multi-token-prediction` objective is not used: the pre-training objective is masked language modeling, which is not multi-token prediction.