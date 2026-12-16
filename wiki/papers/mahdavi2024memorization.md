---
type: paper
title: "Memorization Capacity of Multi-Head Attention in Transformers"
authors: [Sadegh Mahdavi, Renjie Liao, Christos Thrampoulidis]
year: 2024
venue: "ICLR 2024"
arxiv: "2306.02010"
summary: Shows that a one-layer multi-head attention module memorizes linearly many examples in the number of heads under linear-independence assumptions on queries and contexts, and bounds the role of head dimension and context size.
review: draft
---

## What it shows

- Defines a one-layer multi-head attention (MHA) model that reads a context matrix of $T$ tokens and a query vector and outputs a label, with $h$ heads of head dimension $E$ (Section 3, Eqs. (1)–(6)). See [[Single-layer multi-head attention model (definition)]].
- Introduces two linear-independence assumptions on the inputs, replacing general position: the set of query vectors has [[Query vectors have Kruskal rank at least the context length|Kruskal rank at least the context length]], and [[Each context matrix has full row rank|each context matrix has full rank]] (Assumptions 1 and 2).
- Proves that a one-layer MHA with $h$ heads, embedding dimension $d$, head dimension $E$ and context length $T<d$ memorizes any labelling of up to $h(\min(T,E)-1)+1$ examples (Theorem 1). See [[A single multi-head attention layer memorizes linearly many examples per head]].
- Derives the parameter-count consequence that with $E=d$ and scalar output, $\Theta(hd^2)$ parameters memorize $\Omega(hT)$ examples (Section 4); see [[A single attention layer with quadratically many parameters memorizes linearly many examples]].
- Shows that when all contexts are shared and the head dimension is at least the context length the bound $h(T-1)+1$ on the rank of the intermediate representation is tight (Proposition 2), and compares the capacity with a two-layer ReLU network of the same parameter order (Proposition 3).
- Proves that the theorem extends to attention with a skip connection (Remark 2, Appendix C), and that one averaging self-attention layer maps data satisfying Assumption 2 and a relaxed Kruskal-rank condition to data satisfying the two assumptions (Proposition 4).

> [!notation]
> - $T$ — the context length; the source writes it `n`, which this wiki gives to the number of training examples.
> - $h$ — the number of attention heads; the source writes it `H`, which this wiki gives to the Hessian.
> - $E$ — the head dimension; the source writes it `d_h`.

## Limits

- The result is a lower bound on memorization capacity for one attention layer, not a general upper bound for multi-layer transformers; the conclusion names general upper bounds as open (Section 6).
- It is an existence result about a setting of the weights, not a statement that gradient descent finds it; the source cautions that its synthetic experiments are limited by optimization (Appendix A).
- The assumptions restrict the data, not the training procedure; the source validates them on ImageNet ViT representations (Section 5.1) and tests its memorization conclusions in synthetic experiments (Section 5.2).
- The theorem assumes $T<d$; for $T\ge d$ the source does not state the same guarantee.
