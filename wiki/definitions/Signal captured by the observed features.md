---
type: definition
kind: quantity
aliases: [Fraction of the signal in the observed features]
summary: In a misspecified linear model, the share of the total signal that the observed features carry; the rest lies in the unobserved ones.
source: "[[hastie2022surprises]]"
locator: "Section 5.2"
models: ["[[Linear regression]]"]
review: draft
---

Let the labels follow the misspecified linear model of [[Misspecified linear model with unobserved features]]. The **signal captured by the observed features** is the squared norm of the observed coefficient vector divided by the squared norm of the whole coefficient vector, observed and unobserved together. Denote this fraction by $\kappa$. Then $1-\kappa$ is the part of the signal that lies in the unobserved features.

```quote
Denote the total signal by $r^{2}=\|\beta\|_{2}^{2}+\|\theta\|_{2}^{2}$, and the fraction of the signal captured by the observed features by $\kappa=\|\beta\|_{2}^{2}/r^{2}$. [...] the dimension $q$ of the unobserved feature space does not play any role: we may equally well take $q=\infty$ for all $n,p$ (i.e., infinitely many unobserved features).
```

> [!notation]
> - $r$ — the total signal strength: the norm of the whole coefficient vector.
> - $\kappa$ — the signal captured by the observed features.



## Remarks

- It is measured in a setup and restricts nothing, so it has no `axis`: a result that compares models of different sizes at a fixed target names it as the quantity that the comparison holds at.
- The dimension of the unobserved feature space does not appear, which the source states for its Theorem 4.
- The source assumes in its Theorem 4 that $\kappa$ is the same for all $n$ and $p$, and that the total signal is $r^2$ for all $n$ and $p$.
- A model in which $\kappa$ grows with the number of observed features is one in which adding features improves the approximation of the target. [[Signal captured by the observed features grows with the model size]] states that condition and gives the polynomial form used in Section 5.3 of [[hastie2022surprises]].
- The source writes `\theta` for the unobserved features' coefficients and `q` for the dimension of their space; here it is $\gamma^\star$, as in [[Misspecified linear model with unobserved features]]. Here $r$ is the total signal and not the norm of the observed coefficient vector alone, whereas [[Asymptotic risk of minimum-norm least squares with isotropic features]] uses the same symbol for that norm.
