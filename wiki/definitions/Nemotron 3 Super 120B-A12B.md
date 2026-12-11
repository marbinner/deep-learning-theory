---
type: definition
kind: object
family: trained-model
summary: "NVIDIA's 120.6-billion-parameter open-weight hybrid Mamba-2/attention mixture-of-experts language model of March 2026, with 12.7 billion active parameters and a context of up to 1,048,576 tokens."
axis: architecture
source: "[[nvidia2026nemotron]]"
locator: "Abstract; Sections 2.1 to 2.4 and 3.1 to 3.2"
# Release
developer: NVIDIA
released: "2026-03-11"
open-weights: true
license: "NVIDIA Nemotron Open Model License"
modalities: text
config: https://huggingface.co/nvidia/NVIDIA-Nemotron-3-Super-120B-A12B-BF16/raw/main/config.json
# Size
parameters: 1.206e11
active-parameters: 1.27e10
layers: 88
width: 4096
ffn-width: 2688
head-dimension: 128
attention-heads: 32
key-value-heads: 2
vocabulary: 131072
context-length: 1048576
tied-embeddings: false
# Attention
token-mixer: ["[[Mamba-2]]", "[[Grouped-query attention]]"]
layer-pattern: "Mamba-2 and MoE layers paired, with global attention at layers 8, 17, 26, 37, 48, 59, 70 and 79 (8 of 88)"
positional-encoding: "[[NoPE]]"
qk-norm:
# Feed-forward
activation: "[[Squared ReLU]]"
experts: 512
active-experts: 22
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2.5e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "3,072 sequences x 8,192 tokens (25.17 M tokens)"
precision: [bf16, fp8, fp4]
multi-token-prediction: true
data: "A pretraining corpus in 16 high-level categories, dominated by five quality groups of web crawl, with math, Wikipedia, code, Nemotron-CC-Code, academic text, Crawl++, multilingual data, finepdfs and synthetic SFT-style data, in a two-phase curriculum whose second phase begins at 80% of the tokens."
# Post-training
post-training: ["[[Reinforcement learning with verifiable rewards]]", "[[Group relative policy optimization]]", "[[Reinforcement learning from human feedback]]"]
reasoning-mode: switchable
distilled-from:
review: draft
---

**Nemotron 3 Super 120B-A12B** is NVIDIA's open-weight hybrid Mamba-2/attention mixture-of-experts language model, released in March 2026: 88 blocks of width 4096, 120.6 billion parameters in all and 12.7 billion active for one token (12.1 billion excluding the embeddings). Forty blocks are [[Mamba-2]] state-space layers, forty are mixture-of-experts layers and eight are [[Grouped-query attention]] layers that serve as global anchors; each mixture-of-experts layer holds 512 routed experts of width 2688, of which the top 22 act on a token, plus one shared expert of width 5376, and the routed experts and their all-to-all traffic operate in a latent space of dimension 1024, which is the LatentMoE design. The router scores are sigmoid, and the top-22 choice uses a per-expert correction bias under [[Auxiliary-loss-free load balancing]], together with a load-balancing loss; the experts use a squared-ReLU activation (the configuration's `relu2`). Every block applies [[RMSNorm]] before its mixer and adds a [[Residual connection]], the input embedding and the output layer are untied, and no positional encoding enters the model ([[NoPE]]). A shared-weight multi-token-prediction head predicts several future tokens and serves as the draft model of speculative decoding. The model was pretrained on 25 trillion tokens in NVFP4, with BF16 and MXFP8 for selected layers, using [[AdamW]] and a [[Warmup-stable-decay]] schedule, then post-trained with supervised fine-tuning, [[Reinforcement learning with verifiable rewards|RLVR]] across 21 environments, software-engineering reinforcement learning and [[Reinforcement learning from human feedback|RLHF]] under asynchronous [[Group relative policy optimization|GRPO]], and it supports reasoning-off, regular and low-effort reasoning modes. Its context length is up to 1,048,576 tokens.

```quote
We describe the pre-training, post-training, and quantization of Nemotron 3 Super, a 120 billion (active 12 billion) parameter hybrid Mamba-Attention Mixture-of-Experts model. Nemotron 3 Super is the first model in the Nemotron 3 family to 1) be pre-trained in NVFP4, 2) leverage LatentMoE, a new Mixture-of-Experts architecture that optimizes for both accuracy per FLOP and accuracy per parameter, and 3) include MTP layers for inference acceleration through native speculative decoding.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, at the address in `config`; it agrees with Table 1 on 88 layers, a width of 4096, 32 query heads, 2 key-value heads of dimension 128, 512 routed experts of width 2688, a shared expert of width 5376, top-22 routing and a latent dimension of 1024. The configuration gives one shared expert, untied embeddings, 131,072 vocabulary tokens, a maximum of 262,144 positions and a layer pattern of 40 `M` (Mamba-2), 40 `E` (mixture of experts) and 8 `*` (attention) symbols.
- The report gives 120.6 B total parameters and 12.7 B active (12.1 B excluding the embeddings); the [model card](https://huggingface.co/nvidia/NVIDIA-Nemotron-3-Super-120B-A12B-BF16) rounds these to 120 B and 12 B. The entry uses the report's numbers.
- The report and the model card state a context of up to 1,048,576 tokens; the configuration's `max_position_embeddings` is 262,144, which the model card calls the default that fits in memory. The entry gives the supported length.
- The report says that the model omits positional embeddings, and the released `modeling_nemotron_h.py` applies no rotary embedding; the configuration's `rope_theta` and `partial_rotary_factor` are therefore not used, and `positional-encoding` names [[NoPE]].
- The report does not name the activation of the feed-forward blocks; the configuration sets `mlp_hidden_act` to `relu2`, so `activation` names [[Squared ReLU]]. The Mamba blocks use `silu` internally, which is not the feed-forward activation.
- The report does not state where the normalization stands; the released `NemotronHBlock` applies `NemotronHRMSNorm` before its mixer and adds the residual, so `norm-placement` is `pre` and `connection` names [[Residual connection]].
- The report describes the router as a sigmoid score with expert biasing and auxiliary-loss-free load balancing, and the configuration sets one expert group and selects one (`n_group` 1, `topk_group` 1), so expert grouping is effectively off, with top-22 routing and a routed scaling factor of 5.0; the configuration's 8 groups are the Mamba groups of Table 1. `routing` names [[Auxiliary-loss-free load balancing]]; the wiki has no entry for the top-k token-choice rule itself, and the model also uses a standard load-balancing loss with coefficient 1e-4.
- The report does not state a normalization of queries and keys before their product, so `qk-norm` is left empty.
- `precision` names BF16, FP8 and FP4 because Table 3 uses NVFP4 for most linear layers, BF16 for the final 15% of the network, the latent projections, the MTP layers, the QKV and attention projections and the embeddings, and MXFP8 for the Mamba output projection.
- `post-training` names [[Reinforcement learning with verifiable rewards]], [[Group relative policy optimization]] and [[Reinforcement learning from human feedback]]. The report also names supervised fine-tuning, SWE-RL and PivotRL; the wiki has no entries for the last two, and supervised fine-tuning is not an entry of the `rl-algorithm` or `loss` families.
- `distilled-from` is left empty: the report uses teacher models to generate parts of the SFT data, but it does not describe the model as distilled from one model.
- The report describes the training data by category and mixture, not by a list of sources with sizes; `data` gives the categories and the two-phase curriculum.
- The model card lists 15.57 trillion tokens across 153 datasets, while the report gives 25 trillion training tokens; the entry gives the report's training-token count, and the two numbers count different things.
