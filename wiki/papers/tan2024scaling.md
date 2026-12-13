---
type: paper
title: "Scaling Stick-Breaking Attention: An Efficient Implementation and In-depth Study"
authors: [Shawn Tan, Songlin Yang, Aaron Courville, Rameswar Panda, Yikang Shen]
year: 2024
venue: arXiv
arxiv: "2410.17980"
summary: Proposes stick-breaking attention, weights that are the break points of a stick instead of a softmax, shows it needs no positional embedding, implements it as an O(L)-memory Triton kernel, and tests it on 350M, 1B and 3B models.
review: draft
---

## What it shows

- Stick-breaking attention, Eq. (1): the weight of the token at position $i$ for the query at position $j$ is the break point $\beta_{i,j} = \sigma(z_{i,j})$ of a logistic sigmoid of the scaled query-key dot product, times the product of the remainders $1 - \beta_{k,j}$ of the positions between, so that the output is the weighted sum of the values and the weights of a row sum to at most one (Section 1, Figure 1, Section 2).
- The mechanism's properties as the paper reads them: a recency bias, $A_{i,j} \geq A_{i',j}$ whenever $z_{i,j} = z_{i',j}$ and $i$ is nearer to $j$; a high logit further back does not distract from a recent high one; the weights sum to at most one, so the mechanism can attend to nothing; and the ordering it imposes lets the model drop positional embeddings altogether (Section 2).
- A numerically stable log-space formulation, Eq. (4), turning the product into a cumulative sum of softplus terms, and a Triton implementation adapted from FlashAttention 2 whose memory complexity stays $O(L)$, with atomic adds for both the gradient of the keys and the gradient of the values in the backward pass because the gradient accumulation runs opposite to the cumulative sum (Section 4, Section 4.1, Algorithms 1 and 2).
- A reading of the mechanism as the output of a single-gate selective state-space model, Eq. (2), under a constant query and one head per coordinate, and as a data-dependent, learnable relative position bias depending on the intermediate scores between the two tokens (Section 3).
- Empirical results on models the authors trained: on 350M LLaMA-architecture models trained on 1024-token contexts, the negative log-likelihood keeps decreasing as the context length grows to 64K, outperforming the other methods; of the baselines the paper reports that NoPE's loss increases as the context length is extended and that ALiBi performs better than FIRE (Section 5.2); 1B and 3B pretrained models competitive with Softmax+RoPE on NLP benchmarks, with a stick-breaking model trained at $2^{11}$ context generalising to $2^{14}$ with perplexity improvements and dominating Softmax+RoPE with scaling on the RULER benchmark (Section 5, Section 5.3, Table 2, Figure 6); a throughput of 21 billion tokens per day on 8 H100 GPUs, a 29% drop compared with FlashAttention 2 (Section 4.1); and improvements from a remainder bias and a group norm applied to the unnormalized output (Appendix C).

> [!notation]
> - $A_{i,j}$ — the attention weight of the token at position $i$ on the query at position $j$: the break point of the stick at $i$ times the product of the remainders $1-\beta_{k,j}$ of the positions between. The source writes it for both the weight matrix and one entry.
> - $\beta_{i,j}$ — the break point of the stick at position $i$: the proportion of the stick allocated to that token, a logistic sigmoid $\sigma$ of the scaled query-key dot product $z_{i,j}$.
> - $z_{i,j}$ — the scaled dot-product logit of the query at position $j$ on the key at position $i$.

## Limits

- The evidence is empirical: the paper states no theorem about what stick-breaking attention can or cannot compute, and its readings of the mechanism as a selective SSM and as a learnable relative position bias are equivalences and correspondences it states without proof (Section 3).
- The comparison with FlashAttention shows a slowdown: the Triton kernel attains 29% lower throughput than FA2 on a 1B class model on 8 H100 GPUs, and the authors say further optimisation is future work (Section 4.1, Section 6).
- The 3B model underperforms Gemma2-2B, a smaller model, while it outperforms Qwen1.5-4B (Section 5.3).
- The stick-breaking mechanism itself is not new: the paper says it expands on prior work on this attention mechanism, Geometric attention of Csordás et al. (2021) and the stick-breaking attention of Shen et al. (2023), and names those, with the stick-breaking process Shen et al. (2017) used for modelling language, as the earlier uses of the construction (Section 1, Section 3).