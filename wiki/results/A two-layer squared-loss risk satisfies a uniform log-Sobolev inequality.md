---
type: result
summary: For a two-layer risk with squared loss, bounded smooth features, weight decay and a bounded conditional label mean, the proximal Gibbs measures satisfy a uniform log-Sobolev inequality with an explicit exponential constant.
rigor: proved
kind: proposition
provenance: published
source: "[[chizat2022mean]]"
locator: "Section 5.1, Proposition 5.1"
assumes: ["[[Squared loss]]", "[[Bounded smooth feature map]]", "[[Weight decay on the neuron parameters]]", "[[Bounded conditional label mean]]"]
models: ["[[Two-layer network]]"]
independent-of: [data, algorithm, initialization, regime]
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Consider the two-layer risk

$$G(\rho)=\mathbb{E}_{(x,y)\sim\mathcal{D}}\,\ell\Bigl(\int_{\mathbb{R}^D}\upsilon(x;\theta)\,\rho(\mathrm{d}\theta),y\Bigr)+\frac{\lambda}{2}\int_{\mathbb{R}^D}\lVert\theta\rVert^2\,\rho(\mathrm{d}\theta),$$

with the squared loss normalized as in the source, $\ell(\hat y,y)=\frac12(\hat y-y)^2$ (the [[Squared loss]] of the wiki without the factor $\frac12$), a feature $\upsilon$ bounded by $M_\upsilon$ and smooth in $\theta$ uniformly in $x$ as in [[Bounded smooth feature map]], weight decay $\lambda>0$ as in [[Weight decay on the neuron parameters]], and a label whose conditional mean satisfies $|\mathbb{E}[y\mid x]|\le M_y$ almost surely as in [[Bounded conditional label mean]]. Then $G$ is convex, its first variation is

$$V[\rho](\theta)=\mathbb{E}_{(x,y)\sim\mathcal{D}}\Bigl[\ell'\Bigl(\int_{\mathbb{R}^D}\upsilon(x;\theta')\,\rho(\mathrm{d}\theta'),y\Bigr)\upsilon(x;\theta)\Bigr]+\frac{\lambda}{2}\lVert\theta\rVert^2,$$

where $\ell'(\hat y,y)=\hat y-y$ is the derivative of this half-squared loss in its prediction argument, and the proximal Gibbs measure at temperature $\tau$ satisfies the logarithmic Sobolev inequality with constant

$$\kappa_\tau\ge\frac{\lambda}{\tau}\mathrm{e}^{-2M_\upsilon(M_\upsilon+M_y)/\tau}.$$

In particular the uniform log-Sobolev condition [[Uniform log-Sobolev inequality along the dynamics]] holds for this risk.

> [!notation]
> - $\rho$ — a probability distribution over neuron parameters.
> - $G$ — the measure-valued two-layer risk.
> - $\tau$ — the temperature of the free energy.
> - $\upsilon$ — the feature of one neuron with parameter theta on input x.
> - $M_\upsilon, M_y$ — the bounds on the feature and on the conditional mean of the label.
> - $D$ — the dimension of the parameter space of one neuron.
> - $V$ — the first variation of $G$ at a distribution.
> - $\kappa$ — the log-Sobolev constant of the proximal Gibbs measures; its subscript is the temperature.

```quote
#### Proposition 5.1 .

Assume that $\ell$ is the square or the logistic loss, that $|\Phi|$ is bounded by $K>0$ and that $\Phi$ smooth in $x$, uniformly in $z$. Then Assumptions 1 and 2 are satisfied and the first variation of $G$ is given, for $\mu\in\mathcal{P}_{2}(\mathbb{R}^{d})$ and $x\in\mathbb{R}^{d}$, by

$$V[\mu](x)=\mathbf{E}_{(z,y)\sim\mathcal{D}}\,\ell^{\prime}\Big(y,\int\Phi(z,x^{\prime})\mathrm{d}\mu(x^{\prime})\Big)\Phi(z,x)+\frac{\lambda}{2}\|x\|^{2}.$$

Moreover Assumption 3 is satisfied when:

- –

$\ell$ is the logistic loss. Then we have $\rho_{\tau}\geq\frac{\lambda}{\tau}e^{-2K/\tau}$, or

- –

$\ell$ is the square loss and $|\mathbf{E}[y|z]|\leq K^{\prime}$ a.s. Then we have $\rho_{\tau}\geq\frac{\lambda}{\tau}e^{-2K(K+K^{\prime})/\tau}$.
```

## Proof

In the source, convexity follows by composing a linear map on distributions with the convex loss and adding the convex penalty; the explicit first variation follows by differentiating under the expectation; the log-Sobolev bound comes from the Bakry–Émery criterion for the Gaussian weight, whose constant is the weight-decay strength divided by the temperature, and the Holley–Stroock perturbation criterion with a perturbation of oscillation at most twice the feature bound times the sum of the feature and label-mean bounds divided by the temperature, because the squared loss has derivative bounded by those constants under the bounded conditional label mean ([[chizat2022mean]], Proposition 5.1 and its proof).

## Remarks

- The source writes the input as `z`, the neuron parameter as `x`, the feature as `\Phi`, the distribution as `\mu`, its dimension as `d`, the log-Sobolev constant as `\rho_\tau`, the feature bound as `K`, the label-mean bound as `K'`, and the loss arguments in the order `(y,\hat y)`; this note writes $\upsilon$, $\rho$, $D$, $\kappa_\tau$, $M_\upsilon$, $M_y$, uses the wiki's argument order and keeps the source's factor $1/2$ in the squared loss, which [[Squared loss]] writes without that factor.
- For the squared loss the boundedness of the conditional mean is needed to bound the perturbation of the potential; the logistic case does not need it because the derivative of the logistic loss is bounded by one. As in the logistic case, the log-Sobolev constant is explicit but decays exponentially in $1/\tau$, and the bound does not cover the unbounded vanilla two-layer feature or ReLU.
- The assumption on the target is separate from the architecture assumption on the feature; both are needed to verify the uniform log-Sobolev condition.
