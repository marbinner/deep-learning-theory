---
type: definition
kind: object
family: trained-model
summary: "The Allen Institute for AI's open-weight mixture-of-experts language model of January 2025, with 6.9 billion parameters of which 1.3 billion act on one token."
axis: architecture
source: "[[muennighoff2024olmoe]]"
locator: "Section 2, Eq. (1); Appendix B, Table 10; Appendix I"
# Release
developer: "Allen Institute for AI"
released: "2025-01"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/allenai/OLMoE-1B-7B-0125/raw/main/config.json
# Size
parameters: 6.919161856e9
active-parameters: 1.3e9
layers: 16
width: 2048
ffn-width: 1024
head-dimension: 128
attention-heads: 16
key-value-heads: 16
vocabulary: 50304
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
positional-encoding: "[[RoPE]]"
qk-norm: true
uses: ["[[Scaled dot-product attention]]"]
# Feed-forward
activation: "[[SwiGLU]]"
experts: 64
active-experts: 8
shared-experts: 0
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 5.033e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "1,024 sequences of 4,096 tokens, about 4 M tokens"
precision: [bf16, fp32]
multi-token-prediction: false
data: "OLMoE-Mix: a quality-filtered subset of Common Crawl ([[DCLM-Baseline]]), StarCoder, OpenWebMath, Algebraic Stack and arXiv (StarCoder, Algebraic Stack and arXiv are used in both DCLM and Dolma 1.7), and peS2o and English Wikipedia and Wikibooks from Dolma 1.7, 4,060 billion GPT-NeoX tokens in all; the first 5,033 billion tokens of training draw on this mix, and the last 100 billion, the annealing, come from a curated mix drawn from the Dolmino dataset"
# Post-training
post-training: ["[[Direct preference optimization]]", "[[Reinforcement learning with verifiable rewards]]"]
reasoning-mode: none
distilled-from:
review: draft
---
**OLMoE-1B-7B** is a decoder-only mixture-of-experts language model of the Allen Institute for AI, released with open weights, whose 16 blocks have a width of 2048 and hold 6.9 billion parameters in all, of which 1.3 billion act on one token. Each block has [[Multi-head attention]] with 16 query heads of dimension 128 and one key and value head per query head, [[RoPE]] with base $10^4$ over a context of 4096 tokens, [[QK-norm]] on the queries and the keys, and in place of the feed-forward network a mixture of 64 fine-grained experts of width 1024 with the [[SwiGLU]] activation, of which a learned linear router sends each token to its 8 best-scoring experts and weights their outputs by their routing probabilities:
$$\text{MoE module}(x)=\sum_{i\in\text{Top-}k(G(x))}\operatorname{softmax}\left(G(x)\right)_{i}E_{i}(x),$$
where $G$ is the router, a learned linear layer from the input of the layer to one score per expert, $\text{Top-}k(G(x))$ the set of the $k = 8$ experts with the best scores for the token $x$, $\operatorname{softmax}(G(x))_i$ the routing probability of expert $i$, and $E_i$ the feed-forward network of expert $i$; no expert is shared and no block is dense. The blocks are wrapped in [[Residual connection]]s with [[RMSNorm]] before each of them, and the model was pretrained from scratch on 5,033 billion tokens of OLMoE-Mix with [[AdamW]], a warmup of 2,500 steps followed by a [[Cosine decay]] from a peak of $4 \times 10^{-4}$ to a minimum of $4 \times 10^{-5}$, and on 100 billion more tokens of the annealing mix with a linear decay of the learning rate to zero over those tokens. The January 2025 version of the entry point, OLMoE-1B-7B-0125, is adapted further by supervised fine-tuning, then by [[Direct preference optimization]] and by reinforcement learning against verifiable rewards, and it is the model of this entry.
```quote
OLMoE-1B-7B has 7 billion (B) parameters but uses only 1B per input token. We pretrain it on 5 trillion tokens and further adapt it to create OLMoE-1B-7B-Instruct. [...] In particular, we pretrain OLMoE-1B-7B for 5.1 trillion tokens with 6.9B total parameters, of which only 1.3B are activated for each input token.
```
> [!notation]
> - $\text{MoE module}(x)$ — the output of the mixture-of-experts module of one layer on the input $x$ of one token.
> - $G$ — the router of a mixture-of-experts layer: the learned linear layer that maps the input of the layer to one score per expert. The source writes it `r`.
> - $\operatorname{softmax}_i(G(x))$ — the routing probability of expert $i$ for the token $x$: the $i$-th entry of the softmax of the router scores over all experts, the softmax being taken over the experts.
> - $E_i$ — the feed-forward network of the $i$-th expert of a mixture-of-experts layer.
## Remarks
- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`, and they agree with Table 10 of Appendix B on the 16 layers, the width of 2048, the width of 1024 of one expert, the 16 attention heads, the vocabulary of 50304, the sequence length of 4096, the untied input and output embeddings, [[RMSNorm]], QK-norm, the rotary position embedding with base 10000 and the 64 experts of which 8 act on a token. The configuration gives the head dimension of 128, which the report does not state, as the width over the 16 query heads, and it gives one key and value head for every query head, so the attention is [[Multi-head attention]] and not grouped-query attention.
- The report's Figure 2 shows the [[RMSNorm]] before the attention and before the feed-forward (MoE) module, and Table 10 gives its type and epsilon; the configuration file gives `rms_norm_eps`.
- The report's Table 10 gives 6.9 billion parameters in all and 1.3 billion active, active parameters included with the vocabulary; the entry gives the exact count of the released weights, 6,919,161,856, which the model repository reports, and the report's rounded 1.3 billion as the active parameters. The name of the model, 1B-7B, is a rounded name.
- The training ran for 5,033 billion tokens on OLMoE-Mix and for 100 billion more on the annealing mix of Appendix I, so the entry gives 5.033 trillion as the pretraining tokens and the annealing in `data`. Section 2 says the whole run trains for 5.133 trillion tokens, the sum of the two, and the body counts only the first stage.
- Every one of the 16 blocks is a mixture-of-experts block: Table 10 sets the MoE layers to `Every`, and the released checkpoint holds a router and 64 experts in each of its 16 blocks and no dense feed-forward block, so `dense-layers` is 0. A shared expert performs slightly worse than the routed experts it replaces in the report's experiment (Table 1, Section 4.1.3), and the report uses none, so `shared-experts` is 0.
- The report trains with the load-balancing loss of Eq. (3) with weight 0.01 and the router z-loss of Eq. (4) with weight 0.001 added to the cross entropy (Section 4.1.6, Section 4.1.7). The report compares exactly two routing rules, dropless token choice and expert choice, and uses the first (Section 4.1.4), so the model's routing is token choice; the wiki holds no entry of the routing family for dropless token-choice top-$k$ routing, and `routing` is therefore left empty.
- The schedule is a cosine decay over the run with a warmup of 2,500 steps, then a linear decay of the last 100 billion tokens to zero (Appendix B). The wiki holds no entry of the schedule family that joins the two, so the entry names the cosine decay, which covers the run, and gives the warmup and the annealing here. Appendix B says that the learning rate is decayed "from 5.0E-04 to 0" over those last 100 billion tokens, while Table 10 of the same appendix gives the peak learning rate as 4.0E-04; the change log of Appendix J records the correction of Table 10's peak learning rate from 5.0E-04, so the entry quotes Table 10 and names the correction.
- The report says mixed-precision training, gives FP32 for the gradient reduction and the optimizer state (Table 10), and computes the load-balancing loss in BF16 (Appendix F); the model card says the weights were stored in FP32 during training and released in BF16. The entry lists `bf16` and `fp32`.
- The post-training of the September 2024 model is instruction tuning followed by [[Direct preference optimization]] (Section 2, Table 3), with KTO tried as an alternative; the post-training of the January 2025 model is that of Tülu 3, which the report says features an improved supervised fine-tuning mix, better sampled direct preference optimization data and a proximal policy optimization step that leverages verifiers (Appendix I). Supervised fine-tuning is no entry of the families that `post-training` takes, so the entry names the two of them that it does: direct preference optimization and reinforcement learning against verifiable rewards.
- The report gives no reasoning mode for the model, so `reasoning-mode` is recorded as none; it is not distilled from another model. Its evaluations do use chain-of-thought prompts (Table 17 and Appendix C), which the report does not describe as a reasoning mode.
- The entry describes OLMoE-1B-7B-0125, the release of January 2025 that the hub plans, and whose weights are at the address in `config`. Appendix I gives its changes to the September 2024 model: the same data mix for the first stage of training and an annealing on 100 billion tokens of a curated mix from the Dolmino dataset, in place of the annealing of the first model. The report states no architectural change, and the configuration of the release is the one the entry reads.
- The body gives the attention heads as 16 query heads of dimension 128 with one key and value head per query head: the report states only the first, Table 10 giving 16 attention heads, and the other two are from the configuration: the dimension, its width over the 16 query heads, and the equality of its `num_key_value_heads` and `num_attention_heads`, so no key or value head is shared.
