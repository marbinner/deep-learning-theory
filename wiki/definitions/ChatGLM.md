---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI's bilingual conversational model of 14 March 2023, the aligned GLM-130B served as the online product at chatglm.cn; the smaller ChatGLM-6B was open-sourced the same day and its weights were not released."
axis: architecture
source: "[[glm2024chatglm]]"
locator: "Section 1"
# Release
developer: "Zhipu AI"
released: "2023-03-14"
open-weights: no
license:
modalities: text
config:
# Size
parameters: 1.3e11
active-parameters:
layers:
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary:
context-length: 2048
tied-embeddings:
# Attention
token-mixer:
layer-pattern:
positional-encoding:
qk-norm:
# Feed-forward
activation:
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
data:
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**ChatGLM** is Zhipu AI's conversational model of 14 March 2023, the model the family report calls ChatGLM-130B, the aligned model that went live that day: the report introduces ChatGLM as "an evolving family of large language models" and says that instruction tuning was started on [[GLM-130B]], that the base models were then aligned with supervised fine-tuning and reinforcement learning from human feedback on prompt-response pairs crafted from scratch, and that "on March 14, 2023, the aligned model, ChatGLM-130B, went live on https://chatglm.cn" ([[glm2024chatglm]], Abstract; Section 1) — the online product of that day, served from chatglm.cn, and the model this entry is about. The report names the smaller version of the same day, [[ChatGLM-6B]], open-sourced together with it, designed to have 6.2 billion parameters for fast iteration of pre- and post-training techniques and data selection and for local deployment on consumer-grade graphics cards under INT4 quantization, and gives the context length of the first generation as 2K tokens (Sections 1 and 2). Its base model is [[GLM-130B]], the bilingual English–Chinese model of 130 billion parameters that [[zeng2022glm]] describes, and the report begins the account of the launch with the instruction tuning of that model and its alignment. What is particular about it is that of the two models of that release only the small one was open: the report open-sources ChatGLM-6B and gives the online model as a service at chatglm.cn, and no source states that its weights were released, so the entry records no weights and no licence for it. The sources give of the model itself its date, its base model, its alignment and its context length, and no architecture of its own beyond that base model: no number of layers, of width, of attention heads, of a vocabulary or of training tokens, and no optimizer, schedule, batch size or precision; the entry leaves those out.

```quote
Following this, we initiated instruction tuning on GLM-130B. [...] On March 14, 2023, the aligned model, ChatGLM-130B, went live on https://chatglm.cn. In addition, a smaller version, ChatGLM-6B [13], was open-sourced on the same day, attracting significantly more attention than anticipated.
```

## Remarks

- The name. The report calls ChatGLM "an evolving family of large language models" (Abstract) and gives the model that went live on chatglm.cn on 14 March 2023 the name ChatGLM-130B, the aligned form of GLM-130B (Section 1); it says which model took the family's name nowhere. The catalogue holds one entry, this one, for that model: the hub plans it as "Zhipu AI's closed model of March 2023, whose weights were not released", beside [[ChatGLM-6B]], [[ChatGLM2-6B]] and [[ChatGLM3-6B]]. The entry is that model, and the report's name for it is ChatGLM-130B.
- `parameters` is the 130 billion that [[zeng2022glm]] states for GLM-130B, the base model the family report says the aligned model is: the report's account of the launch begins with the instruction tuning of GLM-130B and its alignment with SFT and RLHF, and the goal it states for the pre-training of GLM-130B was "a 100B-scale model to match or surpass GPT-3 (davinci)". No source states a parameter count of the aligned model itself, so the figure is the base model's, and the entry says so. `active-parameters` is left empty, as no source states it.
- `developer` is Zhipu AI: the report's authors are the Team GLM of Zhipu AI and Tsinghua University, and the model is the product the report says went live on chatglm.cn; the entry follows the company the hub names and the product the report describes. `released` is the day the report gives, 14 March 2023. `modalities` is text: the report describes a model that answers in Chinese and English text and names no image, audio or video input.
- `open-weights` is no: the report open-sources ChatGLM-6B on the same day and gives the online model as a service at chatglm.cn, and neither report states that the weights of the aligned model were released. `license` is left empty: no source states a licence for the model. `config` is left empty: no configuration file of the model is published, the weights not being released.
- `context-length` is the 2K the report gives for the first generation of the models, ChatGLM, before the extension to 32K and to 128K and 1M (Section 2). The architecture properties are left empty: the report's description of DeepNorm, RoPE and a gated linear unit with GeLU is its description of GLM-130B, the base model (Section 2), and no source says that the aligned model kept them, so `token-mixer`, `positional-encoding`, `normalization`, `connection` and `activation` are left empty rather than carried over. `layers`, `width`, `ffn-width`, `head-dimension`, `attention-heads`, `key-value-heads`, `vocabulary`, `tied-embeddings`, `layer-pattern`, `qk-norm`, `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `norm-placement` are left empty, as no source states them for this model.
- `training-tokens`, `optimizer`, `schedule`, `batch-size`, `precision` and `multi-token-prediction` are left empty: the report gives the 400 billion tokens of the pre-training of GLM-130B and nothing of the aligned model's own training. `data` is left empty: the report names the corpus of the family's pre-training as multilingual, mostly English and Chinese, for the later generations, and says nothing of the corpus of the aligned model of March 2023 beyond its base model.
- `post-training` links reinforcement learning from human feedback: the report says the base models were aligned with supervised fine-tuning and RLHF and that the prompt-response pairs of the first generation were mostly annotated by the model developers (Section 2). Supervised fine-tuning has no entry of the catalogue to link, and the catalogue takes `post-training` only from the families `rl-algorithm` or `loss`. `reasoning-mode` is left empty: no source states whether the model reasons. `distilled-from` is left empty: the report says the model is the aligned form of GLM-130B, which the entry names in its text, and no source says it was trained on the outputs of another model. `built-from` is left empty because the property takes it only where no property of the family names what the entry is made of, and the family names the base model nowhere.
- The quote is the report's own words, copied from its Section 1 with `[...]` for the passage between the first and the second sentence; `dlt verify` compares it with the text of the paper on arXiv.