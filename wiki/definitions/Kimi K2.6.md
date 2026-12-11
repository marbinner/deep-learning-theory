---
type: definition
kind: object
family: trained-model
summary: "Moonshot AI's open-weight multimodal mixture-of-experts model of April 2026, with 61 layers, 384 routed experts and the architecture of Kimi K2.5."
axis: architecture
source: "[[kimi2026visual]]"
locator: "Sections 4.1-4.2"
variant-of: "[[Kimi K2.5]]"
# Release
developer: Moonshot AI
released: "2026-04"
open-weights: true
license: Modified MIT
modalities: [text, image, video]
config: https://huggingface.co/moonshotai/Kimi-K2.6/raw/main/config.json
# Size
parameters: 1e12
active-parameters: 3.2e10
layers: 61
width: 7168
ffn-width: 2048
head-dimension:
attention-heads: 64
key-value-heads: 64
vocabulary: 163840
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
layer-pattern: "MLA in all 61 layers"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm: false
# Feed-forward
activation: "[[SwiGLU]]"
experts: 384
active-experts: 8
shared-experts: 1
routing: "[[DeepSeekMoE]]"
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction: false
data:
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**Kimi K2.6** is Moonshot AI's open-weight multimodal language model of April 2026, released under the Modified MIT licence ([model card](https://huggingface.co/moonshotai/Kimi-K2.6)). Its architecture is that of [[Kimi K2.5]] (Section 5 of the [model card](https://huggingface.co/moonshotai/Kimi-K2.6)): 61 Transformer blocks of width 7168, each with [[Multi-head latent attention]] over 64 heads, and a mixture-of-experts feed-forward block with 384 routed experts of width 2048, of which 8 act on each token, beside one shared expert; only the first block has a dense feed-forward layer, whose width the configuration file of the released weights gives as 18432 (`intermediate_size`) ([[kimi2025agentic]], Table 2; [[kimi2026visual]], Sections 4.1 to 4.2). A 400-million-parameter MoonViT vision encoder processes its image and video inputs, and its model card describes it as an agentic model that advances practical capabilities in long-horizon coding, coding-driven design, proactive autonomous execution and swarm-based task orchestration, with a thinking mode and an instant mode, over a context of 262,144 tokens.

```quote
The foundation of Kimi K2.5 is Kimi K2 [53], a trillion-parameter mixture-of-experts (MoE) transformer [59] model pre-trained on 15 trillion high-quality text tokens. [...] The model comprises 1.04 trillion total parameters with 32 billion activated parameters, utilizing 384 experts with 8 activated per token (sparsity of 48). [...] The multimodal architecture of Kimi K2.5 consists of three components: a three-dimensional native-resolution vision encoder (MoonViT-3D), an MLP projector, and the Kimi K2 MoE language model, following the design principles established in Kimi-VL [54].
```

## Remarks

- The source of this entry is the Kimi K2.5 technical report, and the model card of the released weights says that Kimi K2.6 has the same architecture as Kimi K2.5; the release, the licence, the input modalities, the thinking and instant modes, the parameter counts and the vision encoder are from the card, https://huggingface.co/moonshotai/Kimi-K2.6 (Sections 1, 2, 5, 6 and 7). The Kimi K2 report describes the language backbone of that architecture in more detail.
- The numbers of the architecture are those of the configuration file of the released weights. It agrees with the model card's table on the 61 layers, the width of 7168, the expert width of 2048, the 64 attention heads, the 384 routed experts of 8 active and 1 shared expert, the single dense layer and the context length, and it gives the vocabulary of 163,840 tokens, which the card rounds to 160K, and the untied input and output embeddings, which the card does not list. The configuration also gives 64 key and value heads.
- The model card gives 1T total and 32B activated parameters, and 400M for the vision encoder; the Kimi K2 report gives 1.04 trillion total and 32.6 billion activated parameters for the language backbone (Table 2), and the Kimi K2.5 report 1.04 trillion and 32 billion. This entry writes the figures of the model card for K2.6, as 1e12 and 3.2e10; the card lists the 1T total and the 400M of the vision encoder in separate rows and does not say whether the 1T includes it.
- The width of one attention head is not stated. The configuration gives `qk_nope_head_dim` 128, `qk_rope_head_dim` 64 and `v_head_dim` 128, so a query and a key have 192 coordinates and a value 128, and neither source gives a single head dimension. The entry leaves `head-dimension` empty.
- `qk-norm` is no: the Kimi K2 report says that QK-Norm is not applicable to multi-head latent attention, because its key matrices are not materialized during inference, and that Kimi K2 uses QK-Clip in training instead (Section 2.1); no source states the training method of Kimi K2.6.
- `routing` is the routing of [[DeepSeekMoE]]: the Kimi K2 report says the architecture follows the design of DeepSeek-V3 (Section 2.3), with 384 routed experts, 8 active per token, 1 shared expert and no expert grouping (Table 2). The configuration scores experts with a sigmoid (`scoring_func: sigmoid`, `topk_method: noaux_tc`, `topk_group: 1`), and the modeling code of the released weights selects the 8 experts by their scores plus a per-expert bias (`e_score_correction_bias`) and weights them by the scores without it, so the bias corrects the load without an auxiliary loss.
- `normalization` is [[RMSNorm]]: the configuration sets `rms_norm_eps` to 1e-5, and the Kimi K2 report refers to the RMS-Norm that bounds the norm of the input to attention (Appendix E).
- `norm-placement` and `connection` are left empty: neither source states where the normalization stands relative to a block, and neither states the residual connection.
- The Kimi K2 report gives the pretraining recipe of Kimi K2 and the Kimi K2.5 report that of Kimi K2.5, and neither states the pretraining data, token count, optimizer, schedule, batch size, number format or post-training method of Kimi K2.6. These properties are left empty. The optimizer named for the K2 family is MuonClip, which is Muon with QK-Clip (Kimi K2 report, Section 2.1); it is not an entry of the catalogue, and no entry for it is planned.
- The release month is that of the Hugging Face repository of the weights, created on 2026-04-14, and of the announcement of the release, https://www.kimi.com/blog/kimi-k2-6.html; the model card itself gives no date.