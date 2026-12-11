---
type: definition
kind: object
family: trained-model
summary: "DeepSeek-AI's open-weight 7-billion-parameter mathematics language model of February 2024, on Hugging Face as deepseek-ai/deepseek-math-7b-base, trained on 500B tokens and post-trained with GRPO."
axis: architecture
source: "[[shao2024deepseekmath]]"
locator: "Abstract, Sections 2.3, 3 and 4; the configuration file of the released weights"
# Release
developer: DeepSeek-AI
released: "2024-02-05"
open-weights: true
license: DeepSeek License Agreement
modalities: text
config: https://huggingface.co/deepseek-ai/deepseek-math-7b-base/raw/main/config.json
# Size
parameters: 7e9
active-parameters:
layers: 30
width: 4096
ffn-width: 11008
head-dimension:
attention-heads: 32
key-value-heads: 32
vocabulary: 102400
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 5e11
optimizer: "[[AdamW]]"
schedule: "[[Step decay]]"
batch-size: 10M tokens
precision:
multi-token-prediction:
data: "The DeepSeekMath Corpus, 120B tokens of mathematical web pages filtered from Common Crawl, together with AlgebraicStack, arXiv, GitHub code and natural-language data: 56% DeepSeekMath Corpus, 4% AlgebraicStack, 10% arXiv, 20% GitHub code and 10% natural language from Common Crawl in English and Chinese."
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**DeepSeekMath 7B** is DeepSeek-AI's open-weight mathematics language model of February 2024, a dense Transformer of 30 blocks and 7 billion parameters, initialized from DeepSeek-Coder-Base-v1.5 7B and trained for 500 billion tokens, of which 56% are from the DeepSeekMath Corpus, 120 billion tokens of mathematical web pages filtered from Common Crawl. Its blocks have a width of 4096, [[Multi-head attention]] with 32 query heads and 32 key and value heads, a gated feed-forward block of width 11,008 that uses [[SiLU]], [[RMSNorm]] before each sub-block and [[RoPE|rotary position embeddings]], and its input and output embeddings are untied over a vocabulary of 102,400 tokens. The base model was instruction-tuned on a mathematical instruction dataset of 776,000 examples into DeepSeekMath-Instruct 7B, and then trained by reinforcement learning with [[Group relative policy optimization|GRPO]], the algorithm the report introduces, which replaces the learned value function of PPO with the mean reward of a group of outputs sampled for the same question; the resulting DeepSeekMath-RL 7B reaches 88.2% on GSM8K and 51.7% on MATH with chain-of-thought prompting.

```quote
In this paper, we introduce DeepSeekMath 7B, which continues pre-training DeepSeek-Coder-Base-v1.5 7B with 120B math-related tokens sourced from Common Crawl, together with natural language and code data. [...] Our model is initialized with DeepSeek-Coder-Base-v1.5 7B (Guo et al., 2024) and trained for 500B tokens. The distribution of the data is as follows: 56% is from the DeepSeekMath Corpus, 4% from AlgebraicStack, 10% from arXiv, 20% is Github code, and the remaining 10% is natural language data from Common Crawl in both English and Chinese.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It gives 30 layers, a hidden size of 4096, an intermediate size of 11,008, 32 attention heads and 32 key and value heads, a vocabulary of 102,400 tokens, a maximum of 4096 positions, untied input and output embeddings, `hidden_act: silu`, `rms_norm_eps: 1e-06` and `rope_theta: 10000.0`. The report gives no number of layers, widths or attention heads, and only a rounded 100K vocabulary; its Section 2.3 gives the initialization, the 500B tokens, the data distribution, the learning rate and the batch size, and adopts the 4K context length of Section 2.2.1, which the released configuration's 4096 positions match.
- The configuration is identical to that of DeepSeek-Coder-Base-v1.5 7B, the checkpoint the report says the model is initialized from. The three released checkpoints, `deepseek-ai/deepseek-math-7b-base`, `deepseek-ai/deepseek-math-7b-instruct` and `deepseek-ai/deepseek-math-7b-rl`, share this architecture; the entry's numbers are those of the base checkpoint's configuration.
- `head-dimension` is empty because no source states it. The configuration has no key for it, and its width of 4096 over 32 query heads is 128; the entry does not fill in a value that the source does not give.
- The weight index names `input_layernorm` and `post_attention_layernorm` in every block, one before each sub-block, and `gate_proj`, `up_proj` and `down_proj` in each feed-forward block, so the entry names pre-norm [[RMSNorm]], a [[Residual connection]] and a gated feed-forward block. It names the activation that the configuration gives, the [[SiLU]] on the gate, and not a gated unit of its own. The index names no normalization of queries or keys, and no source states one, so `qk-norm` is empty.
- `precision` is empty: the report does not state the number format of training, and the configuration's `torch_dtype` of `bfloat16` is the format of the released weights, not of training. `multi-token-prediction` is empty for the same reason: the report describes no such objective.
- The report's pretraining uses [[AdamW]] with a first-moment decay of 0.9, a second-moment decay of 0.95 and a weight decay of 0.1, a multi-step schedule with 2,000 warmup steps, a fall to 31.6% of the peak at 80% of training and to 10% at 90%, a maximum learning rate of `4.2e-4` and a batch of 10M tokens. The entry names [[Step decay]] for the decay and does not name the warmup, which [[Step decay]] does not include; the numbers are in this remark because no property of the family takes them.
- The report's post-training is supervised instruction tuning on a mathematical instruction dataset of 776K examples in chain-of-thought, program-of-thought and tool-integrated formats, then reinforcement learning with GRPO on about 144K chain-of-thought questions from GSM8K and MATH, with 64 outputs sampled per question, a learning rate of `1e-6`, a KL coefficient of 0.04, a maximum length of 1024 and a training batch of 1024. The families that `post-training` takes have no entry for supervised fine-tuning, so only [[Group relative policy optimization]] is named. `reasoning-mode` is empty because the report describes chain-of-thought prompting, not a reasoning mode that can be switched on and off.
- `released` gives the day of the paper's first version and of the creation of the Hugging Face repository, both 5 February 2024. The model card says that use of the models is subject to the Model License and that DeepSeekMath supports commercial use; the repository's `LICENSE-MODEL` is the DeepSeek License Agreement, version 1.0 of 23 October 2023.
- `parameters` is the 7 billion that the paper's name and text give; the report does not state an exact count, and the configuration does not state one either.
- The entry leaves `distilled-from` empty: the base model is initialized from a checkpoint of DeepSeek-Coder-Base-v1.5 7B, which is initialization and not training on that model's outputs.
