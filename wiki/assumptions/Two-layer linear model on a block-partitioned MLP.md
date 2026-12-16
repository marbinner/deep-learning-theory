---
type: assumption
axis: architecture
summary: The model is a single MLP layer with a hidden space split into shared and memorization blocks, the output projection trained and the up-projection frozen.
source: "[[ghosal2025memorization]]"
locator: "Appendix H.1"
review: draft
---

The model is one MLP layer $f(x)=W_{\mathrm{proj}}\,W_{\mathrm{fc}}\,x$ on the embedding of a sequence, with $W_{\mathrm{proj}}$ trained and $W_{\mathrm{fc}}$ frozen throughout training. The hidden space is split into two blocks, shared and memorization neurons, so that $W_{\mathrm{proj}}$ splits into two column blocks as well. The layer reads the embedding of the sequence at its final position and outputs the logits of its next token. The analysis in [[ghosal2025memorization]] further assumes unit-norm embeddings, bounded norm of $W_{\mathrm{proj}}$ and mutually orthogonal output token embeddings; this condition says only how the network is built.

```quote
For convenience, we will denote the hidden activations of sequence $\mathbf{s}$ as $\mathbf{z}(\mathbf{s})$. In our analysis, we will assume that the activation space of $\mathbf{z}(\mathbf{s})$ can be split into two subspaces $\mathbf{z}(\mathbf{s})=\begin{bmatrix}\mathbf{z}(\mathbf{s})_{\text{shared}}&\mathbf{z}(\mathbf{s})_{\text{mem}}\end{bmatrix}$. These components will correspond to our choice of shared and memorization neurons. We will additionally consider $\mathbf{W_{\text{fc}}}$ frozen throughout training and mainly study the training dynamics of $\mathbf{W_{\text{proj}}}$.
```

> [!notation]
> - $W_{\mathrm{proj}}$ — the trained output projection of the MLP layer, mapping hidden activations to token logits.
> - $W_{\mathrm{fc}}$ — the frozen input projection of the MLP layer, mapping sequence embeddings to hidden activations.
> - $\gamma$ — the learning rate of the training runs in [[ghosal2025memorization]]; the wiki reserves $\eta$ for the learning rate, but the source's theorems state their bounds with `gamma`, so this note keeps the source's symbol.

## Remarks

- The condition restricts the architecture alone. The training process — batch size 1, cross-entropy loss, learning rate $\gamma$ — is what [[ghosal2025memorization]] calls standard training and is not part of this condition.
- The split into shared and memorization neurons is the paper's design choice, not a property of trained transformers; the paper itself studies trained transformers empirically beside this model.