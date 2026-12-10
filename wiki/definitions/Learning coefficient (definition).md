---
type: definition
kind: quantity
summary: Minus the largest pole of the zeta function of a model–truth–prior triplet, equal to half the parameter count in regular models and at most half of it in strictly singular models whose truth is realisable.
aliases: [Real log canonical threshold, RLCT, Global learning coefficient]
source: "[[murfet2023deep]]"
locator: "Section 3"
review: draft
---

Let $D(\theta)$ be the Kullback–Leibler divergence from the true conditional distribution of the label given the input to the model's conditional distribution at parameters $\theta$, and let $\varrho(\theta)$ be a prior density on the parameters. The **zeta function** of the model–truth–prior triplet is

$$\zeta(z) = \int D(\theta)^z \varrho(\theta) \,\mathrm{d}\theta,$$

which converges for complex $z$ with positive real part and continues analytically to a meromorphic function on the complex plane, with poles that are all real, negative and rational ([[lau2024local]], Appendix A). The **learning coefficient** of the triplet, also called its **real log canonical threshold**, is $\Lambda := -\max\{z : \zeta \text{ has a pole at } z\}$, and its **multiplicity** $\mu$ is the multiplicity of that pole. In a regular model, $\Lambda = p/2$ where $p$ is the number of parameters; in a strictly singular model whose truth is realisable, $\Lambda \le p/2$.

```quote
Let $\varphi(w)$ be a prior on the model parameters $w$.
To every (model, truth, prior) triplet, we can associate the zeta function,
$\zeta(z)=\int K(w)^{z}\varphi(w)\,dw,z\in\mathbb{C},$
where $K(w)$ is the Kullback-Leibler (KL) divergence between the model $p(y|x,w)$ and the true distribution $q(y|x)$:

$$K(w):=\int\!\int q(y|x)\log\frac{q(y|x)}{p(y|x,w)}q(x)\,dx\,dy.$$

(3.1)

For a (model, truth, prior) triplet $(p(y|x,w),q(y|x),\varphi)$, let $-\lambda$ be the maximum pole of the corresponding zeta function. We call $\lambda$ the real log canonical threshold (RLCT) (Watanabe, 2009) of the (model, truth, prior) triplet. The RLCT is the central quantity of singular learning theory.
```

> [!notation]
> - $D(\theta)$ — the Kullback–Leibler divergence from the true conditional distribution of the label given the input to the model's at parameters $\theta$.
> - $\varrho(\theta)$ — the prior density on the parameters.
> - $\zeta(z)$ — the zeta function of the model–truth–prior triplet.
> - $z$ — the complex argument of the zeta function.
> - $\Lambda$ — the learning coefficient of the triplet, its real log canonical threshold.
> - $\mu$ — the multiplicity of the largest pole of $\zeta$.

## Remarks

- The source writes `\lambda` for the learning coefficient and `d` for the dimension of the parameter space, which is this wiki's $p$; $\lambda$ is the strength of a penalty in this wiki, so the coefficient is written $\Lambda$. It writes `K(w)` for the divergence and `\varphi(w)` for the prior; this wiki writes $D(\theta)$ and $\varrho(\theta)$, because $\varphi$ is the activation. It defines the zeta function for `z\in\mathbb{C}` where the integral is finite and names the largest pole; the convergence for positive real part and the analytic continuation are Definition 3 of [[lau2024local]], Appendix A, after Watanabe (2009, Theorem 6.6).
- A model is regular when the map from parameters to distributions is one-to-one and the Fisher information matrix is positive definite everywhere, and strictly singular otherwise ([[murfet2023deep]], Section 3). The feedforward rectified networks that the source studies are strictly singular (Appendix A.1), so their coefficient can be below $p/2$.
- The coefficient is a property of the model, the truth and the prior together, not of the parameter count alone: it depends on the true distribution, which the parameter count does not.
- The local version of the coefficient, which takes a neighbourhood of one minimum rather than the whole parameter space, is the [[Local learning coefficient (definition)|local learning coefficient]].
