---
type: assumption
summary: The loss is a Lipschitz function of the model's output and is zero where the model equals the target.
axis: objective
source: "[[bahri2024explaining]]"
locator: "Section 2.2.1 and Theorems 2 and 3"
review: draft
---

The loss $\ell$ is Lipschitz as a function of the output of the model, and it is zero where the output equals the value of the target.

```quote
If in addition the loss function, $L$, is a smooth function vanishing when $f=\mathcal{F}$, we have $L=\mathcal{O}(D^{-1/d})$. [...] Let $L(f)$, $f$ and $\mathcal{F}$ be Lipschitz with constants $K_{L}$, $K_{f}$, and $K_{\mathcal{F}}$.
```

## Remarks

The [[squared loss]] is zero where the output equals the label, and it is Lipschitz on any bounded set of outputs and labels.
