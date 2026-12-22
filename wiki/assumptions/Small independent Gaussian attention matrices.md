---
type: assumption
axis: initialization
summary: The entries of the attention matrices, each the product of a query and a key matrix merged into one, start as independent Gaussians with mean zero and standard deviation 0.01.
source: "[[nichani2024transformers]]"
locator: "Appendix C, Multiple Parent Experiments"
review: draft
---

The entries of the attention matrices of a [[Disentangled transformer|disentangled transformer]] are drawn independently from a Gaussian distribution with mean zero and standard deviation $0.01$ before training. The heads therefore start slightly different from each other.

```quote
we initialized $\widetilde{A}^{(1)}_{ij},\widetilde{A}^{(2)}_{ij}\sim N(0,\sigma^{2})$ for $\sigma=0.01$. This was necessary to break the symmetry between the heads.
```

## Remarks

- The source does not say here how the readout starts. In its other experiments the readout starts at zero.
