---
type: definition
kind: object
family: trained-model
summary: "Meta's dense 405-billion-parameter language model of July 2024, pretrained on 15.6T tokens with a 128K-token context and post-trained with rejection sampling, supervised finetuning and direct preference optimization."
axis: architecture
source: "[[grattafiori2024llama]]"
locator: "Section 3.2, Table 3"
# Release
developer: Meta
released: "2024-07-23"
open-weights: true
license: Llama 3.1 Community License
modalities: [text]
config:
# Size
parameters: 4.05e11
active-parameters:
layers: 126
width: 16384
ffn-width: 53248
head-dimension:
attention-heads: 128
key-value-heads: 8
vocabulary: 128000
context-length: 131072
tied-embeddings:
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
normalization:
norm-placement:
connection:
# Pretraining
training-tokens: 1.56e13
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "4M to 16M tokens"
precision:
multi-token-prediction:
data: "Web, code, math and multilingual data with knowledge until the end of 2023; the mix is roughly 50% general knowledge, 25% mathematical and reasoning, 17% code and 8% multilingual tokens"
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**Llama 3.1 405B** is Meta's dense Transformer language model of July 2024, trained to predict the next token of a text sequence and the flagship of the Llama 3 Herd: 405 billion parameters in 126 blocks of width 16,384, pretrained on 15.6T tokens of text and made for contexts of up to 131,072 tokens, a stage of continued pre-training that extended it from the 8K context window it was pretrained with in six increments. Every block holds [[Grouped-query attention]] with 128 attention heads and 8 key and value heads, and a feed-forward block of width 53,248 under a [[SwiGLU]] activation; positions are encoded by [[RoPE]] at base frequency 500,000, and the tokenizer has 128,000 tokens, 100,000 from tiktoken and 28,000 added for non-English languages. It was pretrained with [[AdamW]] — peak learning rate 8e-5, a linear warmup of 8,000 steps and a [[Cosine decay|cosine decay]] to 8e-7 over 1,200,000 steps — with the batch size raised from 4M to 8M to 16M tokens, and its post-training applies [[Direct preference optimization]] in six rounds, each preceded by supervised finetuning on rejection-sampled and synthetic data.

> [!notation]
> - $\beta$ — the hyper-parameter of the [[Direct preference optimization]] of this model, 0.1; the report sets it in Section 4.1.4.

```quote
Llama 3 uses a standard, dense Transformer architecture (Vaswani et al., 2017). [...] We use grouped query attention (GQA; Ainslie et al. (2023)) with 8 key-value heads [...] We increase the RoPE base frequency hyperparameter to 500,000. This enables us to better support longer contexts; Xiong et al. (2023) showed this value to be effective for context lengths up to 32,768. [...] Llama 3 405B uses an architecture with 126 layers, a token representation dimension of 16,384, and 128 attention heads
```

## Remarks

- The report describes the architecture of the Llama 3 herd and says that every result in it is for the Llama 3.1 models, which the report calls Llama 3 for brevity; the entry therefore reads the architecture, the pretraining and the post-training from the report. Table 1 of the report dates Llama 3.1 405B and its Instruct version to July 2024, and the model card of the released weights gives the release date as July 23, 2024 and the licence as the Llama 3.1 Community License.
- The model is dense: every one of its parameters acts on every token, and the report chose the dense architecture over a mixture-of-experts one to maximize training stability. The entry leaves `active-parameters` to the 405 billion of `parameters` rather than repeat it, and leaves the expert properties empty.
- The report gives no head dimension anywhere, so `head-dimension` is left empty; Table 3 names 128 attention heads and 8 key-value heads without a per-head dimension.
- The configuration file of the released weights is gated: Hugging Face serves `config.json` only to an account that Meta has accepted the licence for, so the numbers come from the report and the model card. The report gives 405B trainable parameters; the page of the release counts 406B parameters in BF16 safetensors; the entry gives the report's figure.
- The report's Section 3.2 names no normalization of any kind and says nothing about where a normalization stands relative to each block, nor whether the input embedding and the output layer share their weights; the entry leaves `normalization`, `norm-placement`, `connection` and `tied-embeddings` empty. This is the entry's reading of what the report omits, not a claim the report makes.
- The report measures the achieved throughput as a BF16 model FLOPs utilization of 38-43% and states FP32 for gradient accumulation and for the reduce-scatter of gradients; the entry reads neither as a statement of the training precision, and leaves `precision` empty.
- The learning rate follows a [[Linear warmup|linear warmup]] of 8,000 steps and then a cosine decay over the remaining 1,200,000 steps; the schedule property names the cosine decay, the shape of the run as a whole. The batch size is raised from 4M to 8M tokens after 252M tokens and to 16M after 2.87T; the annealing stage of the final 40M tokens anneals the learning rate linearly to 0.
- The post-training runs six rounds, each of rejection sampling with a reward model, supervised finetuning and direct preference optimization, with the DPO variants of formatting-token masking, an NLL regularization term and $\beta = 0.1$. The report explored on-policy algorithms such as PPO and set them aside, finding that DPO required less compute for large-scale models and performed better, especially on instruction-following benchmarks. The model card of the weights says of the tuned versions that they use supervised fine-tuning and reinforcement learning with human feedback.
- The fine-tuning data of the released weights, per its model card, include over 25M synthetically generated examples; the pretraining data have a cutoff of December 2023.
- The report gives no statement about reasoning before an answer, so `reasoning-mode` is left empty.