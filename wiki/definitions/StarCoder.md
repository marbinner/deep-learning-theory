---
type: definition
kind: object
family: trained-model
summary: "BigCode's 15.5-billion-parameter code model of May 2023, trained on one trillion tokens of The Stack and fine-tuned on Python."
axis: architecture
source: "[[li2023starcoder]]"
locator: "Section 1; Section 5.3; Section 5.4 and Table 11; Section 5.5; Section 5.6"
# Release
developer: BigCode
released: "2023-05"
open-weights: yes
license: bigcode-openrail-m
modalities: text
config: https://huggingface.co/bigcode/starcoder/raw/main/config.json
# Size
parameters: 15819446272
active-parameters:
layers: 40
width: 6144
ffn-width: 24576
head-dimension:
attention-heads: 48
key-value-heads: 1
vocabulary: 49152
context-length: 8192
tied-embeddings:
# Attention
token-mixer: "[[Multi-query attention]]"
layer-pattern: Multi-query attention in all 40 layers
positional-encoding: "[[Learned absolute position embeddings]]"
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
training-tokens: 1e12
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "4M tokens"
precision: bf16
multi-token-prediction:
data: "One trillion tokens from The Stack v1.2: permissively licensed source code in 80+ programming languages, GitHub issues, Git commits and Jupyter notebooks, with opt-out requests removed; roughly 20% of the training tokens are natural-language text (7% GitHub issues, 10% Markdown, 2% Jupyter notebooks, 4% HTML)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**StarCoder** is BigCode's 15.5-billion-parameter decoder-only code model, released with open weights under the bigcode-openrail-m licence. Its 40 blocks have a hidden size of 6144 and use [[Multi-query attention]] with 48 query heads sharing one key and one value head, a feed-forward block of width 24576, and [[Learned absolute position embeddings]] over a 49,152-token byte-level byte-pair encoding; training data took Fill-in-the-Middle transformations, and the context length is 8192 tokens. It was pretrained on one trillion tokens of The Stack v1.2 with the [[Adam]] optimizer and [[Cosine decay]] of the learning rate at a batch size of 4M tokens, then fine-tuned on 35B Python tokens, about 2 epochs, to produce the released model; the Python variant is called StarCoder and the pretrained base StarCoderBase.

```quote
In this paper, we describe StarCoder and StarCoderBase, open-access code LLMs developed and released by the BigCode community [...] We trained StarCoderBase on 1 trillion tokens sourced from 80+ programming languages, GitHub issues, Git commits, and Jupyter notebooks. We fine-tuned StarCoderBase on another 35B Python tokens, leading to the StarCoder model. Both StarCoder models come with a novel combination of architectural features, such as an 8K token context length (Dao et al., 2022), infilling capabilities through Fill-in-the-Middle (Bavarian et al., 2022, FIM;), and fast large-batch inference through Multi-Query-Attention (Shazeer, 2019, MQA;).
```

## Remarks

- The `config` property holds the address of the configuration file of the released weights, `https://huggingface.co/bigcode/starcoder/raw/main/config.json`; the repository is gated, and the file answers 401 to a reader without an account, so the architectural numbers come from Table 11 of the report (Section 5.4) and from the tokenizer description (Section 5.3). The report gives the hidden size, the intermediate size, the maximum number of position embeddings, the number of attention heads, the number of hidden layers and the attention type; the vocabulary size of the tokenizer is given in Section 5.3.
- The report says the model was trained "with the same architecture as SantaCoder (Ben Allal et al., 2023)", and the published configuration of SantaCoder (`bigcode/gpt_bigcode-santacoder`) is a `gpt_bigcode` model with `multi_query: true`; the report's Table 11 marks the attention of both models as "Multi-query". Multi-query attention has one key and one value head per layer, so the entry records `key-value-heads: 1`.
- The report gives the parameter count only as the approximation "≈ 15.5B" (Table 11) and states no exact count; the entry records 15,819,446,272, which is the total number of stored parameters the F32 safetensors metadata of the released weights reports, the same source used for the SmolLM entries, and not a number the paper states.
- The `released` date is the month of the arXiv submission, 2023-05; the Hugging Face repository of the weights was created on 2023-04-24, before the submission.
- The report does not state the activation function, the normalization, the residual connections, the head dimension, whether the input and output embeddings are tied, or the QK normalization, so `activation`, `normalization`, `connection`, `head-dimension`, `tied-embeddings` and `qk-norm` are left empty; the library default of `gelu_pytorch_tanh` in the `gpt_bigcode` configuration is a default of the library and not a statement about the model. The `layer-pattern` is filled: the report says the model was trained "with the same architecture as SantaCoder" (a decoder-only Transformer with Multi-Query-Attention, Section 5.4), whose configuration is `gpt_bigcode` with `multi_query: true`, and Table 11 marks the attention of both models as "Multi-query", so multi-query attention is used uniformly in all 40 layers with no alternation.
- The `post-training` property links to entries of the families `rl-algorithm` or `loss`, and the Python fine-tuning of StarCoder is neither, so `post-training` is left empty and the fine-tuning is described in the body: the report says StarCoder "is the fine-tuned version of StarCoderBase, trained on another 35B Python tokens (roughly 2 epochs)", for 8,500 steps at a learning rate of $5\times 10^{-5}$ decayed to $5\times 10^{-6}$ after 1,000 iterations of linear warmup (Section 5.5).
- The `precision` property is bf16: Section 5.6 says that the training ran in BF16 with the gradient reduction step in FP32. The `data` property describes The Stack v1.2 and its natural-language share (Section 3 and Section 7); the `training-tokens` number is the one trillion of Section 5.5.