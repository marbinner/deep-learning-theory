---
type: definition
kind: object
family: trained-model
summary: "Snowflake AI Research's 480-billion-parameter dense-and-mixture-of-experts hybrid language model of April 2024, released with open weights as Snowflake/snowflake-arctic-instruct."
axis: architecture
source: "[[cai2024survey]]"
locator: "Table III; Section IV-B"
# Release
developer: Snowflake AI Research
released: "2024-04-24"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/Snowflake/snowflake-arctic-instruct/raw/main/config.json
# Size
parameters: 480e9
active-parameters: 17e9
layers: 35
width: 7168
ffn-width: 4864
head-dimension: 128
attention-heads: 56
key-value-heads: 8
vocabulary: 32000
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SwiGLU]]"
experts: 128
active-experts: 2
shared-experts:
routing: "[[Top-k gating]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
# Pretraining
training-tokens: 3.5e12
data: "A three-stage curriculum: generic skills in the first stage of 1T tokens, and enterprise-focused skills such as coding, math and SQL in the two later stages of 1.5T and 1T tokens."
review: draft
---

**Snowflake Arctic** is an auto-regressive [[Transformers|Transformer]] language model whose blocks combine a dense transformer with a residual mixture of experts, released by Snowflake AI Research on 24 April 2024 with open weights under the Apache 2.0 licence. Snowflake's [announcement](https://www.snowflake.com/en/blog/arctic-open-efficient-foundation-language-models-snowflake/) describes a 10-billion-parameter dense transformer with a residual 128×3.66-billion-parameter mixture-of-experts MLP, 480 billion parameters in all and 17 billion active, and a router that chooses 2 of its 128 experts for each token. The configuration file of the released weights gives 35 blocks, a width of 7168, experts of width 4864 with the [[SwiGLU]] activation, [[Grouped-query attention]] with 56 query heads and 8 key and value heads of dimension 128, a vocabulary of 32000 tokens, a longest position of 4096, untied input and output embeddings, rotary position embeddings with base $10000$ and [[RMSNorm]] with epsilon $10^{-5}$. It was pretrained on 3.5 trillion tokens in a three-stage curriculum that gives generic skills in a first stage of 1 trillion tokens and enterprise-focused skills in two later stages of 1.5 and 1 trillion tokens.

```quote
Arctic Instruct 2024.4 Snowflake 17B 480B [...] A comparable method to enhance overlapping is employed in the Dense-MoE hybrid transformer architecture, as delineated in Snowflake Arctic [29], which bears resemblance to the LoRA MoE framework discussed in Section IV-C3 and illustrated in Figure 6 (d).
```

## Remarks

- The quote opens with the row of Table III of [[cai2024survey|the survey]] that lists Arctic Instruct. The table lists open-source models with their activated and total parameters, their developer and release month and the address of their weights, and its row gives Arctic Instruct, April 2024, Snowflake, 17B activated and 480B total parameters, and the repository `Snowflake/snowflake-arctic-instruct`.
- Snowflake published no technical report on arXiv for Arctic, so the entry's `source` is the survey that tabulates it, as for [[DBRX]]; the model's own description is Snowflake's announcement, [Snowflake Arctic: The Best LLM for Enterprise AI — Efficiently Intelligent, Truly Open](https://www.snowflake.com/en/blog/arctic-open-efficient-foundation-language-models-snowflake/) of 24 April 2024, and the released weights are described by the [model card](https://huggingface.co/Snowflake/snowflake-arctic-instruct). The announcement gives the 480 billion parameters in all, the 17 billion active, the 128 experts, the top-2 gating and the token counts of the three curriculum stages; the model card gives the developer, the Apache 2.0 licence and the release date. Both are cited by their addresses.
- The numbers of the architecture are those of the configuration file of the released instruct weights, whose keys are `hidden_size` 7168, `intermediate_size` 4864, `num_hidden_layers` 35, `num_attention_heads` 56, `num_key_value_heads` 8, `num_local_experts` 128, `num_experts_per_tok` 2, `vocab_size` 32000, `max_position_embeddings` 4096, `tie_word_embeddings` false, `hidden_act` `silu`, `rope_theta` 10000 and `rms_norm_eps` `1e-05`. The announcement gives no depth, width, head count, vocabulary or context length beyond the 4K attention window, and the survey gives none either.
- The configuration has no key for the head dimension. It is 128, the width 7168 divided by the 56 query heads, the ratio that the modeling code of the released model uses.
- The 480 billion and 17 billion counts are the announcement's, and it rounds them; the survey repeats them as table entries. The [model page](https://huggingface.co/Snowflake/snowflake-arctic-instruct) of the instruct weights computes 479 billion parameters from the files.
- The entry describes the instruct checkpoint, whose configuration file is the one in `config` and whose model card names the developer, the licence and the release date. The [base checkpoint](https://huggingface.co/Snowflake/snowflake-arctic-base) has the same depth, width, experts and expert width, but its configuration gives 56 key and value heads, so its attention is multi-head rather than grouped-query; the announcement does not distinguish the two checkpoints' architectures.
- The announcement says "top-2 gating" and describes no router. The configuration sets `moe_layer_frequency` to 1 and `router_aux_loss_coef` to 0.001, and the modeling code of the released model applies a softmax to the logits of a linear gate, keeps the two largest probabilities and normalizes them, and adds a Switch Transformer load-balancing loss to the training loss. The `routing` property names [[Top-k gating]], the planned entry for sending each token to the $k$ experts with the largest router scores, which is what the announcement states.
- Each block also holds a dense residual feed-forward network of width 7168, equal to the hidden size, beside the mixture of experts, as the configuration's `parallel_attn_mlp_res` and `use_residual` and the modeling code give; `ffn-width` is the width 4864 of one expert. The announcement describes the model as a 10B dense transformer with a residual MoE MLP and does not give either width.
- The announcement names 128 experts and top-2 gating, and no expert that every token uses; the dense residual feed-forward network is not one of the routed experts, though the survey compares the two designs (Section IV-B4). The entry therefore leaves `shared-experts` empty rather than counting the dense network as a shared expert, and gives 0 dense layers, since the configuration's `moe_layer_frequency` is 1 and the modeling code makes every block a mixture-of-experts layer.
- The announcement gives no optimizer, learning-rate schedule, batch size or training precision, and neither it nor the model card says where the normalization stands relative to a block or what form the residual connection takes, so `optimizer`, `schedule`, `batch-size`, `precision`, `norm-placement` and `connection` are left empty. The configuration's `torch_dtype` `bfloat16` is the storage format of the released weights, not a statement about the precision of training.
- Neither the announcement nor the model card says how the instruct checkpoint was trained from the base checkpoint. The announcement states that a LoRA-based fine-tuning pipeline is released, without saying that the instruct checkpoint was trained with it or naming the data of the checkpoint, so `post-training` is left empty; the entry is the instruct release and not a separate fine-tune.
- The announcement calls the model auto-regressive and says nothing of predicting more than the next token, so `multi-token-prediction` is left empty. The model card states that the model takes text as input and generates text and code, and `modalities` gives text, which is what it takes as input.
