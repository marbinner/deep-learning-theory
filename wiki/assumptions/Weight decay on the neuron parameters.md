---
type: assumption
summary: The measure-valued risk includes an l2 penalty on the neuron parameters whose strength is positive.
axis: objective
source: "[[chizat2022mean]]"
locator: "Section 5.1, Eq. (21)"
models: ["[[Two-layer network]]"]
review: draft
---

The measure-valued risk includes a ridge penalty on the parameter $\theta$ of each neuron,

$$\frac{\lambda}{2}\int_{\mathbb{R}^D}\lVert\theta\rVert^2\,\rho(\mathrm{d}\theta),$$

with strength $\lambda>0$. For an empirical distribution $\rho=\frac1m\sum_{i=1}^m\delta_{\theta_i}$ this is the weight-decay penalty $\frac{\lambda}{2m}\sum_i\lVert\theta_i\rVert^2$ of a two-layer network.

> [!notation]
> - $\rho$ — the distribution of neuron parameters.
> - $D$ — the dimension of the parameter space of one neuron.
> - $\delta$ — the Dirac point mass at a neuron parameter.

```quote
Consider a input/output data distribution $(z,y)\sim\mathcal{D}\in\mathcal{P}(\mathbb{R}^{n}\times\mathbb{R})$, a loss function $\ell:\mathbb{R}^{2}\to\mathbb{R}_{+}$, a “feature function” $\Phi(z,x)\in\mathcal{C}(\mathbb{R}^{n}\times\mathbb{R}^{d})$ and let

$$G(\mu)\coloneqq\mathbf{E}_{(z,y)\sim\mathcal{D}}\,\ell\Big(y,\int\Phi(z,x)\mathrm{d}\mu(x)\Big)+\frac{\lambda}{2}\int\|x\|^{2}\mathrm{d}\mu(x)$$

(21)

where $\lambda>0$ is regularization parameter.
```

## Remarks

- The source writes the distribution as `\mu`, the neuron parameter as `x`, the input as `z`, and the feature as `\Phi`. The quote is the whole risk of Eq. (21), of which this note states only the penalty term; the loss and feature are the subject of [[Squared loss]], [[Logistic loss]] and [[Bounded smooth feature map]] in the two-layer case.
- The penalty makes the sublevel sets of the objective tight and provides the confinement behind the explicit log-Sobolev constants of [[chizat2022mean]], Proposition 5.1. In [[hu2021mean]] the same Gaussian penalty can enter through the reference potential $\theta\mapsto\frac12\lVert\theta\rVert^2$ instead (Remark 2.6).
