---
type: result
summary: With isotropic gradient noise and a small noise scale, the stationary distribution of SGD is Gibbs–Boltzmann, and its Laplace approximation favours wider minima more strongly as the noise scale rises.
rigor: heuristic
provenance: published
source: "[[jastrzebski2018three]]"
locator: "Section 2.3, Eqs. (10)–(12)"
assumes: ["[[Isotropic gradient covariance]]", "[[Small noise scale]]", "[[Loss that grows without bound at infinity]]", "[[Stochastic gradient descent (definition)]]", "[[Small constant learning rate]]", "[[Infinite training time]]"]
independent-of: [target, architecture, initialization]
shows: ["[[Flatness (definition)]]"]
uses: ["[[Noise scale of stochastic gradient descent]]"]
about: ["[[Implicit regularization of SGD]]"]
review: draft
---

Let the covariance of the per-example gradient be isotropic, $\sigma^{2}$ times the identity, with $\sigma$ a constant, and let the noise scale be small. The stationary distribution of the stochastic differential equation that [[Stochastic gradient descent (definition)|stochastic gradient descent]] discretizes is then proportional to $\exp(-\mathcal{L}(\theta)/(2T))$, with temperature

$$T = \frac{\eta \sigma^{2}}{B}.$$

For two minima with losses $\mathcal{L}_1$ and $\mathcal{L}_2$ and Hessians $H_1$ and $H_2$, the Laplace approximation around each gives the ratio of the probabilities $q_1$ and $q_2$ that SGD ends in them:

$$\frac{q_1}{q_2} = \sqrt{\frac{\det H_2}{\det H_1}} \, \exp\left( \frac{\mathcal{L}_2 - \mathcal{L}_1}{2T} \right).$$

The first factor is the ratio of the volumes of the two basins, which the widths of the minima set; a higher temperature makes the width more important relative to the depth, so wider minima are favoured at a higher noise scale.

> [!notation]
> - $q$ — the probability that SGD ends in one of the two minima.
> - $T$ — the temperature of the Gibbs–Boltzmann distribution.

```quote
We consider a setup with two minima, $A$ and $B$, and ask which region SGD will most likely end up in. Starting from the equilibrium distribution in equation (10), we now consider the ratio of the probabilities $p_{A}$, $p_{B}$ of ending up in minima $A,B$, respectively. We characterize the two minimia regions by the loss values, $L_{A}$ and $L_{B}$, and the Hessians $\mathbf{H}_{A}$ and $\mathbf{H}_{B}$, respectively. We take a Laplace [...] around each minimum to evaluate the integral of the Gibbs-Boltzmann distribution around each minimum, giving the ratio of probabilities, in the limit of small temperature, [...] The first term in (12) is the ratio of the Hessian determinants, and is set by the width (volume) of the two minima. The second term is an exponent of the difference in the loss values divided by the temperature. We see that a higher temperature decreases the influence of the exponent, so that the width of a minimum becomes more important relative to its depth, with wider minima favoured by a higher temperature. For a given $\sigma$, the temperature is controlled by the ratio of learning rate to batch size.
```

## Derivation

The source derives the stationary distribution in Section 2.3 from the stochastic differential equation (5) with an isotropic covariance, whose equilibrium is the Gibbs–Boltzmann distribution (10) with the temperature (11). The ratio of the probabilities of two minima is then the integral of that distribution over each basin, evaluated by the Laplace approximation in the limit of small temperature, which gives Equation (12).

## Remarks

- The source writes the losses as `L_A` and `L_B`, and the probabilities as `p_A` and `p_B`; they are $\mathcal{L}_1$, $\mathcal{L}_2$ and $q_1$, $q_2$ here, with the two minima in the same order.
- The two factors have different roles: the determinant ratio depends only on the curvature of the two minima, while the exponential depends on their depths and on the temperature. At a low temperature the depth dominates, and at a high temperature the width does.
- The statement is about the probability of ending in one basin in the limit of infinite time and small noise scale. It does not say that a finite run reaches the wider minimum, and the source's experiments measure the width of the endpoint of finite runs.
