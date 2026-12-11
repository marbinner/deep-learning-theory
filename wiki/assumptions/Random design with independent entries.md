---
type: assumption
aliases: [Independent design entries]
summary: Each entry of the design matrix is an independent random variable of mean zero and variance one, with a third moment bounded as the dimension grows.
axis: data
source: "[[barbier2019optimal]]"
locator: "Hypothesis (h3), Section 4.1"
review: draft
---

The design matrix has independent entries of mean zero and variance one, and the third moment of an entry is bounded by a constant that does not grow with the dimension. The rows of the matrix are the inputs; the entries of one input need not be Gaussian, and need not be identically distributed.

```quote
The r.v. $(\Phi_{\mu i})$ are independent with zero mean, unit variance and finite third moment bounded with $n$.
```

## Remarks

- The condition is weaker than [[Isotropic features with independent entries]], which requires the entries to be identically distributed and a moment of order four plus a positive number to be finite. It is the design condition of the replica formula of [[barbier2019optimal]]; the Gaussian design of [[Gaussian design for phase retrieval]] is one instance of it.
- The source writes the dimension of the signal as `n`; this note says "the dimension" and names no size.
