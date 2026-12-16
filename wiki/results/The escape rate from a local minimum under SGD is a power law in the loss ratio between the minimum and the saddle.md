---
type: result
summary: "Under mean-square loss, decoupling, weak noise, quasi-stationarity, a single escape path, Hessian outliers and a low-dimensional dynamics, the SGD escape rate is a power law in the loss ratio to the saddle."
rigor: heuristic
provenance: published
source: "[[mori2022power]]"
locator: "Section 4, Theorem 4.7, proved in Appendix B"
assumes: ["[[Squared loss]]", "[[Decoupling of per-example losses and gradient outer products]]", "[[Small noise scale]]", "[[Batch gradient is a centered Gaussian]]", "[[Quasi-stationary distribution in the basin of a minimum]]", "[[Escape is dominated by a most probable path through a saddle]]", "[[The Hessian at the minimum has a few outlier eigenvalues]]", "[[The SGD dynamics stays in the Hessian outlier subspace]]", "[[Small constant learning rate]]", "[[The discrete update is approximated by a stochastic differential equation]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [target, architecture, initialization, regime]
uses: ["[[Escape rate from a basin]]", "[[Standard Brownian motion]]"]
quantity: ["[[Escape rate from a basin]]"]
about: ["[[Escape from minima under SGD]]"]
review: draft
---

Let the training objective $\mathcal{L}$ be a mean-square loss, and let $\theta_t$ evolve according to the diffusion approximation of SGD,
$$\mathrm{d}\theta_t=-\nabla_\theta\mathcal{L}(\theta_t)\,\mathrm{d}t+\sqrt{\frac{2\eta\mathcal{L}(\theta_t)}{B}H(\theta^\star)}\,\mathrm{d}Z_t,$$
where $H(\theta^\star)$ is the Hessian at the local minimum $\theta^\star$, $\eta$ the learning rate, $B$ the batch size, and $Z_t$ a [[Standard Brownian motion|standard Brownian motion]] in $\mathbb{R}^p$. Suppose the per-example-loss decoupling, the weak-noise limit $\eta/B\to0$, the quasi-stationary distribution, a single most probable escape path through a saddle $\theta^{\mathrm{s}}$, the Hessian outlier structure with effective dimension $n_{\mathrm{eff}}$, and the restriction of the dynamics to the outlier subspace hold. Then the [[Escape rate from a basin|escape rate]] $\kappa$ from the basin of $\theta^\star$ satisfies, as $\eta/B\to0$,
$$\kappa\sim\frac{\sqrt{h^\star\,|h^{\mathrm{s}}|}}{2\pi}\left[\frac{\mathcal{L}(\theta^{\mathrm{s}})}{\mathcal{L}(\theta^\star)}\right]^{-\left(\frac{B}{\eta h^\star}+1-\frac{n_{\mathrm{eff}}}{2}\right)},$$
where $h^\star$ is the eigenvalue of the Hessian at $\theta^\star$ along the escape path and $h^{\mathrm{s}}<0$ is the eigenvalue at the saddle along the same path.

```quote
###### Theorem 4.7.

Let the model parameter $\theta_{t}$ evolve according to the SDE in Eq. (12). Under Assumptions 4.3, 4.4, 4.5 and 4.6, the escape rate $\kappa$ asymptotically behaves as

$$\kappa\sim\frac{\sqrt{h_{e}^{*}|h_{e}^{s}|}}{2\pi}\left[\frac{L(\theta^{s})}{L(\theta^{*})}\right]^{-\left(\frac{B}{\eta h_{e}^{*}}+1-\frac{n}{2}\right)}$$ (15)

as $\eta/B\to+0$ [...]

where $\theta^{s}$ is the saddle on the MPEP, $h_{e}^{*}$ is the eigenvalue of the Hessian at $\theta^{*}$ along the MPEP, and $h_{e}^{s}$ is the negative eigenvalue of the Hessian at $\theta^{s}$ along the MPEP.
```

> [!notation]
> - $h^\star$ — the eigenvalue of the Hessian at the minimum along the escape path.
> - $h^{\mathrm{s}}$ — the negative eigenvalue of the Hessian at the saddle along the escape path.
> - $n_{\mathrm{eff}}$ — the effective dimension of the minimum: the number of nonzero outlier eigenvalues of the Hessian.

## Derivation

Under the decoupling approximation for the mean-square loss, the noise covariance is approximated as $2\mathcal{L}(\theta)H(\theta^\star)/B$ (Section 3.1, Eq. (6)). A random time change, given by the integral in time of $\mathcal{L}(\theta_t)$, turns the multiplicative-noise SDE into an additive-noise SDE on the logarithm of the loss, with diffusion matrix $2\eta H(\theta^\star)/B$ (Section 3.2, Eq. (14)). The quasi-stationary probability in the valley is a Gaussian integral whose width in each outlier direction is set by the inverse curvature, while the probability current through the saddle is evaluated by the Laplace method near the saddle. Dividing the current by the valley probability gives the displayed power of the loss ratio (Appendix B).

## Remarks

- The exponent is $B/(\eta h^\star)+1-n_{\mathrm{eff}}/2$. Because the ratio $\mathcal{L}(\theta^{\mathrm{s}})/\mathcal{L}(\theta^\star)>1$, the rate grows with $h^\star$ and with $n_{\mathrm{eff}}$, so sharper minima and minima of larger effective dimension are less stable (Section 4, after Eq. (15)).
- The source also reads the formula as a stability condition $n_{\mathrm{eff}}<2(B/(\eta h^\star)+1)$ for a minimum to be stable (Eq. (16)), and notes that a global minimum with $\mathcal{L}(\theta^\star)=0$ has vanishing noise and hence no escape in the formula.
- The paper derives the covariance formula for the mean-square loss, but argues and experiments that the proportionality of noise strength to the loss also holds for cross-entropy (Section 3.1 and Appendix D).
- The formula is tested in Section 5.3 on linear regression and on a neural network trained on MNIST, using the mean first-passage time as a proxy for the inverse escape rate.
