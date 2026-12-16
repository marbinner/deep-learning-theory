---
type: assumption
axis: data
summary: The data is one repeated sequence with its next token, together with a large dataset of sequences each seen only once during training.
source: "[[ghosal2025memorization]]"
locator: "Appendix H.1"
review: draft
---

The training data is one repeated sequence with its next-token embedding, together with a large dataset of sequences each seen only once during training, none of which has the same next token as the repeated sequence. The repeated sequence is the one whose memorization is tracked; the once-seen sequences are what the intervening gradient steps are taken on. The condition says nothing about the distribution the once-seen sequences are drawn from.

```quote
We will treat our data as (embedding, next token) pairs. We consider we have a repeated sequence $\mathbf{s}^{\text{mem}}$ with corresponding next token $\mathbf{e}^{\text{mem}}$. Next, we will assume we have a large dataset of sequences seen only once during training $\mathcal{D}_{\text{once}}=\{(\mathbf{s}^{\text{(1)}},\mathbf{e}^{(1)}),...,(\mathbf{s}^{\text{(N)}},\mathbf{e}^{(N)}\})\}$. For simplicity, we will consider the case where $\forall i$ $\mathbf{e}^{(i)}\neq\mathbf{e}^{\text{mem}}$.
```

## Remarks

- The condition is the data setup of [[ghosal2025memorization]]'s Appendix H.1; the algorithm that trains on it is [[Cross-entropy training one sequence at a time]], and the architecture is [[Two-layer linear model on a block-partitioned MLP]].
- The requirement that no once-seen sequence shares the repeated sequence's next token is the source's simplification; the theorem's bound does not use it, but the condition records it because the source states it.