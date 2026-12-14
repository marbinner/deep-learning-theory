---
type: definition
kind: object
family: trained-model
summary: "Cohere's open-weights 8-billion-parameter multilingual instruction-tuned model of October 2024, covering 23 languages, built on the Command series and post-trained by data arbitrage, iterative DPO and model merging."
axis: architecture
source: "[[dang2024ayaexpanse]]"
locator: "Section 1, Section 2, Section 3; the configuration of the released weights; the model card for the licence and the context length; the Hugging Face repository's record for the release date"
# Release
developer: "Cohere For AI and Cohere"
released: "2024-10-23"
open-weights: yes
license: "CC-BY-NC 4.0 with an acceptable use addendum"
modalities: [text]
config: https://huggingface.co/CohereLabs/aya-expanse-8b/raw/main/config.json
# Size
parameters: 8028033024
active-parameters:
layers: 32
width: 4096
ffn-width: 14336
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 256000
context-length: 8192
tied-embeddings: yes
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: false
# Feed-forward
activation: "[[SwiGLU]]"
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
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "The base models are pre-trained on the Command data mixture, which includes texts from 23 languages: Arabic, Chinese (simplified & traditional), Czech, Dutch, English, French, German, Greek, Hebrew, Hindi, Indonesian, Italian, Japanese, Korean, Persian, Polish, Portuguese, Romanian, Russian, Spanish, Turkish, Ukrainian and Vietnamese"
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**Aya Expanse 8B** is the 8-billion-parameter model of the Aya Expanse family, Cohere For AI and Cohere's open-weights release of October 2024 of multilingual instruction-tuned language models covering 23 languages, built on the recent Cohere Command series, whose pre-trained models are drawn from a data mixture of texts from those 23 languages. Its released weights hold 8,028,033,024 parameters in 32 blocks of width 4096, each holding [[Grouped-query attention]] with 32 query heads and 8 key and value heads of dimension 128 and a [[SwiGLU]] block of width 14336; positions enter through [[RoPE]], the input and output embeddings are shared over a vocabulary of 256,000 tokens, and the context extends to 8192 tokens, which the report and the model card state as 8K. The post-training recipe is multilingual data arbitrage for the supervised fine-tuning — a pool of teacher models per language group, an internal reward model as arbiter selecting the best completion per prompt — then preference training by [[Direct preference optimization]]: one offline stage on the highest- and lowest-reward arbitrage responses, then three iterations of online DPO with generations ranked by an internal reward model, and weighted-averaging model merging in the arbitrage phase and at every preference-training iteration. The model card and the report name no single base model of the Command series for this size, so `built-from` is left empty, and the catalogue has no entry for the supervised fine-tuning or for the merging, so the entry names only the DPO that the report names.

```quote
We introduce the Aya Expanse, a family of multilingual instruction-tuned language models that support 23 languages, [...] Developed by Cohere For AI and Cohere, the Aya Expanse models are an open-weights release of both 8-billion and 32-billion parameters [...] The Aya Expanse model family is based on the recent Cohere [...] which are pre-trained using a data mixture that includes texts from 23 languages. [...] Regarding the models used as the base for Aya Expanse, the 8B model is trained with a maximum context length of 8K [...] Similar to previous Aya 23 models [Aryabumi et al., 2024], both 8B and 32B models use SwiGLU activation function [Shazeer, 2020], RoPE positional embeddings [Su et al., 2021] and grouped-query attention [Ainslie et al., 2023]. [...] In the first preference training stage, we train on data curated by taking the highest and lowest reward responses from the Arbitrage stage as the chosen and rejected completions, which makes the first stage of DPO training offline. [...] After offline preference training, we run online iterative DPO [...] For both models, we repeat this process for 3 iterations
```

## Remarks

- The official repository `CohereLabs/aya-expanse-8b` is gated: its `config.json`, its README and its weights need an accepted licence agreement, and `config` gives the official file, which could not be read. The architectural numbers were read from the configuration of the public mirror `adamo1139/aya-expanse-8b-ungated`, which states on its page that it is Aya Expanse 8B ungated: `num_hidden_layers` 32, `hidden_size` 4096, `intermediate_size` 14336, `num_attention_heads` 32, `num_key_value_heads` 8, `vocab_size` 256000, `max_position_embeddings` 8192, `hidden_act` silu, `use_qk_norm` false, `rope_theta` 10000, `attention_bias` false, and no `tie_word_embeddings` key, which the Cohere configuration defaults to true; the same numbers were read independently from the 4-bit conversion `mlx-community/aya-expanse-8b-4bit`, made from the official weights.
- The parameter count is the exact total the Hugging Face API gives for the official repository, 8,028,033,024 in F16, the same count as the Aya 23 8B, whose released weights the mirror's safetensors index also agrees with (16,056,066,048 bytes over four files). The count agrees with the configuration: 4096 × 256000 embedding parameters, 32 blocks of four attention projections and three feed-forward projections of 4096 × 14336, and one normalization weight vector per block plus a final one.
- The head dimension is 128: the configuration's width over its number of query heads, 4096/32; no source states it as a number for this model. The token mixer, the positional encoding and the activation are named by the report for both sizes of the family (Section 3), and the configuration's 8 key-value heads for 32 query heads is the grouping the report names.
- The licence is CC-BY-NC 4.0 with an acceptable use addendum: the repository's record tags it `cc-by-nc-4.0` and its card links the CC-BY-NC licence agreement and the acceptable use policy. The modalities are text in and text out, as the card states; the context length is 8192, the card's 8K read as the configuration's `max_position_embeddings`, and the report says the 8B base was trained with a maximum context length of 8K.
- The release date is the creation date of the Hugging Face repository, 2024-10-23, which the repository's record gives; the report was submitted to arXiv on 2024-12-05. The card names Cohere Labs as the developer and the report names Cohere For AI and Cohere (Section 1), and the entry records both as the sibling entries do.
- `built-from` is left empty: the report says only that the family is "based on the recent Cohere Command series" and names no single base model for the 8B, unlike the Aya 23 entry, whose report names Command R for its 35B; the model card links the Command family without naming a model, and its configuration's `_name_or_path`, an internal checkpoint name, names none either. The catalogue has entries for [[Command R]], [[Command R Plus]] and [[Command A]], and plans [[Command R7B]], none of which the report names as the base of this model. The report does not call Aya Expanse a variant of any entry of the family, so `variant-of` is left empty.
- `post-training` names [[Direct preference optimization]], which the report names for the preference-training stage (Section 2.2: "the first stage of DPO training offline", "online iterative DPO"). The supervised fine-tuning with multilingual data arbitrage and the weighted-averaging model merging of the same recipe have no entry of the families `rl-algorithm` or `loss`, so the property names only the DPO; the arbitrage and the merging are described in the body. `reasoning-mode` is left empty: the report says nothing about a reasoning mode. `distilled-from` is left empty: the arbitrage samples from a pool of internal teacher models, none of which the report names, and distillation is not what the report calls the recipe.
- The model is dense: it has no routed experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` is empty because no source states a number of active parameters.
- The report names no normalization layer, residual connection or block pattern for this model, so `normalization`, `norm-placement`, `connection` and `layer-pattern` are left empty; the `transformers` implementation of the `cohere` architecture normalizes the input once, before both branches, as the Aya 23 entry records, but this is a reading of the implementation, not a statement of the report.
- `training-tokens`, `optimizer`, `schedule`, `batch-size`, `precision` and `multi-token-prediction` are left empty: the report states no pre-training number for either size and refers to the Command series for the pre-training. The `torch_dtype` of the configuration, float16, is the format in which the released weights are stored and not a property of the training.
- `data` records the pre-training data as the report states it (Section 3): the Command mixture including texts from the 23 languages the model covers. The report gives no other number or composition for it.