---
type: assumption
summary: "All data points share one activation pattern across the hidden layers of the ReLU network."
axis: [data, architecture]
source: "[[alexandr2025constraining]]"
locator: "Section 4"
review: draft
---

All $n$ training inputs follow the same activation pattern $\mathbf{A}=(A^{(1)},\ldots,A^{(L-1)})$, where $A^{(l)}$ is the set of units active in hidden layer $l$ on every input, and let $a_l = |A^{(l)}|$ be the number of active units in layer $l$. Equivalently, the same ReLU activation region contains every data point for the network.

```quote
## 4 Single-block ReLU output varieties

In this section, we assume that all $m$ data points in the dataset $X$ follow the same activation pattern $A=[A^{1},A^{2},\ldots,A^{L-1}]$. Under this assumption, Lemma 7 implies that the corresponding pattern varieties reduce to determinantal varieties of $n_{L}\times n_{0}$ matrices of rank at most $r$, where $r=\min_{\ell\in[L-1]}\sum_{i\in[n_{\ell}]}A^{\ell}_{i}$.
```

> [!notation]
> - $\mathbf{A}$ — the activation pattern recording which hidden units are active on each input and layer.
> - $A^{(l)}$ — the set of active hidden units in layer $l$ under the pattern.
> - $a_l$ — the number $|A^{(l)}|$ of active hidden units in layer $l$.

## Remarks

- The source writes the pattern as $A=[A^1,\ldots,A^{L-1}]$ and its active layers $A^\ell$; this page writes $\mathbf{A}$ and $A^{(l)}$ to keep the layer index as a superscript in parentheses.
- Under this condition the network map restricted to the pattern is multilinear in the weights, and its single-block output variety is a linear section of a determinantal variety (Section 4 of the source); see [[ReLU output variety of a bias-free network in the single-block case]].
