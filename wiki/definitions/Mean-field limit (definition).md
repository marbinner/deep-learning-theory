---
type: definition
kind: object
summary: The limit of the empirical distribution of a two-layer network's neurons as the width grows, together with the function that the distribution computes.
source: "[[mei2018mean]]"
locator: "Section 1, Eqs. (1) and (5)"
review: draft
---

The **mean-field limit** of a two-layer network is the limit of the empirical distribution of its neurons as the width grows, together with the function that this distribution computes.

Let the network have $m$ neurons with parameters $\theta_j \in \mathbb{R}^D$, and let neuron $j$ output $\upsilon(x;\theta_j)$ on input $x$. The network computes

$$f_m(x;\theta_1,\dots,\theta_m)=\frac{1}{m}\sum_{j=1}^{m}\upsilon(x;\theta_j) ,$$

and its empirical distribution of neurons is

$$\hat\rho_m=\frac{1}{m}\sum_{j=1}^{m}\delta_{\theta_j} .$$

For a probability distribution $\rho$ on the parameter space, define the mean-field network

$$f_\rho(x)=\int \upsilon(x;\theta)\,\rho(\mathrm{d}\theta) .$$

The mean-field limit is the pair $(\rho,f_\rho)$ obtained as $m\to\infty$ along a sequence for which $\hat\rho_m$ converges weakly to $\rho$. The width $m$ is the number of neurons; the distribution $\rho$ describes their parameters.

> [!notation]
> - $D$ — the dimension of the parameter of one neuron.
> - $\upsilon(x;\theta)$ — the output of one neuron with parameters $\theta$ on input $x$.
> - $\rho$ — a probability distribution on the parameter space.
> - $\hat\rho_m$ — the empirical distribution of the $m$ neurons.
> - $\delta_{\theta_j}$ — the point mass at $\theta_j$.

## Remarks

The source writes the unit as `σ_*`, the number of neurons as `N`, and the parameter dimension as `D`. The model in the source also allows the neuron to have an output weight and an offset; they are part of $\theta$.

The same construction applies to a one-hidden-layer network whose unit has an output weight and a feature vector as its parameters ([[rotskoff2022trainability]], Section 1.1). The distribution is over the full parameter of a unit, not only over the weights of its hidden layer.