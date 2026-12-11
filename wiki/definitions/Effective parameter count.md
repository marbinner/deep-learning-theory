---
type: definition
kind: quantity
summary: "The size of a dense model that the scaling law of a routed model predicts to reach the same loss, so that both are placed on one axis."
source: "[[clark2022unified]]"
locator: "Section 5.1, Eqs. (11) and (12)"
review: draft
---

The **effective parameter count** of a routed language model is the size of the dense model that the model's scaling law predicts to reach the same loss. If $R(p)$ is the loss of a dense model with $p$ parameters and $R(p_{\mathrm{act}}, E)$ the loss of a routed model with $p_{\mathrm{act}}$ active parameters and $E$ experts, from [[Mixture of experts layer]], the effective parameter count $\bar p$ is the $p$ that solves

$$R(\bar p) = R(p_{\mathrm{act}}, E),$$

so that a routed model and every dense model can be put on one axis. A routed model whose effective parameter count is larger than its dense size performs better than a dense model of that size, and one whose effective parameter count is smaller performs worse.

> [!notation]
> - $\bar p$ — the effective parameter count of a routed model: the size of the dense model with the same predicted loss.

```quote
We leverage Eq. (1) to compute the size $\bar{N}$ of a dense model giving the same performance as a Routing Network. Specifically, we solve for $L(\bar{N},1)=L(N,E)$, yielding

$$\bar{N}\triangleq{\left(N\right)}^{\alpha(\hat{E})/\alpha(E_{\start})}{\left(\hat{E}/E_{\start}\right)}^{b/\alpha(E_{\start})}$$

(11)

Here $\alpha(E)=a+c\log E$. Given a model with $N$ and $E$, we call $\bar{N}$ that model’s Effective Parameter Count (or epc). Eq. (1) predicts that the performance of all models increases as a power law in this variable

$$\log L(N,E)=a\log\bar{N}(N,E)+d.$$
```

## Remarks

- The source writes the effective parameter count `\bar{N}` and the dense size `N`; this note writes them $\bar p$ and $p_{\mathrm{act}}$, because `N` is not a size in this wiki and $p$ is the number of trainable parameters.
- The definition is relative to a scaling law: the effective parameter count is what the law that fits a family of models implies, and a different law for the same runs would give a different number.
- The source's closed form for it, which the result on this page gives, has no meaning of its own without the fitted coefficients: it is the inverse of the fitted law, not a count of parameters.
