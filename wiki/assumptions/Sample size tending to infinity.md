---
type: assumption
summary: The statement is about the limit in which the number of training examples grows without bound.
axis: regime
source: "[[manoj2023interpolation]]"
locator: "Section 2, Corollary 2.3"
review: draft
---

The sample size $n$ grows without bound, and the statement is about the limiting expected error as it does. The number of training examples is the only size that grows; the description language and the predictors are fixed.

```quote
The above Theorems hold for any finite number of samples and directly imply guarantees on the asymptotic error of $\mathsf{MDL}$: [...] $$\limsup_{m\rightarrow\infty}\underset{S\sim\mathcal{D}^{m}}{\mathbb{E}}\left[L(\mathsf{MDL}(S))\right]\leq\ell_{\mathsf{ag}}(L^{\star})<0.5$$
```

## Remarks

- The source writes the sample size as $m$; here it is $n$ to match the wiki's notation.
- The limit itself is the source's Corollary 2.3, which states the agnostic bound under an additional growth condition on the disambiguation prefix length, and the exact value twice the Bayes error times one minus it when the noise probability does not depend on the input, which is [[Random label noise]].
- This is a condition on the regime alone. A finite-sample version of the same statement holds at every sample size and does not need it.
