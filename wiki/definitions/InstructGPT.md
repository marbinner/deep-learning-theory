---
type: definition
kind: object
family: trained-model
summary: "OpenAI's family of GPT-3 models fine-tuned with supervised learning and reinforcement learning from human feedback to follow instructions, trained at 1.3B, 6B and 175B parameters and reported in March 2022."
axis: architecture
source: "[[ouyang2022training]]"
locator: "Abstract; Sections 3.1 and 3.5; Appendix C"
# Release
developer: OpenAI
released: "2022-03"
open-weights: no
license:
modalities: [text]
config:
# Size
parameters: 1.75e11
active-parameters:
layers: 96
width: 12288
ffn-width: 49152
head-dimension: 128
attention-heads: 96
key-value-heads:
vocabulary:
context-length: 2048
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: "alternating dense and locally banded sparse attention"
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
norm-placement: pre
connection:
# Pretraining
training-tokens: 3e11
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "3.2M tokens"
precision: fp16
multi-token-prediction: no
data: "The GPT-3 pretraining mixture of filtered Common Crawl, WebText2, Books1, Books2 and English Wikipedia, trained for 300 billion tokens, then the labeler demonstrations, labeler comparisons and API prompts of the InstructGPT fine-tuning"
# Post-training
post-training: ["[[Reinforcement learning from human feedback]]", "[[Proximal policy optimization]]"]
reasoning-mode:
distilled-from:
variant-of: "[[GPT-3]]"
review: draft
---

**InstructGPT** is the family of closed autoregressive [[Transformers|Transformer]] language models that OpenAI obtained by fine-tuning pretrained GPT-3 with human feedback: labelers wrote demonstrations of the desired behaviour, GPT-3 was fine-tuned on them with supervised learning, labelers ranked outputs of the resulting model, a reward model was trained to predict those rankings, and the supervised model was optimized against the reward with [[Proximal policy optimization|proximal policy optimization]] under a per-token Kullback–Leibler penalty from the supervised model ([[ouyang2022training]]). The paper trains three sizes, 1.3B, 6B and 175B parameters, all with the GPT-3 architecture ([[ouyang2022training]]); the entry records the 175B model, whose 96 layers, width 12,288, feed-forward width 49,152 and 96 attention heads of dimension 128 are those of GPT-3 175B, which alternates dense and locally banded sparse attention across its layers and uses pre-normalization ([[brown2020language]]). Its context is 2,048 tokens, its pretraining used 300 billion tokens with [[Adam]] and a cosine learning-rate schedule, and its fine-tuning used fp16 weights and activations with fp32 master copies ([[brown2020language]]; [[ouyang2022training]]). The variant called PPO-ptx adds to the PPO objective a term that raises the log-likelihood of the pretraining distribution, which the paper reports reduces the regressions on public NLP datasets without lowering labeler preference ([[ouyang2022training]]). In human evaluations on the paper's prompt distribution, outputs of the 175B model were preferred to those of 175B GPT-3 85 ± 3% of the time, and the 1.3B model's outputs were preferred to 175B GPT-3's despite having over 100 times fewer parameters ([[ouyang2022training]]). The report publishes no weights and no configuration file, and states no licence for the model, so those properties are left empty.

```quote
Finally, we use this RM as a reward function and fine-tune our supervised learning baseline to maximize this reward using the PPO algorithm (Schulman et al.,, 2017). We illustrate this process in Figure 2. This procedure aligns the behavior of GPT-3 to the stated preferences of a specific group of people (mostly our labelers and researchers), rather than any broader notion of “human values”; we discuss this further in Section 5.2. We call the resulting models InstructGPT.
```

## Remarks

- The entry records the 175B model, the largest of the three sizes the paper trains and the one its main preference results use; the 1.3B and 6B models are the same procedure at smaller sizes. `parameters` is the paper's 175B, written as $1.75\times 10^{11}$ ([[ouyang2022training]], Section 1 and Figure 1; [[brown2020language]], Table 2.1). The 1.3B and 6B models are not entries of their own.
- The paper says that all of its models use the GPT-3 architecture and that they start from the GPT-3 pretrained models ([[ouyang2022training]], Section 1 and Section 3.5; Appendix C). The numbers of the 175B architecture are therefore read from the GPT-3 paper: `n_params` 175B, `n_layers` 96, `d_model` 12288, `n_heads` 96, `d_head` 128, and a context window of 2048 tokens ([[brown2020language]], Table 2.1 and Section 2.1). `ffn-width` is 49,152: the GPT-3 paper states that the feed-forward layer is four times the size of the bottleneck layer, and the 175B model's bottleneck width is 12,288 ([[brown2020language]], Section 2.1 and Table 2.1).
- The GPT-3 paper says that the layers use alternating dense and locally banded sparse attention, similar to the Sparse Transformer, so `layer-pattern` records that pattern and `token-mixer` names [[Multi-head attention]], the attention that both kinds of layer compute ([[brown2020language]], Section 2.1). The paper also says that the architecture inherits the pre-normalization of GPT-2, so `norm-placement` is `pre` ([[brown2020language]], Section 2.1).
- Neither the InstructGPT report nor the GPT-3 paper states a vocabulary size, a tied or untied embedding, the activation of the feed-forward blocks, the normalization layer itself, the positional encoding, the connection between blocks or the number of key and value heads; the InstructGPT report says the models use the same byte pair encodings as GPT-3, but neither paper gives the size of the vocabulary ([[ouyang2022training]], Appendix C; [[brown2020language]], Section 2.1). Those properties are left empty rather than filled from the GPT-2 paper or from memory.
- `training-tokens`, `optimizer`, `schedule` and `batch-size` describe the GPT-3 pretraining that the InstructGPT models start from: 300 billion tokens, Adam with $\beta_1 = 0.9$ and $\beta_2 = 0.95$, cosine decay to 10% of the learning rate, and a batch of 3.2M tokens for the 175B model ([[brown2020language]], Table 2.1 and Appendix B). `precision` is fp16 for the InstructGPT training, with fp32 master copies of the weights ([[ouyang2022training]], Appendix C). The report does not state the precision of the GPT-3 pretraining.
- `data` names the GPT-3 pretraining mixture, which the GPT-3 paper gives as filtered Common Crawl, WebText2, Books1, Books2 and English Wikipedia, trained for 300 billion tokens ([[brown2020language]], Table 2.2), and then the data of the fine-tuning: about 13k demonstrations for supervised fine-tuning, 33k prompts with labeler comparisons for the reward model, and 31k prompts without labels for PPO ([[ouyang2022training]], Section 3.2).
- `post-training` names [[Reinforcement learning from human feedback]] and [[Proximal policy optimization]]; the first step, supervised fine-tuning on the demonstrations, is part of the procedure but the catalogue has no entry of the families `rl-algorithm` or `loss` for it. The reward model is a 6B GPT-3 with its final unembedding layer replaced by a projection to a scalar, and the PPO value function is initialized from it ([[ouyang2022training]], Section 3.5 and Appendix C.2).
- `released` is the month of the paper's first version, 4 March 2022, which reports the models. The paper also says that the first InstructGPT model, trained by supervised learning, was deployed in beta in the API in early 2021 ([[ouyang2022training]], Appendix A.1), but it gives no month for that deployment and the paper's models are those of 2022.
- `open-weights` is `no`: the report publishes no weights and no configuration file, and names no licence, so `license` and `config` are left empty. `modalities` is text, the only modality the paper describes. `multi-token-prediction` is `no`: the GPT-3 base is an autoregressive next-token model and the paper describes no other prediction objective ([[brown2020language]], Abstract; [[ouyang2022training]], Section 3.1). `reasoning-mode` and `distilled-from` are left empty, as no source describes a reasoning mode and the model is fine-tuned from GPT-3 rather than trained on its outputs.
- `variant-of` names the planned [[GPT-3]] entry: InstructGPT changes GPT-3 by fine-tuning its weights with human feedback and keeps its architecture.
