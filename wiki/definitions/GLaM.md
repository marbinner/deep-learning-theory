---
type: definition
kind: object
family: trained-model
summary: "Google's generalist mixture-of-experts language model of December 2021: the largest has 1.2 trillion parameters with 96.6 billion active per token, 64 experts of which 2 act on a token, and its weights were never released."
axis: architecture
source: "[[du2022glam]]"
locator: "Abstract; Sections 3-5.2; Table 3; Table 4"
# Release
developer: Google
released: "2021-12-09"
open-weights: no
license:
modalities: text
config:
# Size
parameters: 1.2e12
active-parameters: 96.6e9
layers: 64
width: 8192
ffn-width: 32768
head-dimension: 128
attention-heads: 128
key-value-heads:
vocabulary: 256000
context-length: 1024
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding:
qk-norm:
# Feed-forward
activation: "[[GeGLU]]"
experts: 64
active-experts: 2
shared-experts: 0
routing: "[[Sparsely-gated mixture of experts]]"
dense-layers: 0
# Residual stream
normalization:
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 6e11
optimizer: "[[Adafactor]]"
schedule: "[[Inverse square root schedule]]"
batch-size: "up to 1 million tokens per batch, packed at a maximum sequence length of 1,024 tokens"
precision: [fp32, bf16]
multi-token-prediction: no
data: "1.6T tokens of a filtered web corpus (143B, weight 0.42), Wikipedia (3B, 0.06), public social-media conversations (174B, 0.28), forums (247B, 0.02), books (390B, 0.20) and news (650B, 0.02), the weights of Table 3."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**GLaM** (Generalist Language Model) is the family of sparsely activated mixture-of-experts language models that Google trained and reported in [[du2022glam]], decoder-only like GPT-3 and evaluated on the same 29 NLP benchmarks by zero-, one- and few-shot prompting rather than by fine-tuning. The largest of them, GLaM (64B/64E), holds 1.2 trillion parameters in all and activates 96.6 billion of them, 8% of the total, on every token: in the [[Mixture of experts layer|mixture-of-experts]] block that takes the place of the feed-forward network of every other layer, a gating network scores 64 experts and keeps the two highest, and the block returns the weighted combination of their outputs, so that the block holds 64 feed-forward networks where a dense block holds one ([[Sparsely-gated mixture of experts|top-2 routing]], [[shazeer2020glu|GeGLU]] in the layers that stay dense). Its blocks are [[Multi-head attention]] with 128 heads whose hidden dimension Table 4 gives as `d_head` 128 over a width of 8,192, two numbers of that table that do not agree, as the entry's Remarks say; the positional embedding of the standard transformer is replaced by a per-layer relative positional bias, the feed-forward width is 32,768, the tokenizer is a SentencePiece model of 256,000 subword types and the longest sequence it is made for is 1,024 tokens. It was pretrained on a filtered 1.6 trillion tokens — filtered web pages, Wikipedia, public social-media conversations, forums, books and news — with [[Adafactor]] at a learning rate of 0.01 for the first 10K steps and then an [[Inverse square root schedule|inverse square root]] decay, with float32 weights and bfloat16 activations on 1,024 Cloud TPU-v4 chips, and with an auxiliary load-balancing loss of weight 0.01 that keeps the tokens spread over the experts. Google announced the model on 9 December 2021 and published no weights: the paper gives no licence and no checkpoint, no repository of Google's holds it, and the entry describes a closed model.

```quote
We present a family of generalist language models called GLaM, that strike a balance between dense and conditional computation. The largest version of GLaM has 1.2T parameters in total with 64 experts per MoE layer (Shazeer et al., 2017; Lepikhin et al., 2021; Fedus et al., 2021) where each token in the input batch only activates a subnetwork of 96.6B (8% of 1.2T) parameters. [...] We also make additional modifications to the original Transformer architecture. We replace the standard positional embedding with per-layer relative positional bias from Dai et al. (2019). In the non-MoE Transformer feed-forward sub-layers, we replace the first linear projection and the activation function with the Gated Linear Unit (Dauphin et al., 2017; Shazeer, 2020), which computes the component-wise product of two linear transformation of the input, followed by a Gaussian Error Linear Unit (Hendrycks & Gimpel, 2016) activation function.
```

## Remarks

- The entry is the largest member of the family, GLaM (64B/64E), whose row of Table 4 gives 1.2T parameters in all, 96.6B activated per token, `L` 64 layers, `M` 8,192 for the model and embedding dimension, `H` 32,768 for the hidden dimension of the feed-forward network, 128 attention heads, `d_head` 128 and `E` 64 experts; Section 1 repeats the two parameter counts and calls 96.6B 8% of 1.2T. The paper's notation writes the source's own symbols as code here: `M` for the width and `H` for the feed-forward width. The family runs from a 130M dense model to this one, eleven rows in the table and up to 256 experts per layer, and Section 5.1 also includes the dense models of comparable activated parameters per token as references (Table 4, Section 5.1).
- `parameters` and `active-parameters` are the paper's rounded 1.2T and 96.6B; the paper never counts the parameters exactly.
- `dense-layers` is 0 in the sense the catalogue uses it — no dense feed-forward block stands at the head of the model, as the first three layers of [[DeepSeek-V3]] are — but the mixture-of-experts layer is not in every block: the paper replaces the feed-forward component of *every other* transformer layer, as GShard does, so half of the 64 blocks keep a dense feed-forward block. The [announcement of the model](https://research.google/blog/more-efficient-in-context-learning-with-glam/) says the same in numbers: "1.2T total parameters across 64 experts per MoE layer with 32 MoE layers in total". The catalogue has no property for blocks that alternate between a dense feed-forward block and a mixture of experts, and `layer-pattern` describes the token mixers, not the feed-forward blocks, so both are left empty and this remark carries the interleaving.
- `routing` names [[Sparsely-gated mixture of experts]]: the paper says that its experts follow Shazeer et al. (2017) and Fedus et al. (2021) and that its layer follows the GShard MoE transformer, that its gating network is a softmax over the experts of which the two highest scores are kept for each token, and that an auxiliary loss with coefficient 0.01 encourages the load to be even (Section 4, Section 5.2). It gives no formula for the router's scores, so nothing here is claimed about noise on them; `shared-experts` is 0, as the paper names no expert that acts on every token.
- `positional-encoding` is left empty. The paper says only that it replaces the standard positional embedding with "per-layer relative positional bias from Dai et al. (2019)", the Transformer-XL relative position scheme, and it does not describe the scheme, say whether its parameters are learned, or say where in the attention it enters. The entries of the family that the wiki has are narrower than that citation: [[Relative position representations]] adds learned vectors to the key and to the value of each pair inside one head, and the [[T5 relative position bias]] adds one learned scalar per bucket of the offset. No entry of the family matches the scheme the paper cites, so the property is left empty.
- `training-tokens` carries 600 billion, which the paper gives as the length of the complete run: "The complete GLaM training using 600B tokens consumes only 456 MWh" (Appendix F), and Section 6.4 gives the same figure, "the GLaM (64B/64E) training after 600B tokens consumes 456 MWh, about 1/3 of the energy cost of 1287 MWh used by GPT-3". The paper gives a third number for the same run, "the difference in performance becomes larger when training up to 630B" (Section 6.4, the x-axis of the learning curves of Figure 4), and 630B is the larger of the three; 600B is the figure the energy of the complete training is measured at, so the entry carries it. The same section reports an earlier point of the run, at 280B tokens on 1,024 TPU-v4 chips for 574 hours. The 1.6 trillion of Section 3 is the size of the corpus, not the number of tokens processed.
- `batch-size` is the paper's "pack each input example to have up to 1 million tokens per batch" at a maximum sequence length of 1,024 tokens (Section 5.2); it is a maximum and the paper gives no distribution of the number of sequences it holds.
- `precision` lists float32 for the model weights and bfloat16 for the activations, as Section 5.2 states; the paper says nothing of the precision of the optimizer state.
- `multi-token-prediction` is `no`, and this rests on the paper's silence about it as much as on what it says. The loss it names is the standard one: "On top of the standard cross-entropy loss, we add the MoE auxiliary loss as described in GShard (Lepikhin et al., 2021) with a $0.01$ coefficient to encourage expert load balancing" (Section 5.2), and nothing else is added to it. GLaM is a decoder-only model of the GPT-3 line, trained on 1,024-token sequences and read one token at a time; the paper never says that it trains to predict more than the next token, so the property is `no` rather than empty.
- `vocabulary` is 256,000, the SentencePiece vocabulary of "size 256K" that Section 5.2 names; the paper gives no more precise count. `context-length` is the maximum sequence length of 1,024 tokens of the same section.
- `activation` is [[GeGLU]]: the paper says that in the feed-forward sub-layers that stay dense it replaces the first linear projection and the activation by a gated linear unit, the component-wise product of two linear maps of the input, followed by a Gaussian error linear unit (Section 4), which is the [[GeGLU]] of [[shazeer2020glu]]. The paper does not say whether the 64 experts use the same gated unit, so nothing is claimed of the experts' own activation.
- `token-mixer` is [[Multi-head attention]]: the paper gives one head count for every layer and says nothing of grouped or multi-query attention, so every head has its own key and value head; `key-value-heads` is left empty because the paper states no separate count. The width and the head count would give a head dimension of $8{,}192/128 = 64$, which disagrees with the `d_head` of 128 in Table 4; the entry carries the table's 128, the number the source states, and does not resolve the difference.
- `released` is 9 December 2021, the date of the [Google Research blog post](https://research.google/blog/more-efficient-in-context-learning-with-glam/) "More Efficient In-Context Learning with GLaM", by Andrew M. Dai and Nan Du, which announced the model. The paper itself is dated 13 December 2021 on arXiv and was published at ICML 2022.
- `open-weights` is `no`, and this is the entry's one property that no source states. The paper never says that it releases the model, gives no licence, no configuration file and no address for the weights, and no repository of Google's holds it: the model search of Hugging Face returns nothing for `GLaM` under the author `google`, for `GLaM-1T` and for the generalist language model — an unqualified search for `GLaM` returns other people's models of that name, such as a 2023 GPT-Neo text generator under `FinchResearch`, and none of Google's — and `https://huggingface.co/google/GLaM-1T-JAX` and `https://huggingface.co/google/GLaM` do not resolve to a model page, the hub answering both with HTTP 401, as it answers a name that does not exist, while `https://huggingface.co/google/ul2` answers with a model card. `license` and `config` are therefore left empty, and no architectural number is read from a configuration.
- The paper names no post-training stage: the model is evaluated as pretrained, by zero-, one- and few-shot prompting (Section 5.3), and the fine-tuned models it compares against are other people's. `post-training`, `reasoning-mode` and `distilled-from` are left empty. It says nothing of the normalization, of where it stands relative to a block or of the form of the residual connection beyond the transformer it modifies, so `normalization`, `norm-placement`, `qk-norm`, `tied-embeddings` and `key-value-heads` are left empty, and `connection` names the [[Residual connection]] of the transformer it builds on.
- The data are the six sources and the mixture weights of Table 3 of the paper; the filtered web corpus is the 143 billion tokens that a text-quality classifier trained on curated text selects, sampled by a Pareto distribution over the quality scores, against the around 7 trillion of the unfiltered web pages that the paper replaces it with in its ablation (Section 3, Section 6.2). The conversations are the public-domain social-media data that Adiwardana et al. (2020) used.
- What the paper reports beyond the architecture is that GLaM (64B/64E) reaches 75.0 on TriviaQA one-shot in the open-domain wiki split on the test set, against 71.2 for GPT-3 at 64 shots, and 71.7% on the full WinoGender data set against 64.2% for GPT-3 (Section 6.1, Table 5; Section 7.2), that its training takes 456 MWh for 600 billion tokens against the 1,287 MWh the paper attributes to GPT-3, and that inference costs 180 GFLOPs per token against GPT-3's 350 (Table 1, Section 6.4).
