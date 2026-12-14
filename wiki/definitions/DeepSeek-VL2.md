---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's 27-billion-parameter mixture-of-experts vision-language model of December 2024, with 4.5 billion active parameters and a dynamic tiling SigLIP vision encoder."
axis: architecture
source: "[[wu2024deepseekvl2]]"
locator: "Abstract, Section 2, Table 1; configuration file"
# Release
developer: DeepSeek-AI
released: "2024-12-13"
open-weights: true
license: DeepSeek Model License
modalities: [image, text]
config: https://huggingface.co/deepseek-ai/DeepSeek-VL2/raw/main/config.json
# Size
parameters: 2.7e10
active-parameters: 4.5e9
layers: 30
width: 2560
ffn-width: 1536
attention-heads: 32
vocabulary: 129280
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
layer-pattern: "MLA in all 30 layers"
# Feed-forward
experts: 72
active-experts: 6
shared-experts: 2
routing: "[[DeepSeekMoE]]"
dense-layers: 1
# Residual stream
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 8.18e11
optimizer: "[[AdamW]]"
schedule: "[[Step decay]]"
batch-size: "3360 sequences of 4096 tokens at pretraining, 256 at alignment, 64 at fine-tuning"
precision: [bf16]
data: "About 70% vision-language and 30% text-only data: interleaved image-text data (WIT, WikiHow, a 30% sample of OBELICS, Wanjuan and in-house collections), recaptioned image captions, OCR data including LaTeX OCR and 12M RenderedText, visual QA, visual grounding and grounded conversation data"
# Post-training
reasoning-mode: none
review: draft
---

**DeepSeek-VL2** is a Mixture-of-Experts vision-language model of DeepSeek-AI, released with open weights on 13 December 2024, the largest of a series of three variants, Tiny, Small and DeepSeek-VL2, whose activated parameters are 1.0B, 2.8B and 4.5B, their language models alone having 0.57B, 2.4B and 4.1B. It follows the [[LLaVA-1.5 13B|LLaVA]]-style design of three modules — a vision encoder, a vision-language adaptor and a Mixture-of-Experts language model: a SigLIP-SO400M-384 encoder, which the released configuration gives 27 layers of width 1152, encodes an image as one global thumbnail tile of $384\times 384$ pixels plus local tiles of $384\times 384$ pixels, chosen from candidate resolutions whose local tiles number at most nine, a $2\times 2$ pixel shuffle and an MLP project the tile embeddings into the language model's embedding space — the report calls the MLP two-layer, and the released adaptor's two linear layers match it — and the language model, built on DeepSeekMoE 27B, holds 30 blocks of width 2560 with [[Multi-head latent attention]] with a key-value latent rank of 512 and 32 attention heads, the 30 blocks and the rank of Table 1, which the released configuration of this variant does not restate. All but the first of the blocks are [[DeepSeekMoE]] layers with 2 shared experts and 72 routed experts of width 1536, of which 6 act on each token — the dense-first-layer rule, the expert width and the six experts per token are the released configuration's, which Table 1 does not list — the router scores the experts with a [[Logistic sigmoid]] and a per-expert bias term is kept for load balancing, as the report's reference [[Auxiliary-loss-free load balancing]] does. The model was trained in three stages — vision-language alignment with the language model frozen, vision-language pretraining on about 800 billion image-text tokens, and supervised fine-tuning — with [[AdamW]] ($\beta_1 = 0.9$, $\beta_2 = 0.95$), a cosine schedule in the first stage, [[Step decay|step decay]] in the second and a constant rate in the third, and a batch of 3360 sequences of 4096 tokens at pretraining.

```quote
We present DeepSeek-VL2, an advanced series of large Mixture-of-Experts (MoE) Vision-Language Models that significantly improves upon its predecessor, DeepSeek-VL, through two key major upgrades. For the vision component, we incorporate a dynamic tiling vision encoding strategy designed for processing high-resolution images with different aspect ratios. For the language component, we leverage DeepSeekMoE models with the Multi-head Latent Attention mechanism, which compresses Key-Value cache into latent vectors, to enable efficient inference and high throughput. [...] Our model series is composed of three variants: DeepSeek-VL2-Tiny, DeepSeek-VL2-Small and DeepSeek-VL2, with 1.0B, 2.8B and 4.5B activated parameters respectively.
```

## Remarks

- The entry describes the largest variant, the repository `deepseek-ai/DeepSeek-VL2` on Hugging Face, which the model card says is built on DeepSeekMoE-27B. The two smaller variants, DeepSeek-VL2-Tiny and DeepSeek-VL2-Small, use the same vision encoder on language models of 3B and 16B total parameters, each with an adaptor of its own width — Table 1 gives the three language models widths of 1,280, 2,048 and 2,560, and the released `projector_config.n_embed` is 1280 for Tiny, unset for Small and 2560 for DeepSeek-VL2; the entry does not describe the two smaller variants.
- The numbers of the architecture are those of the configuration file of the released weights. It gives the width of 2560, the 72 routed and 2 shared experts, the 6 experts selected per token, the single dense first layer (`first_k_dense_replace` 1) and the vocabulary of 129,280, and agrees with Table 1 of the report on all of them; the 30 layers and the [[Multi-head latent attention]] rank of 512 come from Table 1 alone, the released configuration of this variant listing no `num_hidden_layers` and no MLA-rank key. It gives the width of the dense feed-forward block, `intermediate_size` 12288, the per-expert width, `moe_intermediate_size` 1536, the untied embeddings, the maximum position of 4096 and the BF16 dtype, which Table 1 does not list. On the vocabulary the two agree for DeepSeek-VL2 at 129,280; Table 1 gives Tiny 129,280 and Small 102,400, and the released Tiny configuration gives 129,280 as Table 1 gives it, while the released Small configuration lists no vocabulary.
- The report gives the total parameters of the language model as 27B and the activated parameters of the variant as 4.5B, and Table 3 counts a further 0.4B for the vision encoder. The entry reports the activated parameters of the variant, the number the abstract gives; `parameters` is the 27B the report gives for the language model, to which Table 3 adds 0.4B for the vision encoder.
- The report states that the language model incorporates the [[Multi-head latent attention]] mechanism, which compresses the key-value cache into a latent vector; Table 1 gives its rank as 512. The configuration carries no per-head key or value counts, and the entry leaves `key-value-heads` and `head-dimension` empty: no source states the per-head dimension of this model.
- The load balancing is the bias term the report names for each expert, and the configuration names the rule with `topk_method: noaux_tc` and a sigmoid scoring function; the report's reference for the bias term is the paper the [[Auxiliary-loss-free load balancing]] note describes, and the resemblance between the two is this entry's reading, which neither source states. The router scores are sigmoid, as Table 1 gives for this variant, not the softmax of [[DeepSeekMoE]]; the report states no routing function for the whole series beyond this.
- The report gives no name to the feed-forward activation of the language model, and the released configuration sets none; the code's default is SiLU, so `activation` is left out. The fine-tuning stage of DeepSeek-VL2 uses the BF16 optimizer (the "BF16 optimizer" rows of Table 2); the report marks BF16 for no other stage and states no other number format, and the entry's `precision` takes bf16 from that row and the configuration's `torch_dtype`.
- The training tokens are those of Table 2: 2.0B in the alignment stage, 796.5B in the vision-language pretraining stage and 19.5B in the fine-tuning stage; their sum, 818B, is this entry's, and the report gives no total. The report also says "approximately 800B image-text tokens" for the pretraining stage. The batch sizes of Table 2 are 256, 3360 and 64 in the three stages, all at a sequence length of 4096.
- The vision encoder is a SigLIP-SO400M-384; the released configuration gives it 27 layers of width 1152 with 14-pixel patches, which the report does not state — the report gives only its $27\times 27=729$ visual embeddings of 1152 dimensions per tile. The wiki holds no entry for it, and the body names it. Dynamic tiling is disabled when more than two images are processed.
- The licence is the DeepSeek Model License that the model card's license section names for the use of the models; the card names the MIT licence for the code repository and says the series supports commercial use. The `released` date is the creation of the Hugging Face repository, 13 December 2024; the report first appeared on arXiv the same day.
- The post-training is supervised fine-tuning on in-house vision-language data together with the pure text dialogue data of DeepSeek-V2, which the property `post-training` cannot name, so it is left out; the reasoning mode is none. The report gives no entry of the catalogue for the vision encoder or for the dynamic tiling strategy, and both are named in the body.