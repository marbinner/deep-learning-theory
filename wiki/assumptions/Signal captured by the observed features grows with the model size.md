---
type: assumption
aliases: [Polynomial approximation bias]
summary: In a misspecified linear model, the share of the signal that the observed features carry grows with the number of observed features.
axis: target
source: "[[hastie2022surprises]]"
locator: "Section 5.3, Eq. (22)"
models: ["[[Linear regression]]"]
uses: ["[[Signal captured by the observed features]]"]
review: draft
---

The labels follow a [[Misspecified linear model with unobserved features|misspecified linear model]], the number of observed features grows, and the [[signal captured by the observed features]] is an increasing function $\kappa(\gamma)$ of the [[proportional asymptotics]] variable $\gamma$. The source takes the polynomial decay of the unexplained part of the signal,

$$1 - \kappa(\gamma) = (1 + \gamma)^{-s}, \qquad s > 0 .$$

```quote
Since adding features should generally improve our approximation capacity, it is reasonable to model $\kappa=\kappa(\gamma)$ as an increasing function of $\gamma$. To get an idea of the possible shapes taken by the asymptotic risk curve from Theorem 4, we consider the example of a polynomial decay for the approximation bias,

$$1-\kappa(\gamma)=(1+\gamma)^{-a},$$

(22)

for some $a>0$.
```

> [!notation]
> - $s$ — the exponent of the polynomial decay of the share of the signal that the observed features miss.
> - $\mathrm{SNR}$ — the squared total signal strength divided by the label-noise variance.

## Remarks

- The assumption is about how the observed features are chosen as the model grows, not a property of the data: it says that a feature generator designed for the target captures more of the target as it is made larger. The source introduces it with "it is reasonable to model".
- The source's item 1 says that on $(0,1)$ the risk can be better than the null risk only if its exponent `a` is greater than $1+1/\mathrm{SNR}$; its item 4 says that `a` no greater than $1+1/\mathrm{SNR}$ is sufficient for the global minimum to lie past $\gamma=1$.
- $\kappa$ is constant in Theorem 4 of [[hastie2022surprises]]; this condition is the further assumption of its Section 5.3, under which the risk becomes a function of $\gamma$ alone.
- The source writes the exponent `a`; here it is $s$, because the source also uses `a` for trainable coefficients elsewhere in [[Notation for data and models|the wiki's notation]], including in [[Random features model (definition)]].
- A constant $\kappa$ is the case in which the observed features are chosen without regard to how the model grows; then the misspecification bias never falls and the risk keeps the shape of Theorem 4.