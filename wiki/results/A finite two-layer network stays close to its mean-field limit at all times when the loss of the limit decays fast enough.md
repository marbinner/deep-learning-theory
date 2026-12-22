---
type: result
summary: If the square root of the loss of the mean-field limit is integrable over all time, a two-layer network of finite width computes nearly the same function as the limit at every training time.
rigor: proved
kind: theorem
provenance: published
source: "[[glasgow2026uniform]]"
locator: "Section 4.1, Theorem 2 and Corollary 6; Section 1, Theorem 1"
assumes: ["[[Mean-field loss whose square root is integrable over all time]]", "[[Average of smooth units of a linear function with no output weights]]", "[[Sub-Gaussian inputs of mean squared norm d with labels of bounded second moment]]", "[[Independent initial neurons with bounded support]]", "[[Gradient flow (definition)]]", "[[Squared loss]]", "[[At least as many hidden units as input dimension]]"]
uses: ["[[Mean-field limit (definition)]]", "[[Wasserstein gradient flow]]"]
models: ["[[Two-layer network]]"]
about: ["[[Mean-field limit]]"]
review: draft
---

Train a two-layer network that is an [[Average of smooth units of a linear function with no output weights|average of $m$ smooth units with no output weights]] by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] over the whole data distribution, from [[Independent initial neurons with bounded support|independent neurons drawn from a distribution $\rho_0$ of bounded support]], on [[Sub-Gaussian inputs of mean squared norm d with labels of bounded second moment|sub-Gaussian data]]. Let $\hat\rho_t$ be the empirical distribution of its neurons at time $t$, let $f_{\hat\rho_t}$ be the function it computes, and let $\rho_t$ be the [[Mean-field limit (definition)|mean-field limit]] started from $\rho_0$, with excess loss $\mathcal{L}_t$. Suppose that [[Mean-field loss whose square root is integrable over all time|the integral $J$ of $\sqrt{\mathcal{L}_t}$ over all time is finite]], and that the [[At least as many hidden units as input dimension|width is at least the input dimension]], $m\geq d$.

Then, with a probability over the initial neurons that tends to one as a power of $m$, the following bounds hold **at every time $t\geq0$ at once**:

$$\lVert f_{\hat\rho_t}-f_{\rho_t}\rVert_{L_2}^2\leq \mathrm{e}^{4C_{\mathrm{reg}}J}\,P_1\left(\frac dm\right)^{1/3},$$

and, if $J'=\int_0^\infty t^2\sqrt{\mathcal{L}_t}\,\mathrm{d}t$ is finite too,

$$\lVert f_{\hat\rho_t}-f_{\rho_t}\rVert_{L_2}^2\leq \mathrm{e}^{10C_{\mathrm{reg}}J}\,P_2\,\frac dm ,$$

where $P_1$ is a polynomial in $J$, $C_{\mathrm{reg}}$ and $\log(dm)$, and $P_2$ is one in $J$, $J'$, $C_{\mathrm{reg}}$ and $\log(dm)$.

For a loss that decays as $\mathcal{L}_t\leq\max(1,\,t+1-t_{\mathrm{b}})^{-\kappa}$ with $\kappa>2$, after a burn-in time $t_{\mathrm{b}}$, and a width above a threshold proportional to $d$ that depends on $C_{\mathrm{reg}}$, $t_{\mathrm{b}}$ and $\kappa$, the bound becomes, up to factors in $C_{\mathrm{reg}}$ and logarithms of $d$ and $m$,

$$\sup_{t\geq0}\lVert f_{\hat\rho_t}-f_{\rho_t}\rVert_{L_2}^2\leq\left(\frac{\exp\bigl(20\,C_{\mathrm{reg}}(t_{\mathrm{b}}+\tfrac{\kappa}{\kappa-2})\bigr)\,d}{m}\right)^{\min(\kappa,6)/6} .$$

The source proves a more general bound in which the network is trained by gradient descent with a small step on a sample. Its error, again at every time, also contains powers of the step size and of $\sqrt{d/n}$, up to logarithms.

> [!notation]
> - $\hat\rho_t$ — the empirical distribution of the $m$ neurons of the network at training time $t$.
> - $\rho_0$ — the distribution from which the neurons are drawn at initialization.
> - $J'$ — the integral of $t^2\sqrt{\mathcal{L}_t}$ over all training times, finite if the loss decays faster than $t^{-6}$.
> - $P_1$, $P_2$ — the polynomial factors of the two bounds.

```quote
Then with probability $1-m^{-\Theta(1)}$ over the initial sample of neurons, [...] A key implication of this theorem is that whenever the mean-field dynamics has a convergence rate faster than $1/t^{2}$ (possibly after a burn-in time of order $O(\log(d))$), we can attain a loss of $\epsilon$ in a network with only $\text{poly}(d/\epsilon)$ neurons.
```

## Proof

In the source, Sections 3 and 4.3, in two parts. Each neuron of the network is coupled with a copy that follows the mean-field flow from the same start. The difference obeys a linear equation with a part that can grow and a part that damps it. The growing part is at most a constant times $\sqrt{\mathcal{L}_t}$, so its integral over all time is controlled by $J$, and the usual exponential of the training time becomes the exponential of $J$. This controls the network up to a time that is a small power of $m$. By then the loss of the limit is small, and so is that of the network. The loss of the network cannot increase afterwards, so both functions stay close to the target and hence to each other.

## Remarks

- **How long it holds.** All training times, under a condition on the loss of the limit that is assumed and not proved. The bound of [[SGD converges to the distributional dynamics of a two-layer network]] needs no such condition, but it grows exponentially with the training time.
- At late times the two functions are close because both have reached the target, and not because the network keeps following the path of the limit. The neurons themselves may drift apart, and the source gives an example of why no bound on their distance is to be expected (Section 3).
- **What it costs.** The bound is exponential in $J$, and $J$ is at least of the order of the time that the loss spends on a plateau. The width needed is polynomial in $d$ when the plateau lasts a time of order $\log d$. The source names long plateaus and slow decay as the open cases (Section 6).
- At the critical power $\kappa=2$, where $J$ is infinite, the source has a bound uniform in time with the smaller exponent $1/(3+5C_{\mathrm{reg}})$ (Remark 6).
- The source compares its theorem with an earlier one of Chen and coauthors that takes the width to infinity first and the time second. Its own bound is for a finite width at all times (Remark 4).
