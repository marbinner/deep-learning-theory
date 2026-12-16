---
type: assumption
summary: Training applies weight decay to the tied encoder matrix, shrinking its squared norm with a strength chosen by the experimenter.
axis: algorithm
source: "[[prieto2026from]]"
locator: "Section 3.1 and Section 4"
review: draft
---

Training applies weight decay to the tied weight matrix $E$ of a [[Tied-weight autoencoder]], with a strength fixed by the experimenter. The strength may be zero, which the source calls training without weight decay, or a positive value; the source reports experiments with a decay value of $4$ as well as models trained without it.

```quote
For models trained on real data with weight decay, the interference-filtering and constructive-interference solutions have different norm requirements. [...] Thus, weight decay combined with tight bottlenecks ($m\ll d$) biases even non-linear models toward solutions that exploit low-rank structure, since these can achieve accurate reconstruction with substantially smaller weight norm.
```

> [!notation]
> - $E$ — the encoder matrix of the autoencoder.

## Remarks

- The source names the strength `wd` and reports `wd=0` and `wd=4` in its figures; it does not give a formula for the regularized objective or say whether the implementation is coupled L2 regularization or decoupled weight decay. This condition therefore records only that weight decay acts on the tied weights, not its detailed update rule. See [[Weight decay (definition)]] for the update interpretation.
- The source's argument for why decay favors constructive interference is about squared weight norm: a feature-by-feature filtering solution needs the squared norm to scale with the number of represented features, while a rank-$m$ projection has squared weight norm $m$. The condition is the algorithmic counterpart of that norm preference; the source does not state a formal optimization theorem for it.
