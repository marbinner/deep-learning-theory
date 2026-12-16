---
type: assumption
summary: "The input space and the label space are finite, and the label space is a subset of the real numbers."
axis: data
source: "[[kamath2021invariant]]"
locator: "Section 5"
review: draft
---

The input space $\mathcal{X}$ and the label space $\mathcal{Y}$ are finite sets, with $\mathcal{Y} \subseteq \mathbb{R}$.

```quote
For simplicity, we focus on finite $\mathcal{X}$ and $\mathcal{Y}$, with $\mathcal{Y}\subseteq\mathbb{R}$.
Let $\Delta_{\mathcal{X}\times\mathcal{Y}}$ denote the space of all probability distributions over $\mathcal{X}\times\mathcal{Y}$, and let $\Theta\subseteq\mathbb{R}^{d}$.
```

## Remarks

- The finiteness of the input space makes the set of representations finite, which the source uses in part (i) of Proposition 8.
- The source states an extension of Proposition 8 to infinite measurable input and label spaces in Appendix E (Proposition 12), under a stronger notion of analyticity (Definition 11), labels bounded in absolute value by a known bound, a training parameter set of non-zero Lebesgue measure, and the squared loss.
