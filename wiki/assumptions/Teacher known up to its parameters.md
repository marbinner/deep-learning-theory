---
type: assumption
summary: The labels come from a network of a stated architecture with parameters drawn from a stated prior, and the learner knows the architecture, the prior and the noise but not the parameters.
axis: target
source: "[[maillard2024bayes]]"
locator: "Section 2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The labels are $y_i = f^\star(x_i) + \varepsilon_i$, where the target $f^\star$ is the function computed by a network with $m$ hidden units and activation $\varphi$ whose parameters $\theta^\star$ are drawn from a stated prior, and $\varepsilon_i$ is noise of a stated law. The learner knows the architecture, the activation, the prior of $\theta^\star$ and the law of the noise, and knows neither $\theta^\star$ nor any other parameter of the problem. The posterior of the parameters given the training set $\mathcal{D}$ is then

$$\mathbb{P}(\theta \mid \mathcal{D}) = \frac{1}{Z} \, \mathbb{P}(\theta) \, \mathbb{P}(y \mid \theta, X),$$

with $\mathbb{P}(\theta)$ the prior, $\mathbb{P}(y \mid \theta, X)$ the likelihood of the labels given the parameters and the training inputs, and $Z$ the normalizing constant of the posterior: the marginal likelihood of the training set.

> [!notation]
> - $\theta^\star$ — the parameters of the target function, drawn from the prior.
> - $\varepsilon$ — the label noise.
> - $\Delta$ — the variance of the noise that each hidden unit of the teacher adds to its output.
> - $Z$ — the marginal likelihood or evidence, the probability of the training set under the prior.

```quote
Crucially, we assume we know the form of the (stochastic) target function $f_{\mathbf{W}^{*}}(\cdot)$ (i.e. the value of $m$, $\Delta$, and the form of eq. (2), including the fact that the activation function is quadratic) but we do not know the realization of neither the teacher weights $\mathbf{W}^{*}=(\mathbf{w}^{\star}_{1},\cdots,\mathbf{w}^{\star}_{m})$ nor the noise $\mathbf{z}_{i}$. [...] We then draw i.i.d. $d$-dimensional teacher-weight vectors $(\mathbf{w}_{k}^{*})_{k=1}^{m}\overset{\mathrm{i.i.d.}}{\sim}\mathcal{N}(0,\mathrm{I}_{d})$, and noise $(\mathbf{z}_{i})_{i=1}^{n}\overset{\mathrm{i.i.d.}}{\sim}\mathcal{N}(0,\mathrm{I}_{m})$. Finally, the output labels $(y_{i})_{i=1}^{n}$ are obtained by a one-hidden layer teacher network with $m$ hidden units and quadratic activation:
```

## Remarks

- What the condition asks of the prior is that it is correct: the teacher is drawn from the distribution the learner assumes. A statement under it is about a learner that is told the distribution of the answer and knows only the answer.
- The source states this for a one-hidden-layer teacher with a quadratic activation, Gaussian inputs and additive Gaussian noise on each hidden unit, and the noiseless case is $\Delta = 0$. It lists in Section 6 the restrictions to Gaussian inputs, to independent random teacher weights, to a quadratic activation and to a single hidden layer as the limits of the setting.
- It is the target half of the [[bayes-optimal setting]]; the algorithm half says which estimator is measured.