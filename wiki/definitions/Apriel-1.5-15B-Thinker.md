---
type: definition
kind: object
family: trained-model
summary: "ServiceNow's open-weights 15-billion-parameter multimodal reasoning model, built from Pixtral-12B-Base-2409 by depth upscaling and mid-training without reinforcement learning."
aliases: ["Apriel-1.5-15b-Thinker", "Apriel 1.5 15B Thinker"]
axis: architecture
source: "[[radhakrishna2025apriel]]"
locator: "Abstract; Sections 2-4"
# Release
developer: ServiceNow
released: "2025-09-30"
open-weights: true
license: MIT
modalities: [text, image]
config: https://huggingface.co/ServiceNow-AI/Apriel-1.5-15b-Thinker/raw/main/config.json
# Size
parameters: 14863859712
active-parameters:
layers: 48
width: 5120
ffn-width: 14336
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 131072
context-length: 262400
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "The model is mid-trained, not pretrained from scratch: the report describes no pretraining corpus of its own. Its base is Pixtral-12B-Base-2409 ([[Pixtral 12B]]), whose pretraining data the entry describes; the mid-training stages use replay tokens from the depth-upscaling stage and web content, technical literature, mathematical problem sets, programming code and StackExchange discussions (depth upscaling); mathematical and scientific reasoning, coding and general knowledge (CPT stage 1); synthetic image-reconstruction, visual-matching, object-detection and counting samples (CPT stage 2)"
# Post-training
post-training:
reasoning-mode: always
distilled-from:
built-from: "[[Pixtral 12B]]"
review: draft
---

**Apriel-1.5-15B-Thinker** is ServiceNow's 15-billion-parameter open-weights multimodal reasoning model, released on 30 September 2025 under the MIT licence ([the model card](https://huggingface.co/ServiceNow-AI/Apriel-1.5-15b-Thinker), [[radhakrishna2025apriel]]). It is a vision-language model that the report places in the LLaVA family, with a two-layer fully connected projection network between its vision encoder and its multimodal decoder (Section 2). It is built from [[Pixtral 12B]] — the report starts from the base checkpoint `mistralai/Pixtral-12B-Base-2409` — by a mid-training recipe in three stages, with no reinforcement learning or preference optimization: depth upscaling of the decoder from 40 to 48 hidden layers, then two stages of multimodal continual pre-training (the first on a mixture of text-only, replayed and multimodal tokens, the second on synthetic samples for image reconstruction, visual matching, object detection and counting), then high-quality text-only supervised fine-tuning on instruction-response pairs with explicit reasoning traces spanning mathematics, coding, science and tool use. The released decoder has 48 blocks of width 5,120, each with [[Grouped-query attention]]: 32 query heads and 8 key and value heads of dimension 128, a gated feed-forward block of width 14,336 with the [[SwiGLU]] activation, [[RMSNorm]] before the attention and before the feed-forward block, and [[RoPE]]; the configuration of the released weights gives these numbers, together with a longest position of 262,400 tokens, a vocabulary of 131,072 tokens and untied input and output embeddings. The model reasons by default: the model card says it performs extensive reasoning by default, and the report trains on responses that carry explicit reasoning steps (Section 4).

```quote
We present Apriel-1.5-15B-Thinker, a 15-billion parameter open-weights multimodal reasoning model that achieves frontier-level performance through training design rather than sheer scale. Starting from Pixtral-12B, we apply a progressive three-stage methodology: (1) depth upscaling to expand reasoning capacity without pretraining from scratch, (2) staged continual pre-training that first develops foundational text and vision understanding, then enhances visual reasoning through targeted synthetic data generation addressing spatial structure, compositional understanding, and fine-grained perception, and (3) high-quality text-only supervised fine-tuning on curated instruction-response pairs with explicit reasoning traces spanning mathematics, coding, science, and tool use. Notably, our model achieves competitive results without reinforcement learning or preference optimization, isolating the contribution of our data-centric continual pre-training approach.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`: the `text_config` block gives `num_hidden_layers` 48, `hidden_size` 5120, `intermediate_size` 14336, `head_dim` 128, `num_attention_heads` 32, `num_key_value_heads` 8, `max_position_embeddings` 262400, `vocab_size` 131072, `hidden_act` `silu`, `tie_word_embeddings` false, `rms_norm_eps` 1e-05 and `rope_theta` 1000000000; the `vision_config` block gives the vision encoder 24 layers of width 1024 with 16 heads of dimension 64 and a patch size of 16; the report gives no numbers for it, and the [[Pixtral 12B]] entry records the same for the base model's encoder. The report states the depth upscaling itself, from 40 to 48 hidden layers (Section 2), and the configuration agrees with the 48; it does not state the width, the head counts or the head dimension, which are read from the configuration.
- The 32 query heads and 8 key and value heads of dimension 128 make the attention [[Grouped-query attention]], in which four query heads share each key and value head, as in the base model. The feed-forward block is gated: the safetensors of the release give each block three projections, `gate_proj` and `up_proj` of width 14,336 and `down_proj` back to 5,120, which is [[SwiGLU]], the gated linear unit whose gate is [[SiLU]], as the [[Pixtral 12B]] entry records for the base model's blocks; the configuration sets `hidden_act` to `silu`, the activation inside the [[SwiGLU]] gate, as the [[LLaVA-1.5 13B]] entry reads the same key for its own configuration.
- The safetensors header gives each block two normalization vectors, `input_layernorm` and `post_attention_layernorm`, before its attention and before its feed-forward layer, which is pre-normalization; the `rms_norm_eps` of the configuration names [[RMSNorm]]. No source states how the blocks are connected beyond the residual structure of the LLaVA-style design the report describes, so `connection` is left empty. The header gives no query-key normalization tensor and no source states query-key normalization, so `qk-norm` is left empty.
- The report places the model in the LLaVA family: it says Pixtral follows the LLaVA architecture, a vision encoder connected to a multimodal decoder through a two-layer fully connected projection network (Section 2), and the configuration's `architectures` is `LlavaForConditionalGeneration`. The two-layer network is the report's own description of the connection; [[liu2023visual]] describes a single trainable projection matrix joining the vision encoder to the language model, not a two-layer one. The vision encoder is not among the 48 blocks the configuration's `text_config` counts, so `layers`, `width` and the other properties name the language decoder; the vision encoder's numbers are those of the base model's encoder, which the [[Pixtral 12B]] entry records.
- `parameters` is the count of the safetensors of the released checkpoint, 14,863,859,712: 14,428,902,400 in the language model, 403,489,792 in the vision encoder and 31,467,520 in the two-layer projection network. The report and the model card give 15 billion parameters, which is the model's name and the entry's rounding of the exact count. The safetensors header also gives the embedding and the output layer separately, with the configuration's `tie_word_embeddings` false, so `tied-embeddings` is false.
- `released` is the date the weights went out, which the report does not give: the repository's commit history carries "Upload model Apriel 1.5 Thinker" on 30 September 2025 (Hugging Face API), and the arXiv record of the report is of 1 October 2025. The licence is the model card's MIT, which the report's abstract also states.
- `data` names what the report says of the data of each mid-training stage and points to the base model's entry for the corpus the model was pretrained on, which the report gives no more than the name Pixtral-12B-Base-2409 (Section 2). The report gives no number of training tokens, no optimizer, no learning-rate schedule and no batch size for any stage, so `training-tokens`, `optimizer`, `schedule` and `batch-size` are left empty; it gives the sequence lengths (8192 for the depth upscaling and the projection realignment, 32768 for CPT stage 1, 16384 for CPT stage 2 and 32768 for the first SFT run, with a longer-sequence run at 49,152) and the learning rates (5e-5 for the depth upscaling and CPT stage 1, 1e-5 for CPT stage 2 and the SFT runs) in Sections 2-4.
- `precision` is left empty: no source states a number format for any stage of training. The configuration's `torch_dtype` is `bfloat16` and the safetensors of the release are stored as BF16, which is the storage type of the released weights; the card names the training stack (Fast-LLM) and the hardware (640 H100 GPUs, 7 days) and no format, and the report names none either.
- `post-training` is left empty: the report's post-training is supervised fine-tuning on curated and synthesized text samples, annotated with gpt-oss-120b, with the loss computed only on the response (Section 4), and the catalogue has no entry of the families `rl-algorithm` or `loss` for supervised fine-tuning that the property takes, as the [[Apertus 8B]], [[PaliGemma]] and [[Alpaca 7B]] entries record for the same reason. The report states that no reinforcement learning or preference optimization was applied. `reasoning-mode` is always: the model card says the model performs extensive reasoning by default, with the chat template asking for reasoning steps before the final response, and neither the report nor the card names a mode in which it does not; the report trains on responses that carry explicit reasoning steps (Section 4), which is a fact about the data and not about the released model.
- `distilled-from` is left empty: the model is built from the Pixtral-12B-Base-2409 checkpoint, whose weights it continues, not from a model whose outputs it was trained on. The report curates and synthesizes the prompts and employs open-source models as annotators, adopting gpt-oss-120b as its annotator (Section 4); the property names a model whose outputs the model was trained on, and the report says no more than that, so `distilled-from` is left empty, as the [[LLaVA-1.5 13B]] entry records for GPT-4.
- The model is dense: no source states a mixture-of-experts layer, the configuration has no mixture-of-experts fields and gives one feed-forward width, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty. `multi-token-prediction` is left empty: no source says the model was trained to predict more than the next token. `layer-pattern` is left empty: every language block holds the same token mixer.
- `context-length` is the configuration's `max_position_embeddings`, 262400, the longest position the released weights were configured for. The model card's vLLM example serves the model with `--max-model-len 131072`, half that number; the entry records the configuration's number, unlike the [[Magistral Small]] entry, whose configuration carries the model card's recommendation.
- The entry links [[Grouped-query attention]], [[RoPE]], [[RMSNorm]], [[SwiGLU]], [[SiLU]], [[Pixtral 12B]], [[LLaVA-1.5 13B]], [[Apertus 8B]], [[PaliGemma]], [[Alpaca 7B]], [[Magistral Small]] and [[liu2023visual]]; the wiki has no entry of the catalogue for the LLaVA architecture itself or for the depth-upscaling procedure, so neither is linked.
