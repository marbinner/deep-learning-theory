---
type: assumption
summary: A surrogate loss is classification-calibrated when a prediction with the wrong sign has strictly larger conditional surrogate risk than the Bayes decision.
axis: objective
source: "[[zhang2019theoretically]]"
locator: "Assumption 1, Section 2.5"
review: draft
---

Let $f:\mathcal{X}\to\mathbb{R}$ be a score function with classifier $\operatorname{sign}(f(x))$, and let $\tilde\ell:\mathbb{R}\to\mathbb{R}$ be a surrogate loss. For $u=\mathbb{P}(y=1\mid x)$ define the conditional surrogate risk $C_u(\alpha)=u\tilde\ell(\alpha)+(1-u)\tilde\ell(-\alpha)$, and set

$$G(u)=\inf_{\alpha\in\mathbb{R}}C_u(\alpha),\qquad G^-(u)=\inf_{\alpha(2u-1)\le 0}C_u(\alpha).$$

The loss is **classification-calibrated** if $G^-(u)>G(u)$ for every $u\ne 1/2$: a prediction whose sign is inconsistent with the Bayes decision rule $\operatorname{sign}(2u-1)$ has strictly larger conditional surrogate risk.

> [!notation]
> - $\tilde\ell$ — the surrogate loss, a function of the signed score; the source writes it `\phi`, which this wiki does not use because $\varphi$ is the activation function.
> - $u$ — the conditional probability that the label is $+1$ given the input; the source writes it `\eta`, which this wiki reserves for the learning rate.
> - $C_u(\alpha)$ — the conditional surrogate risk at score $\alpha$ when the positive label has probability $u$.
> - $G(u)$ — the infimum of $C_u$ over score values: the optimal conditional surrogate risk.
> - $\alpha$ — the value of the score function at the input where the conditional risk is evaluated.
> - $\operatorname{sign}$ — the sign function, with $\operatorname{sign}(0)=+1$.

```quote
Definition.
Minimization of the 0-1 loss in the natural and robust errors is computationally intractable and the demands of computational efficiency have led researchers to focus on minimization of a tractable surrogate loss, $\mathcal{R}_{\phi}(f):=\mathbb{E}_{(\bm{X},Y)\sim\mathcal{D}}\phi(f(\bm{X})Y)$. We then need to find quantitative relationships between the excess errors associated with $\phi$ and those associated with 0–1 loss. We make a weak assumption on $\phi$: it is classification-calibrated [BJM06]. Formally, for $\eta\in[0,1]$, define the conditional $\phi$-risk by

$$H(\eta):=\inf_{\alpha\in\mathbb{R}}C_{\eta}(\alpha):=\inf_{\alpha\in\mathbb{R}}\left(\eta\phi(\alpha)+(1-\eta)\phi(-\alpha)\right),$$

and define $H^{-}(\eta):=\inf_{\alpha(2\eta-1)\leq 0}C_{\eta}(\alpha)$. The classification-calibrated condition requires that imposing the
constraint that $\alpha$ has an inconsistent sign with the Bayes decision rule $\textup{{sign}}(2\eta-1)$ leads to a strictly larger $\phi$-risk:

#### Assumption 1 (Classification-Calibrated Loss) .

We assume that the surrogate loss $\phi$ is classification-calibrated, meaning that for any $\eta\not=1/2$, $H^{-}(\eta)>H(\eta)$.
```

## Remarks

- The source writes the surrogate loss as `\phi` and the conditional class probability as `\eta`; this note writes $\tilde\ell$ and $u$, keeping the wiki's $\varphi$ for an activation function and $\eta$ for the learning rate. The hinge, sigmoid, exponential and logistic losses are classification-calibrated ([[zhang2019theoretically]], Table 2).
- Classification-calibration says the surrogate risk orders predictions by their sign as the 0-1 loss does near the Bayes rule; it does not require the surrogate loss to be convex or differentiable.
- The transform `\psi` of the source is built from `H^-` and `H`; it is introduced in the statement of [[The excess robust error is bounded by a calibrated surrogate loss and boundary mass]].
