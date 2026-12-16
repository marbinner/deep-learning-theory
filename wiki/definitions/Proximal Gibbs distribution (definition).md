---
type: definition
kind: object
axis: algorithm
summary: "The Gibbs distribution whose potential is the negative functional derivative of the risk, rescaled by the entropy weight: the distribution the mean-field Langevin dynamics is built around."
source: "[[nitanda2022convex]]"
locator: "Definition 1"
review: draft
---

The **proximal Gibbs distribution** $s_q$ of a density $q$ is the Gibbs distribution whose potential is the negative functional derivative of the risk $F$ at $q$, divided by the entropy weight $\lambda$:

$$s_q(\theta) = \frac{\exp\left(-\frac{1}{\lambda}\,\frac{\delta F}{\delta q}(q)(\theta)\right)}{Z(q)},$$

where $Z(q)$ is the normalization constant. At the optimum $q_\star$ the source's equation (15) says the proximal Gibbs distribution coincides with the minimizer: $q_\star = s_{q_\star}$. The nonlinear Fokker–Planck equation of the dynamics is then written as a gradient flow with the ratio $q_t/s_{q_t}$ inside a logarithm, which is what the convergence analysis rests on ([[nitanda2022convex]], Eq. (9)). The source writes it as `p_q`; this wiki reserves `p` for a probability, so the note writes it as `s_q`.

> [!notation]
> - $q$ — the density of the parameter distribution of the mean-field network, the variable the dynamics moves; the source writes it `q`.
> - $F$ — the convex risk of the mean-field network as a functional of the density; the source writes the risk as `F`.
> - $s_q$ — the proximal Gibbs distribution of the density $q$: a function of the density and of the parameter, built from the functional derivative of the risk at $q$.
> - $Z$ — the normalization constant of $s_q$, finite under the smoothness and convexity condition the dynamics is stated under.
> - $\delta$ — the variation of the risk with respect to the density: $\delta F/\delta q$ is the functional derivative of the risk $F$ at the density $q$, a function of the density and of the parameter; the source writes it `\delta F/\delta q`.

```quote
#### Definition 1 (Proximal Gibbs distribution) .

We define $p_{q}(\theta)$ to be the Gibbs distribution with potential function $-\lambda^{-1}\delta F(q)/\delta q$, i.e.,

$$p_{q}(\theta)=\frac{\exp\left(-\frac{1}{\lambda}\frac{\delta F(q)}{\delta q}(\theta)\right)}{Z(q)},$$

(5)

where $Z(q)$ is the normalization constant.
```

## Remarks

- The name is the source's: the distribution is the Gibbs distribution of the potential $-\lambda^{-1}\,\delta F(q)/\delta q$, and Proposition 1 of the source identifies it as the minimizer of a proximal problem around $q$, in which the entropy-regularized objective is linearized at $q$ and the entropy term is kept ([[nitanda2022convex]], Section 2.1 and Proposition 1).
- Whether $s_q$ is integrable at all is part of the smoothness condition the dynamics is stated under, which requires $|Z(q)| < \infty$; the log-Sobolev inequality the analysis assumes then bounds how far $q$ can be from $s_q$ in KL divergence.