---
type: definition
kind: property
summary: "A routed model shows saturation of the benefit of routing when there is a model size beyond which routing no longer lowers the loss below that of a dense model of the same size."
source: "[[clark2022unified]]"
locator: "Section 5.2, Eq. (13)"
review: draft
---

A family of [[Mixture of experts layer|routed models]] shows **saturation of the benefit of routing** when there is a model size beyond which routing no longer improves on a dense model of the same number of active parameters: for $p_{\mathrm{act}}$ above a cutoff, the effective parameter count of the routed model is at most its dense size, so the routed model is no better than the dense one. The cutoff is a property of the family, and it may depend on how long the models are trained.

```quote
epc leads to a better grasp of the behavior of routing as $N$ increases. Of immediate interest is $N_{\textrm{cutoff}}$: the value of $N$ where $\bar{N}(N,E)\leqslant N$. For larger $N$, routing will not improve performance. This is easily found to obey $\log N_{\textrm{cutoff}}=\frac{b}{c}$. $N_{\textrm{cutoff}}$ equals $937\textrm{B}$, $85\textrm{B}$ and $83\textrm{B}$ for s-base, rl-r and hash respectively. These values are highly dependent on the number of tokens seen, and $N_{\textrm{cutoff}}$ is expected to increase with increased numbers of tokens.
```

## Remarks

- The property is relative to a scaling law and to a number of training tokens: the source says that the cutoff depends on how many tokens the models saw, and expects it to rise with the token count. It is not a claim that routing never helps at a larger size in any training regime.
- The source's sentence writes the cutoff as `\log N_{\textrm{cutoff}}=b/c`, while its Eq. (13) gives `N_{\textrm{cutoff}}=10^{-b/c}`, and the reported values are larger than one; the result on this page uses the form of Eq. (13).
- A routed model below the cutoff may still have an effective parameter count larger than its size: the property says only that above the cutoff it cannot.
