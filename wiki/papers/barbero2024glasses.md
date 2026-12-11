---
type: paper
title: "Transformers need glasses! Information over-squashing in language tasks"
authors: [Federico Barbero, Andrea Banino, Steven Kapturowski, Dharshan Kumaran, João G. M. Araújo, Alex Vitvitskyi, Razvan Pascanu, Petar Veličković]
year: 2024
venue: "arXiv preprint"
arxiv: "2406.04267"
summary: Proves representational collapse and an over-squashing bound for single-head decoder-only attention, and relates both to failures on copying and counting tasks.
review: draft
---

## What it shows

- Studies how information propagates in decoder-only transformers through the representation of the last token at the last layer, the representation next-token prediction uses, and proves a representational collapse: two sequences that are equal except that one repeats its last token have last-token representations whose distance tends to 0 as the sequence grows, provided the positional-encoding information decays to 0 with the distance (Theorem 4.2, with the full statement in Appendix B.3).
- Shows the collapse is exacerbated by the low floating-point precision modern LLM stacks use, and measures it on Gemma 7B: counting prompts of repeated digits reach machine precision at a sequence length of around 50, and inserting commas in a copied string of ones keeps the representations apart (Figure 5).
- Proves an over-squashing bound for single-head attention (Theorem 5.1): the norm of the partial derivative of the last-token representation with respect to the input value of token $i$ is at most a constant times a sum over the causal paths from $i$ to the last token of products of the normalised attention coefficients $\bar{\alpha}^{(\ell)}_{i,j} = \alpha^{(\ell)}_{i,j} / \beta^{(\ell)} + \delta_{i,j}$ along each path, where $\beta^{(\ell)}$ summarises the effect of the layer norm of layer $\ell$ and $\delta_{i,j}$ is the diagonal term. The full statement (Theorem B.5) uses the greatest Lipschitz constant of the layers' feed-forward blocks, which the source writes as `\sigma_{\boldsymbol{\psi}}`.
- Reads the bound topologically: tokens earlier in the sequence have more causal paths to the last token, so the sensitivity of the last token to an early token is larger, which the paper connects to better copying of initial tokens, to the help that hints and repeated final elements give on counting tasks, and to the U-shape effect.
- Proves a limiting case (Proposition 5.2, informal): under assumptions on the normalisation and on the attention weights, in the limit of infinitely many layers the output representation depends only on the first input token.
- Proves that a transformer without causal masking and positional embeddings cannot count the tokens of a sequence (Proposition 6.1), and relates counting failures to the softmax normalisation, which makes it hard for the model to represent sequence length.
- Supports the theory with experiments on Gemini 1.5 and Gemma 7B: prompting on copying and counting, and measuring the internal representations of Gemma 7B.

> [!notation]
> - $\alpha^{(\ell)}_{i,j}$ — the attention weight of layer $\ell$ from the query of token $i$ onto the key of token $j$, a row-stochastic matrix under the causal mask.
> - $\beta^{(\ell)}$ — the constant that summarises the effect of the layer normalisation of layer $\ell$ on the attention coefficients.
> - $\delta_{i,j}$ — the indicator that is $1$ when $i = j$ and $0$ otherwise.
> - $\mathbf{y}_n$ — the last-token representation at the last layer, after the final normalisation: the representation next-token prediction uses.
> - $\mathbf{v}^{(0)}_i$ — the input value vector of token $i$, at layer $0$.

## Limits

The analysis is for single-head attention with bounded positional encodings whose information decays to 0 with the distance; multi-head attention, rotary and other positional encodings that do not decay, and the layer norms themselves are outside the theorems, and the paper says so where it matters. The two simplifying assumptions of the over-squashing analysis — the layer norm summarised by a constant and the attention weights treated as independent of the input — are the paper's own, stated as not strictly necessary but greatly simplifying the bound (Section 5, and Appendix B.2 before Theorem B.5). The experiments are prompting studies on two model families and a measurement of internal representations on Gemma 7B; the paper does not train models or measure training. The bound of Theorem 5.1 is an upper bound on a sensitivity, and the paper reads it as intuition about propagation rather than as a measured quantity.