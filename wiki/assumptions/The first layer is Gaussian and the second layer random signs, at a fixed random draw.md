---
type: assumption
summary: The first-layer weights of a two-layer network start from a centred Gaussian and the second-layer weights from random signs, at the Xavier scales; the analysis is of the inner maximization at that draw, the initial phase of training.
axis: initialization
source: "[[deng2020understanding]]"
locator: "Section 2, Setup"
review: draft
---

The weight vector $w_j$ of every unit $j$ of the one hidden layer of a [[Two-layer network (definition)|two-layer network]] of width $m$ is drawn independently from the $d$-dimensional centred Gaussian with covariance $\kappa^{2} I$, and the output weight $a_j$ of that unit independently takes each of the two values $\pm\gamma$ with probability $1/2$, where $0 < \kappa \le 1$ controls the magnitude of the initialization; the paper takes the Xavier scales $\kappa = d^{-1/2}$ and $\gamma = m^{-1/2}$. The weights are studied at this draw, and the source calls this the initial phase of adversarial training: its analysis reads the dynamics of finding adversaries while the weights are still at their initialization, and the source's Conclusions say the landscape becomes very complicated in the later phase of training, where using a first-order method is possible to result in a cyclic dynamic (Remark 1 and Conclusions of the source).

```quote
${\bm{w}}_{r}$’s are i.i.d drawn from $d$-dimensional Gaussian ${\mathcal{N}}(0,\kappa^{2}I)$, where $0<\kappa\le 1$ controls the magnitude of initialization. [...] $a_{r}$’s are i.i.d drawn from Bernoulli distribution, which take $\pm\gamma$ with $1/2$ probability. [...] we will take the parameters according to Xavier initialization, which means $\kappa=d^{-1/2}$ and $\gamma=m^{-1/2}$.
```

> [!notation]
> - $\kappa$ — the standard deviation of one coordinate of a first-layer weight.
> - $\gamma$ — the magnitude of an output weight, which is $\pm\gamma$ with equal probability.

## Remarks

- The condition fixes the weights and leaves the input and the label to the distribution they are drawn from; the source's fourth setting is that the start of the ascent is drawn from the uniform distribution over the ball ([[The start of the ascent is uniform in the ball]]), and its third that the residual between the label and the output of the network stays between two positive constants on the whole perturbation ball ([[The residual between the label and the output stays between two positive constants]]).
- [[Gaussian first layer with a fixed second layer of random signs]] is the same draw with the first layer trained; this one keeps both layers at their initial values, which is what the source's analysis needs.
- [[Random sign initialization of the two-layer network]] takes the entries of the first layer to be uniform on $\{\pm 1/\sqrt{d}\}$ rather than Gaussian.