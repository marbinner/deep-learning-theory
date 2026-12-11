---
type: definition
kind: object
family: trained-model
summary: "Tencent's open-source mixture-of-experts language model of November 2024, with 389 billion parameters of which 52 billion act on one token, trained on 7T tokens and released with open weights."
axis: architecture
source: "[[sun2024hunyuanlarge]]"
locator: "Sections 1, 2.1.2, 2.2.1–2.2.4, Table 1"
# Release
developer: Tencent
released: "2024-11"
open-weights: true
license: Tencent Hunyuan Community License Agreement
modalities: text
config: https://huggingface.co/tencent/Tencent-Hunyuan-Large/raw/main/Hunyuan-A52B-Pretrain/config.json
# Size
parameters: 3.89e11
active-parameters: 5.2e10
layers: 64
width: 6400
ffn-width: 18304
attention-heads: 80
key-value-heads: 8
vocabulary: 128512
context-length: 262144
tied-embeddings: true
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 16
active-experts: 1
shared-experts: 1
# Residual stream
normalization: "[[RMSNorm]]"
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 7.0e12
optimizer: "[[AdamW]]"
data: Chinese and English natural text and a large synthetic corpus of about 1.5T tokens generated from seeds such as web pages, question-answering data, code repositories and books
# Post-training
post-training: "[[Direct preference optimization]]"
review: draft
---

**Hunyuan-Large** (Hunyuan-MoE-A52B) is Tencent's open-source mixture-of-experts language model of November 2024, the largest open-source Transformer-based MoE model in the industry at its release: a 64-block decoder Transformer of hidden width 6400 with 389 billion parameters in all and 52 billion that act on one token. Its attention is grouped-query attention with 80 query heads and 8 key and value heads, with the key and value cache of every second layer shared (cross-layer attention), and it reads positions with rotary embeddings whose base frequency is scaled to 1 billion in the long-context stage, over a context of up to 256K tokens (262,144 in the released configuration). Its feed-forward blocks are mixture-of-experts layers: each holds one shared expert that every token uses and 16 specialized experts of which the top-scoring one is chosen per token, with the [[SwiGLU]] activation; the released configuration gives the feed-forward width as 18,304 and enables queries-and-keys normalization and [[RMSNorm]], and the blocks sit on a [[Residual connection]]. It was pretrained with the [[AdamW]] optimizer on 7T tokens, of which nearly 1.5T are high-quality synthetic data, and post-trained with supervised fine-tuning and [[Direct preference optimization]]; the weights are released under the Tencent Hunyuan Community License.

```quote
In this paper, we introduce Hunyuan-Large, which is currently the largest open-source Transformer-based mixture of experts model, with a total of 389 billion parameters and 52 billion activation parameters, capable of handling up to 256K tokens. [...] In Hunyuan-Large, we carefully consider both aspects and employ a vocabulary consisting of 128K tokens. [...] Hunyuan-Large consists of both shared and specialized experts. We use Rotary Position Embedding (RoPE) for position learning (Su et al., 2024) and SwiGLU for activation (Shazeer, 2020). [...] In Hunyuan-Large, we set $8$ groups of KV heads for GQA, and share KV cache every $2$ layers [...] Hunyuan-Large sets 1 expert as the shared expert to capture the common knowledge required by all tokens. Besides, 16 specialized experts are allocated to dynamically learn domain-specific knowledge, activating the top-$1$ scoring specialized expert for each token. [...] We adopt AdamW (Loshchilov & Hutter, 2019) as our optimizer. [...] In total, Hunyuan-Large is pre-trained on 7T tokens, which contains nearly 1.5T tokens of high-quality and diverse synthetic data.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, `Hunyuan-A52B-Pretrain/config.json` in the repository `tencent/Tencent-Hunyuan-Large`: the depth, the hidden width, the feed-forward width, the query and key-value heads, the tied embeddings and the context of 262,144 tokens (`max_position_embeddings`) come from it. They agree with Table 1 of the report on the layers, the heads, the shared and specialized experts, the activated expert and the hidden size; on the vocabulary the report gives 128K, which is 100K tiktoken tokens plus 28K for Chinese and is rounded, while the configuration gives the tokenizer's 128,512 tokens, and it gives the tied input and output embeddings, which Table 1 does not list. The report says "up to 256K tokens", which is 262,144.
- The configuration's `intermediate_size` of 18,304 is the width of the feed-forward blocks and of one expert; the report's Table 1 gives no such number. The configuration does not give a head dimension; the width 6,400 over 80 query heads gives 80.
- The routing is a mixed strategy with no entry of its own: a shared expert used by every token, top-1 routing over the 16 specialized experts, and a recycle routing that randomly reassigns tokens discarded from overloaded experts to specialized experts below capacity. The report also gives the specialized experts a learning rate scaled down by the ratio of the optimal learning rates at batch size $B$ and at $B/n$, $n = 16$, of equation (1), about 0.31 in their setting; the report writes this ratio in its own symbols.
- The residual stream: the report names no normalization layer; the configuration sets `rms_norm_eps`, so the normalization is [[RMSNorm]]. The configuration enables queries-and-keys normalization (`use_qk_norm`).
- The post-training of the released instruct model is supervised fine-tuning on more than one million instruction-response pairs for 3 epochs, then [[Direct preference optimization]] in a single stage mixing offline and online data, with an added term of the supervised loss on the chosen response and an exponential moving average of the weights.
- Left empty, because no source states them: the head dimension; the alternation of token mixers over the layers (every layer attends); where the normalization stands relative to each block; how many of the first layers have a dense feed-forward block; the learning-rate schedule beyond its three phases of warmup, long decay and a short annealing of the last 5% of the tokens to one-tenth of the peak, for which no entry of the family `schedule` matches; the pretraining batch size and precision; whether it predicts more than the next token. The token mixer of the report is grouped-query attention with cross-layer attention on top, GQA+CLA; no entry of the family `token-mixer` holds the cross-layer sharing, so `token-mixer` names [[Grouped-query attention]] and the sharing is described here.
- The licence: the model card gives `license: other` and `license_name: tencent-license`, linking to the LICENSE.txt file of the repository, whose text is the "TENCENT HUNYUAN COMMUNITY LICENSE AGREEMENT", dated November 5, 2024, for the territory of the whole world excluding the European Union; the name in `license` is the agreement's own title.
- The context of the released instruct model is 128K tokens (`max_position_embeddings` of `Hunyuan-A52B-Instruct/config.json`), its vocabulary 129,024; the numbers above are those of the pretrained model.
- The name "Hunyuan-MoE-A52B" and the phrase "the largest open-source Transformer-based MoE model in the industry" come from the model card of `tencent/Tencent-Hunyuan-Large`; the release date of November 2024 comes from the licence text and the news item of the GitHub README of the same repository ("2024.11.5 We have open-sourced Hunyuan-A52B-Pretrain, ..."), not from the model card or the report; the report says only that the model is "currently the largest open-source Transformer-based mixture of experts model". The report dates itself 4 November 2024 on arXiv, and the licence text gives the release date as November 5, 2024.
