---
type: conjecture
summary: Hidden states are a sparse sum of low-dimensional irreducible features carried by pairwise delta-orthogonal subspaces, a stricter form of the one-dimensional superposition hypothesis.
status: open
provenance: published
source: "[[engels2024not]]"
locator: "Section 3.2, Hypothesis 2"
architectures: ["[[Transformers]]"]
assumes: ["[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]"]
about: ["[[Linear representation hypothesis]]", "[[Multidimensional features]]"]
review: draft
---

Let a transformer have hidden states $h_{i,l}$ at layer $l$ and position $i$. The hypothesis says there are many (far more than the hidden dimension $d$) sparse low-dimensional [[Irreducible multi-dimensional feature|irreducible features]] $g_i$, each with a matrix $V_i \in \mathbb{R}^{d \times D_i}$ of $D_i$ columns, such that

$$h_{i,l}(u) = \sum_i V_i\, g_i(u),$$

with $g_i(u)$ set to zero when $u$ is outside the domain of $g_i$, and the matrices $V_i$ pairwise $\delta_{\mathrm{orth}}$-orthogonal: the absolute value of the inner product of any unit vector in the column space of one with any unit vector in the column space of another is at most $\delta_{\mathrm{orth}}$. The one-dimensional superposition hypothesis is the same statement with every $D_i = 1$, so that each $V_i$ is a vector; since a multi-dimensional feature can be written as a sum of projections of lower-dimensional features, the multi-dimensional form is stricter.

```quote
Hidden states $\mathbf{x}_{i,l}$ are the sum of many ($\gg d$) sparse low-dimensional irreducible features ${\mathbf{f}}_{i}$ and pairwise $\delta$-orthogonal matrices $\mathbf{V}_{i}\in\mathbb{R}^{d\times d_{{\mathbf{f}}_{i}}}$ such that $\mathbf{x}_{i,l}(t)=\sum_{i}\underline{\mathbf{V}_{i}}{\mathbf{f}}_{i}(t)$. We set ${\mathbf{f}}_{i}(t)$ to zero when $t$ is outside the domain of ${\mathbf{f}}_{i}$.
```

> [!notation]
> - $h_{i,l}$ — the hidden state at layer $l$ and token position $i$.
> - $g_i$ — an irreducible feature, a function from a subset of the input space into $\mathbb{R}^{D}$.
> - $V_i$ — the matrix carrying feature $i$: its $D_i$ columns span the subspace in which the feature lies.
> - $D_i$ — the dimension of the feature subspace, at least two.
> - $u$ — an input token sequence.
> - $\delta_{\mathrm{orth}}$ — the orthogonality tolerance between the subspaces of two features.
> - $\delta$ — the source's own symbol for the same orthogonality tolerance, as in its Appendix A.

## Remarks

- The source states the hypothesis for an $L$-layer transformer with token input from an unspecified input token distribution, and does not say what the data is, how the model is initialized, by which algorithm it is trained, or in which regime; the only part of the setup the hypothesis names is the architecture. The target (next-token prediction on text) and the objective (causal language modeling on natural text) are not stated by the source and are placed here by the wiki, since the hypothesis is about language models trained on text. The parts left out are gaps, not claims of independence.
- The source writes the features as `${\mathbf{f}}_{i}$`, their carrying matrices as `$\mathbf{V}_{i}$` and their dimensions as `d_f`; this note writes $g_i$, $V_i$ and $D_i$, and the hidden state as $h_{i,l}$ where the source writes `${\mathbf{x}}_{i,l}`. The input sequence is `t` in the source and $u$ here, since $t$ is training time in this wiki. The orthogonality tolerance is written `delta` in the source and $\delta_{\mathrm{orth}}$ here.
- The one-dimensional form of the hypothesis is paraphrased from [[elhage2022superposition]] as its Hypothesis 1, and the source notes that its own hypothesis is stricter: a multi-dimensional feature is a sum of projections of lower-dimensional features, so a decomposition into multi-dimensional features is also a decomposition into one-dimensional ones ([[engels2024not]], Section 3.2).
- The source calls this preliminary evidence for the hypothesis: it finds two-dimensional circles in GPT-2 and Mistral 7B by clustering sparse-autoencoder dictionary elements ([[engels2024not]], Section 4), and says in its limitations that its definitions of irreducibility are purely statistical and that it is unclear whether the hypothesis provides the best description of the representations models use (Section 6).
- The packing question behind the hypothesis is answered in the source's Appendix A: exponentially many (in the hidden dimension) pairwise $\delta$-orthogonal matrices can be packed, and the count is exponential in $(d/d'^2)\,\delta^2$ for subspaces of dimension $d'$, with a matching upper bound exponential in $d - d_{\max}\delta\log(1/\delta)$ ([[engels2024not]], Theorem 1 of Appendix A), so the hypothesis is not ruled out by a capacity argument.