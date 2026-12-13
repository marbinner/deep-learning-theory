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

```quote
In a two-layers neural network, this dependence is modeled as

$$\hat{y}({\bm{x}};{\bm{\theta}})=\frac{1}{N}\sum_{i=1}^{N}\sigma_{*}({\bm{x}};{\bm{\theta}}_{i})\,$$

(1)

Here $N$ is the number of hidden units (neurons), [...]

[...] Notice that $R_{N}({\bm{\theta}})$ only depends on ${\bm{\theta}}_{1},\dots,{\bm{\theta}}_{N}$ through their empirical distribution $\hat{\rho}^{(N)}=N^{-1}\sum_{i=1}^{N}\delta_{{\bm{\theta}}_{i}}$. This suggests to consider a risk function defined for $\rho\in\mathscrsfs{P}({\mathbb{R}}^{D})$ (we denote by $\mathscrsfs{P}(\Omega)$ the space of probability distributions on $\Omega$):

$$R(\rho)\!=\!R_{\#}\!+\!2\!\int\!V({\bm{\theta}})\;\rho({\rm d}{\bm{\theta}})\!+\!\int\!U({\bm{\theta}}_{1},{\bm{\theta}}_{2})\;\rho({\rm d}{\bm{\theta}}_{1})\,\rho({\rm d}{\bm{\theta}}_{2})\,.$$ (5)
```

> [!notation]
> - $D$ — the dimension of the parameter of one neuron.
> - $\upsilon(x;\theta)$ — the output of one neuron with parameters $\theta$ on input $x$.
> - $\rho$ — a probability distribution on the parameter space.
> - $\hat\rho_m$ — the empirical distribution of the $m$ neurons.
> - $\delta_{\theta_j}$ — the point mass at $\theta_j$.
> - $c$ — the output weight of one unit of the network of [[rotskoff2022trainability]], Section 1.1.
> - $\boldsymbol{z}$ — the feature vector of one unit of the network of [[rotskoff2022trainability]], Section 1.1.

## Remarks

The source writes the unit as `σ_*`, the number of neurons as `N`, and the parameter dimension as `D`. The model in the source also allows the neuron to have an output weight and an offset; they are part of $\theta$.

The same construction applies to a one-hidden-layer network whose unit has an output weight and a feature vector as its parameters: in that paper the parameter of one unit is $\theta=(c,\boldsymbol{z})$, the output weight $c$ together with the feature $\boldsymbol{z}$ ([[rotskoff2022trainability]], Section 1.1).