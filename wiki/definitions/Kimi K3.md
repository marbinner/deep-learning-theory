---
type: definition
kind: object
family: trained-model
summary: "Moonshot AI's open 2.8-trillion-parameter native multimodal Mixture-of-Experts model of July 2026, with a million-token context and 104 billion parameters active per token."
axis: architecture
source: "[[kimi2026kimi]]"
locator: "Sections 2, 3.1, 3.3, 3.4, 4"
# Release
developer: Moonshot AI
released: "2026-07"
open-weights: true
license: Kimi K3 License
modalities: [text, image, video]
config: https://huggingface.co/moonshotai/Kimi-K3/raw/main/config.json
# Size
parameters: 2.78e12
active-parameters: 1.042e11
layers: 93
width: 7168
ffn-width: 33792
head-dimension: 128
attention-heads: 96
key-value-heads: 96
vocabulary: 163840
context-length: 1048576
tied-embeddings: false
# Attention
token-mixer: "[[Kimi Delta Attention]]"
layer-pattern: "3 KDA : 1 Gated MLA, repeated; an extra Gated MLA layer at the end"
positional-encoding: "[[NoPE]]"
qk-norm: true
# Feed-forward
activation:
experts: 896
active-experts: 16
shared-experts: 2
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
connection: "[[Attention residuals]]"
# Pretraining
optimizer: "[[Muon]]"
schedule: "[[Cosine decay]]"
data: A curated corpus of four text domains (Web Text, Code, Mathematics, Knowledge) with a large-scale vision corpus covering captions, interleaved image-text documents, OCR, perception, video and visual coding data
# Post-training
review: draft
---

**Kimi K3** is a 2.8-trillion-parameter native multimodal Mixture-of-Experts language model of Moonshot AI, released with open weights in July 2026 under a context window of up to one million tokens, of which 104 billion parameters act on each token. Its backbone of 93 layers alternates token mixers in a 3:1 pattern: three [[Kimi Delta Attention]] layers, a linear-attention recurrence with a channel-wise forget gate, followed by one Gated MLA layer, a multi-head latent attention with an input-dependent output gate, with an extra Gated MLA layer at the end of the backbone so that the final layer always performs global attention; no layer carries an explicit positional encoding ([[NoPE]]), and position enters only through the recurrent gating and decay of the KDA layers. The layers are combined over depth by [[Attention residuals]], in which each layer retrieves the outputs of preceding blocks by softmax attention with a learned pseudo-query. Every attention layer is followed by a Stable LatentMoE feed-forward layer: 896 routed experts, each of width 3072 in a latent space of width 3584, of which 16 act on each token with weights normalized over the selected experts, plus 2 full-width shared experts; the gated experts of the routed path use the SiTU-GLU activation of the report,

$$\mathrm{SiTU\text{-}GLU}(x) = \left[\beta_1 \tanh\!\left(\frac{W_{\mathrm{g}} x}{\beta_1}\right) \cdot \frac{1}{1 + \mathrm{e}^{-W_{\mathrm{g}} x}}\right] \odot \left[\beta_2 \tanh\!\left(\frac{W_{\mathrm{u}} x}{\beta_2}\right)\right],$$

with the soft-cap constants $\beta_1 = 4$ on the gate branch and $\beta_2 = 25$ on the up branch, and the load of the experts is kept even by a per-expert bias on the router scores in the manner of [[Auxiliary-loss-free load balancing]], set each step from the quantile of the router-score margins that matches the target load. Images and videos are processed by a single shared backbone within one context: MoonViT-V2, a 27-layer vision transformer of roughly 0.4 billion parameters, encodes them, and a lightweight MLP projector maps their features into the LLM. The model was pretrained with the Per-Head Muon optimizer, a variant of [[Muon]] that orthogonalizes the momentum of each attention head separately, and the [[Cosine decay]] schedule, and post-trained by supervised fine-tuning, reinforcement learning across general, agentic and coding domains at three reasoning-effort levels, and multi-teacher on-policy distillation into one model; the released weights carry the MoE expert weights quantized to MXFP4 with MXFP8 activations.

> [!notation]
> - $W_{\mathrm{g}}$, $W_{\mathrm{u}}$ — the projections of the gate and up branches of the SiTU-GLU unit, applied to the input $x$; the source writes them in bold, `W_{g}` and `W_{u}`.
> - $\beta_1$, $\beta_2$ — the soft-cap constants of the gate and up branches of the SiTU-GLU activation, fixed at 4 and 25 in the model; the source writes `β_{1}` and `β_{2}`.

```quote
We introduce Kimi K3, a native multimodal Mixture-of-Experts model with 2.8 trillion total parameters, 104 billion activated parameters, and a context window of up to one million tokens. [...] The Kimi K3 architecture is designed to scale information flow along three complementary dimensions: sequence length, network depth, and model width. Along the sequence dimension, Hybrid Attention combines three Kimi Delta Attention (KDA) [57] layers with one Gated MLA layer in each block, providing an efficient mechanism for long-context token mixing while retaining selective high-capacity attention (§2.1). Along the depth dimension, Attention Residuals (AttnRes) [60] enable each module to selectively retrieve representations from the embedding, the current block, and preceding blocks, extending information access beyond conventional sequential residual accumulation (§2.2). Along the width dimension, each attention layer is followed by a Stable LatentMoE layer that performs sparse channel mixing, effectively activating 16 of 896 routed experts for each token (§2.3). For native vision, MoonViT-V2 encodes images and videos, and a lightweight projector maps the resulting visual features into the shared embedding space before backbone processing (§2.4).
```

## Remarks

- The equation of the SiTU-GLU activation is Equation 12 of the report, which gives the gate branch its own projection, written `W_{g}x` in the source, and the up branch its own, written `W_{u}x`; the note writes them $W_{\mathrm{g}} x$ and $W_{\mathrm{u}} x$, because the wiki sets neither vectors nor matrices in bold and its $x$ is the input of the unit. The sigmoid factor of the gate branch, which the source writes `Sigmoid`, is written $\frac{1}{1 + \mathrm{e}^{-\cdot}}$ here.
- The numbers of the architecture are those of the configuration file of the released weights, which agrees with Table 1 of the report on the number of layers, the total and activated parameters, the hidden dimension, the routed and shared experts, the experts active per token, the attention heads, the number of dense layers, the vocabulary and the attention-layer composition. The configuration gives the per-expert feed-forward width of the dense layer, `intermediate_size` 33792, and the head dimension 128, which Table 1 does not list; the report's table gives 3072 as the hidden dimension per expert, which the configuration calls `moe_intermediate_size`, the width inside one routed expert.
- The configuration keeps the latent attention of the Gated MLA layers: `q_lora_rank` 1536, `kv_lora_rank` 512, `qk_nope_head_dim` 128 and `qk_rope_head_dim` 64. Its `num_key_value_heads` of 96 is the head count of the linear-attention layers, which have no key-value sharing.
- The report names no optimizer entry for the whole model beyond Per-Head Muon, a variant of [[Muon]] that orthogonalizes the momentum of each attention head separately; the wiki's entry for Muon is planned, not written. The pre-training batch size and the number of training tokens are not stated in the report, and both properties are left out.
- The load balancing of the router is the Quantile Balancing rule of the report, which sets the per-expert bias of an [[Auxiliary-loss-free load balancing]] scheme from the $(1 - k/n)$-quantile of the router-score margins. The report's SiTU-GLU activation and its Quantile Balancing rule have no entry of the catalogue and no hub plans one, so the `activation` property is left out and the body names the activation; the wiki holds no entry for the token mixer of the KDA layers either, and `token-mixer` links to the planned entry [[Kimi Delta Attention]].
- The released weights ship with the MoE expert weights quantized to MXFP4 and the activations in MXFP8, by quantization-aware training from the supervised fine-tuning stage onward; the non-expert components stay in higher precision. The report does not name the number format of the pre-training run, and the property `precision` is left out. The configuration of the released weights lists no multi-token-prediction layer (`num_nextn_predict_layers` 0), although the report says the model is pre-trained with a multi-token-prediction layer that is fine-tuned into a draft model for speculative decoding; the property `multi-token-prediction` is left out, because the two do not agree on what the released weights hold.
- The report gives no name to the released policy for its reinforcement learning beyond the Kimi K2.5 algorithm, and no entry for it or for the distillation exists or is planned, so `post-training` is left out; the body says what the report states. The nine domain experts that the distillation trains from are its own domain and effort variants, not other released models, so `distilled-from` is left out.
