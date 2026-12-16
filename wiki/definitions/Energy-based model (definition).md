---
type: definition
kind: object
summary: "A probability density proportional to the exponential of minus an energy computed by a network, whose normalizing constant is generally intractable."
axis: architecture
source: "[[nijkamp2020anatomy]]"
locator: "Section 2.1, Eq. (1)"
review: draft
---

An **energy-based model** on an input space $\mathcal{X} \subseteq \mathbb{R}^d$ with parameters $\theta$ is the probability density

$$q_\theta(x) = \frac{1}{Z(\theta)} \exp\bigl(-U_\theta(x)\bigr), \qquad Z(\theta) = \int_{\mathcal{X}} \exp\bigl(-U_\theta(x)\bigr)\,\mathrm{d}x,$$

where $U_\theta : \mathcal{X} \to \mathbb{R}$ is the energy potential, a member of a parametric family, and $Z(\theta)$ is the normalizing constant, or partition function. The model is specified by the energy $U_\theta$ up to the additive constant that $Z(\theta)$ removes; in the source the energy is a convolutional network with a single output channel and weights $\theta$.

```quote
An energy-based model is a Gibbs-Boltzmann density

$\displaystyle p_{\theta}(x)=\frac{1}{Z(\theta)}\,\exp\{-U(x;\theta)\}$

(1)

over signals $x\in\mathcal{X}\subset\mathbb{R}^{N}$. The energy potential $U(x;\theta)$ belongs to a parametric family $\mathcal{U}=\{U(\cdot\;;\theta):\theta\in\Theta\}$. The intractable constant $Z(\theta)=\int_{\mathcal{X}}\exp\{-U(x;\theta)\}dx$ is never used explicitly because the potential $U(x;\theta)$ provides sufficient information for MCMC sampling. In this paper we focus our attention on energy potentials with the form

$\displaystyle U(x;\theta)=F(x;\theta)$

(2)

where $F(x;\theta)$ is a convolutional neural network with a single output channel and weights $\theta\in\mathbb{R}^{D}$.
```

> [!notation]
> - $q_\theta(x)$ — the density of the energy-based model with parameters $\theta$.
> - $U_\theta(x)$ — the energy potential, the function whose negative exponential the model density normalizes; the source writes it `U(x;θ)`.
> - $Z(\theta)$ — the normalizing constant, or partition function, of the model at parameters $\theta$.

## Remarks

- The source writes the model density as `p_θ(x)` and the input space dimension as `N`; this note writes $q_\theta$ and $d$, because `p` is the number of trainable parameters and $d$ the input dimension in the notation of the wiki.
- The source takes the energy to be a convolutional network (`F(x;θ)` in the source); the definition itself allows any parametric energy potential.
- The partition function is a [[Partition function|normalizing constant]] in the sense of statistical mechanics at inverse temperature one. Unless the integral can be computed in closed form or estimated accurately, the density is known only up to a multiplicative constant.
- Two densities with the same energy up to an additive constant are the same distribution, and their [[Score function|scores]] are equal; this is why methods that avoid the partition function can still train the model.
