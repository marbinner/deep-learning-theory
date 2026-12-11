---
type: definition
kind: quantity
summary: "The normalizing constant of the Gibbs distribution: the integral over configurations of the exponential of minus the energy over the temperature."
source: "[[zdeborova2016statistical]]"
locator: "Section I.3.1, Eq. (25)"
review: draft
---

The **partition function** of a system with configurations $s$, energy $\mathcal{E}$ and reference density $\varrho_0$, at inverse temperature $\beta$, is

$$Z(\beta)=\int \varrho_0(s)\,\exp\left(-\beta\,\mathcal{E}(s)\right)\mathrm{d}s,$$

the constant that normalizes the distribution whose density at $s$ is proportional to $\varrho_0(s)\exp(-\beta\mathcal{E}(s))$. It is the sum, or integral, of the Boltzmann weight of every configuration, and every thermodynamic quantity of the system is a derivative of its logarithm.

For a model whose configurations are its parameters $\theta\in\mathbb{R}^p$, with a prior density $\varrho_0$ and the training error of $n$ examples as its energy, the partition function is

$$Z_n(\beta)=\int \varrho_0(\theta)\,\exp\left(-\beta\,n\hat R(\theta)\right)\mathrm{d}\theta .$$

At $\beta=1$, and with the loss equal to the negative log-likelihood, this is the evidence of the model — the marginal likelihood of the sample — so that $-\log Z_n$ is the [[Bayesian free energy]] of the sample.

```quote
Let us first establish a dictionary between statistical inference and
statistical physics.
The posterior probability (10) can be written as

$$P({\bf x}|{\bf y})=\frac{1}{Z({\bf y})}\exp{\left\{\beta\sum_{\mu=1}^{M}\log{P(y_{\mu}|\{x_{i}\}_{i\in\partial\mu})}+\beta\sum_{i=1}^{N}\log{P(x_{i})}\right\}}=\frac{1}{Z({\bf y})}\exp{-\beta{\cal H}({\bf x},{\bf y})}\,.$$

(25)

We have used the exponential form to note that it takes the form of
the Boltzmann probability distribution on variables
(discrete or continuous) with $Z$ being the partition function,
$\log{P(x_{i})}$ the local magnetic field, and $\log{P(y_{\mu}|\{x_{i}\}_{i\in\partial\mu})}$
being the interaction between variables, ${\cal H}({\bf x},{\bf y})$ being
the Hamiltonian. We also introduced the auxiliary
parameter $\beta$, that was previously $\beta=1$, and plays the role
of the
inverse temperature.
```

> [!notation]
> - $Z$ — the partition function: the normalizing constant of the Gibbs distribution.
> - $\beta$ — the inverse temperature, the parameter that multiplies the energy in the exponent. The source writes it `\beta`.
> - $\mathcal{E}$ — the energy of a configuration. The source writes the Hamiltonian `\cal H`; this note writes $\mathcal{E}$ because $H$ is the Hessian and $\mathcal{H}$ the reproducing kernel Hilbert space in this wiki.
> - $\varrho_0$ — the reference density on the configurations: the prior density over the parameters in a learning problem. The source writes no separate reference density: its prior enters the Hamiltonian as a local magnetic field `\log P(x_i)` (Section I.3.1), and [[grant2023statistical]] writes the prior density `\rho_0`.
> - $s$ — a configuration of the system: a value of the variables the distribution is over.

## Remarks

- The source's posterior is written with the likelihood and prior of an inference problem, and it names $Z$ the partition function of that posterior. Its equation (25) is the same object as the integral above, with the energy the negative log-likelihood and with $\beta$ introduced as an auxiliary parameter that equals one at the posterior.
- The energy here is the training error of $n$ examples with the factor $n$ in the exponent, as in the ensembles of trained networks of [[grant2023statistical]] (Section I.3.2); the exponent is then extensive in the number of examples rather than in the number of parameters, and $Z_n$ is the normalization of the [[Boltzmann-Gibbs measure]] over the parameters.
- In a system whose configurations are spins, $\varrho_0$ is the uniform counting measure and the integral is a sum; nothing else in the definition changes.
- The partition function is a sum of positive terms, so it is positive and finite whenever the integral converges, which this definition assumes.