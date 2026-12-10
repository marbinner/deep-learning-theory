---
type: assumption
summary: The labels are the network output plus independent Gaussian noise of variance one over the inverse temperature, so the negative log-likelihood is the inverse temperature times half the squared error.
axis: objective
source: "[[bassetti2025feature]]"
locator: "Section 2.3"
review: draft
---

The likelihood of the labels given the outputs of the network is Gaussian. For $n$ training examples with outputs $f(x_i;\theta)$, labels $y_i$, and an inverse temperature $\beta > 0$,

$$\mathcal{L}(y_{1:n} \mid f, \beta) \propto \exp\left(-\frac{\beta}{2}\sum_{i=1}^{n}\bigl\lVert f(x_i;\theta) - y_i\bigr\rVert^2\right),$$

equivalently $y_i = f(x_i;\theta) + \varepsilon_i$ with $\varepsilon_i \sim \mathcal{N}(0, \beta^{-1} I)$ independent across examples. The negative log-likelihood is therefore $\beta$ times half the squared error.

> [!notation]
> - $\beta$ — the inverse temperature: the precision of the Gaussian likelihood, the inverse of the variance of the label noise.
> - $\varepsilon_i$ — the label noise on example $i$: the deviation of the label from the network's output.

```quote
Note that, training the network with a quadratic loss function is equivalent to consider a Gaussian likelihood in the Bayesian setting, that is

$$\mathcal{L}(\mathbf{y}_{1:P}|\mathbf{s}_{1:P},\beta)\propto e^{-\frac{\beta}{2}\|\mathbf{s}_{1:P}-\mathbf{y}_{1:P}\|^{2}}.$$

Note that in this case

$$\mathbf{y}^{\mu}=\mathbf{S}^{\mu}+\bm{\epsilon}^{\mu}=f_{\theta}(\mathbf{x}^{\mu})+\bm{\epsilon}^{\mu}\quad\bm{\epsilon}^{\mu}\stackrel{{\scriptstyle iid}}{{\sim}}\mathcal{N}(0,\beta^{-1}\mathbb{1}_{D}).$$
```

## Remarks

- The inverse temperature plays two roles: it is the precision of the noise and the factor by which the likelihood outweighs the prior. The source writes it as `\beta` and treats it as the inverse temperature (Section 2.3).
- At $\beta \to \infty$ the likelihood forces the outputs to match the labels: [[zavatoneveth2022representation]] say that this low-temperature limit enforces the interpolation constraint (Section 2.1), and [[li2021statistical]] that at zero temperature the error term enforces minimization of the training error (Section II.1).
- This is the objective in the Bayesian sense: the quantity that enters the posterior, not a loss that an optimizer minimizes. A statement about the posterior predictive names it in `assumes`.