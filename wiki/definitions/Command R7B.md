---
type: definition
kind: object
family: trained-model
summary: "Cohere's open-weights 7-billion-parameter language model of December 2024, a decoder-only transformer that interleaves sliding-window and full attention 3:1, trained for retrieval-augmented generation and tool use in 23 languages."
axis: architecture
source: "[[c4ai-command-r7b-12-2024 model card]]"
locator: "Model Summary; Model Details; Terms of Use; the configuration of the released weights; the `transformers` implementation of the Cohere2 architecture"
# Release
developer: "Cohere and Cohere Labs"
released: "2024-12-11"
open-weights: yes
license: "CC-BY-NC 4.0 with an acceptable use addendum"
modalities: [text]
config: https://huggingface.co/CohereLabs/c4ai-command-r7b-12-2024/raw/main/config.json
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
context-length: 131072
tied-embeddings: yes
# Attention
token-mixer: ["[[Sliding-window attention]]", "[[Grouped-query attention]]"]
layer-pattern: "3 sliding-window : 1 full"
positional-encoding: ["[[RoPE]]", "[[NoPE]]"]
qk-norm: no
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Parallel attention and feed-forward]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "The model has been trained on 23 languages: English, French, Spanish, Italian, German, Portuguese, Japanese, Korean, Arabic, Chinese, Russian, Polish, Turkish, Vietnamese, Dutch, Czech, Indonesian, Ukrainian, Romanian, Greek, Hindi, Hebrew, and Persian (Model Details)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Command R7B** is Cohere's open-weights 7-billion-parameter decoder-only transformer language model of December 2024, a research release optimised for reasoning, summarisation, question answering and code, with retrieval-augmented generation and tool use over 23 languages. Its released weights hold 8,028,033,024 parameters in 32 blocks of width 4096: the blocks alternate [[Sliding-window attention]] and full attention in a 3:1 ratio, three sliding-window layers to one full-attention layer, each carrying [[Grouped-query attention]] with 32 query heads and 8 key and value heads of dimension 128; every sliding-window layer carries [[RoPE]] positional embeddings and every full-attention layer carries none ([[NoPE]]). Each block applies its attention and a feed-forward block of width 14336 with the [[SwiGLU]] gate to the same input normalised by [[Layer normalization (definition)]], and adds both outputs to it with a [[Parallel attention and feed-forward]] connection; the input and output embeddings are shared over a vocabulary of 256,000 tokens, and the context extends to 131,072 tokens, which the model card gives as 128K. The model is developed by Cohere and Cohere Labs and released under a CC-BY-NC licence with an acceptable use addendum. After pre-training it is aligned by supervised fine-tuning and preference training, and it is trained for the final step of retrieval-augmented generation and for conversational tool use. The technical report of Command A names Command R7B as a model that shares capability and architectural similarities to Command A, with the weights of both released for research purposes ([[cohere2025command]]).

```quote
Cohere Labs Command R7B is an open weights research release of a 7B billion parameter model with advanced capabilities optimized for a variety of use cases including reasoning, summarization, question answering, and code. [...] Model Architecture: This is an auto-regressive language model that uses an optimized transformer architecture. After pretraining, this model uses supervised fine-tuning (SFT) and preference training to align model behavior to human preferences for helpfulness and safety. The model features three layers with sliding window attention (window size 4096) and ROPE for efficient local context modeling and relative positional encoding. A fourth layer uses global attention without positional embeddings, enabling unrestricted token interactions across the entire sequence.
```

## Remarks

- The parameter count is the exact total of the released safetensors files, read from the Hugging Face API for `CohereLabs/c4ai-command-r7b-12-2024` (8,028,033,024 in BF16); the model card gives 7 billion parameters and the repository page displays 8B. The count agrees with the configuration: 256000 × 4096 embedding parameters, 32 blocks of four attention projections and three feed-forward projections of 4096 × 14336, and one normalization weight vector per block plus a final one. The repository is gated: its `config.json` and its weights need an accepted licence agreement, and `config` gives the official file, which could not be read. The architectural numbers come from public copies of the configuration made from the released weights — `Sica-Cold-Storage-1/c4ai-command-r7b-12-2024`, `estrogen/c4ai-command-r7b-12-2024` and `mlx-community/c4ai-command-r7b-12-2024-bf16`, whose configurations are identical and whose first names an internal Cohere checkpoint path as their source: 32 layers, a width of 4096, a feed-forward width of 14336, 32 attention heads, 8 key-value heads, `head_dim` 128, a vocabulary of 256000, `tie_word_embeddings` defaulting to true, `hidden_act` silu, `attention_bias` false, `layer_norm_eps` 1e-5, `sliding_window` 4096, `sliding_window_pattern` 4 and `rope_theta` 50000.
- The head dimension is 128, the configuration's `head_dim`; it agrees with the configuration's width of 4096 over its 32 query heads. The model card gives the context length as 128K; the configuration's `max_position_embeddings` is 8192, the position table of the released configuration rather than the context the model is made for, as with the sibling entries.
- The token mixer and the layer pattern are read from the model card and the configuration: the card names three sliding-window layers of window size 4096 and a fourth full-attention layer, and the configuration's `sliding_window_pattern` 4 makes the `transformers` implementation of the `cohere2` architecture mark every fourth layer full attention and the rest sliding, three local to one full. The card's "global attention without positional embeddings" is the [[NoPE]] of the full-attention layers, and the [[RoPE]] of the sliding-window layers has base 50000. The 8 key-value heads for 32 query heads are the [[Grouped-query attention]] of the released weights; the report names grouped-query attention for Command A (Section 2.3) and says Command R7B shares architectural similarities to Command A, but prints no head counts for either.
- The activation, the normalization, the pre-norm placement and the parallel connection are read from the configuration and from the `transformers` implementation of the `cohere2` architecture: the configuration sets `use_gated_activation` and `use_parallel_block` true and `hidden_act` silu, and the implementation multiplies the SiLU of a gate projection by an up projection before a down projection ([[SwiGLU]]), normalizes the input once with a mean-centred [[Layer normalization (definition)]] before both branches and adds their outputs to the input ([[Parallel attention and feed-forward]]). The implementation has no query-key normalization, so `qk-norm` is no.
- The model card names no post-training algorithm of the catalogue: it says that the model was aligned by supervised fine-tuning and preference training, and that retrieval-augmented generation and conversational tool use were trained in, but it names no algorithm, so `post-training` is empty.
- No source states the number of pre-training tokens, the optimizer, the schedule, the batch size, the training precision or the multi-token-prediction objective, so those properties are empty. The card lists the 23 languages the model was trained on, and `data` records them as the card states them. The technical report of Command A (arXiv 2504.00698) gives pre-training numbers for Command A only, not for Command R7B.
- The model is dense: every parameter acts on every token. The expert and routing properties are left empty because there is no mixture-of-experts layer, and `dense-layers` because no source counts dense layers in place of experts.
- The release date is the creation date of the Hugging Face repository, 11 December 2024, in the repository's record at `https://huggingface.co/api/models/CohereLabs/c4ai-command-r7b-12-2024`, which the card does not repeat; the card gives the licence, the text modalities and the 128K context. The technical report of Command A ([[cohere2025command]], arXiv 2504.00698) names Command R7B as sharing capability and architectural similarities to Command A and says the weights of both were released for research purposes; its Section 2.3 describes Command A's architecture, and prints no layer count, width or head counts for either model, which come from the card and the configuration of the released weights.
- The vocabulary: the configuration's `vocab_size` is 256000 and the parameter arithmetic confirms a 256000-row embedding, while the released tokenizer holds 255,000 base entries with 33 added special tokens at ids 255000–255032; `vocabulary` records the 256000 of the released weights, as the sibling entries do.