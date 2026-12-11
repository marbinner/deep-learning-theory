---
type: definition
kind: object
summary: "The distribution that weights a configuration by the exponential of minus its energy over the temperature, the ensemble of trained networks in a learning problem."
source: "[[grant2023statistical]]"
locator: "Section I.3.3, Eq. (23)"
uses: ["[[Partition function]]"]
review: draft
---

A **Boltzmann-Gibbs measure**, or Gibbs measure, at inverse temperature $\beta$ on a set of configurations is the probability distribution whose density at a configuration $s$ is

$$\frac{\varrho_0(s)\,\exp\left(-\beta\,\mathcal{E}(s)\right)}{Z(\beta)},$$

where $\mathcal{E}(s)$ is the energy of $s$, $\varrho_0$ is a reference density on the configurations and $Z$ is the [[partition function]]. At $\beta=0$ it is the reference density, and as $\beta$ grows it concentrates on the configurations of low energy.

In a learning problem the configurations are the parameters $\theta\in\mathbb{R}^{p}$ of a model, the reference density is the prior density over them, and the energy is the training error of the $n$ examples times their number. The density of the measure is then proportional to

$$\varrho_0(\theta)\,\exp\left(-\beta\,n\hat R(\theta)\right),$$

and the measure is the ensemble of trained networks: at $\beta=1$, with the loss the negative log-likelihood, it is the posterior distribution that [[Bayesian inference]] gives the parameters, and for another $\beta$ it is the same posterior at another temperature (source, Sections I.3.3 and I.4).

```quote
In the ensemble description, the ensemble of all possible networks is described by the prior density $\rho_{0}(W)$, and the ensemble of trained networks is described by the posterior density $\rho_{m}(\vec{W})$ :

$$\rho_{m}(\vec{W})=\frac{1}{Z_{m}}\rho_{0}(\vec{W})\exp\left(-\beta mE_{L}(\vec{W})\right)$$

(23)

The equation for $\rho_{m}(\vec{W})$ takes the form of a Gibbs distribution.
In comparison to statistical physics, the noise control parameter $\beta$ plays the role of the inverse temperature and the learning error plays the role of an energy function; the latter is extensive in the sample size $m$ as opposed to the dimensionality of the configuration space.
Note that $\int d\vec{W}\rho_{m}(\vec{W})=1$, and that the partition function $Z_{m}$ provides the normalization factor. Note also that this distribution arises without invoking specific algorithms for using $E_{L}(\vec{W})$ to explore the configuration space $\{\vec{W}\}$.
```

> [!notation]
> - $\beta_0$ — the effective inverse temperature that the noise in the examples sets in the source's linear example, $1/(2\sigma_\eta^2)$.

## Remarks

- The source writes the number of examples `m`, the parameters `W`, the prior `\rho_0`, the posterior `\rho_m`, the training error `E_L` and the partition function `Z_m`; this note writes them $n$, $\theta$, $\varrho_0$, "the density of the measure", $\hat R$ and $Z_n$, because $m$ is the width of a network and $W$ the weight matrix of a layer in this wiki.
- The measure is not an algorithm. The source notes that the distribution arises without invoking a particular procedure for exploring the configuration space (Section I.3.3); which configurations a training run visits is a separate question, and [[Langevin dynamics]] is the dynamics whose stationary distribution is a Gibbs measure.
- The temperature is a parameter of the ensemble: the source calls $\beta$ the noise control parameter and the inverse temperature (Section I.3.3). In its linear example the loss is the squared error and not the negative log-likelihood, and the noise in the examples sets an effective inverse temperature $\beta_0=1/(2\sigma_\eta^2)$: for $\beta$ below it the data is underfit, and for $\beta$ above it the generalization error rises and the data is overfit (Section I.5).
- The energy of the learning problem is extensive in the number of examples, and the source says so in the passage quoted above; the ensembles of this wiki are over parameters, and [[free energy density]] divides the logarithm of the partition function by the number of parameters.