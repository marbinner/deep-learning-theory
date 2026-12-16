---
type: result
summary: For a fixed prediction space, any choice of loss space is exactly a timestep-weighted squared loss on the same prediction error, so all loss spaces have the same Bayes-optimal predictor.
rigor: proved
kind: proposition
provenance: published
source: "[[kim2026analyzing]]"
locator: "Proposition 1"
about: ["[[Flow matching]]", "[[Diffusion models]]"]
assumes: ["[[Linear interpolation between data and noise]]", "[[Squared loss]]"]
independent-of: [architecture, initialization, algorithm, regime]
architectures: ["[[Diffusion models]]"]
review: draft
---

Under [[Linear interpolation between data and noise]], fix a prediction space $u \in \{x, \varepsilon, v\}$, so that the network directly outputs $u_\theta(z_t,t)$. For any loss space $s \in \{x, \varepsilon, v\}$, let $s_\theta(z_t,t)$ be the quantity obtained from $u_\theta(z_t,t)$ by the algebraic conversion that holds for the true quantities at $(z_t,t)$. Then there are a slope $a_{s\mid u}(t) \neq 0$ depending only on $t$ and an intercept $c_{s\mid u}(z_t,t)$ independent of $\theta$ such that

$$s_\theta(z_t,t) - s = a_{s\mid u}(t)\bigl(u_\theta(z_t,t) - u\bigr),$$

and therefore the squared loss in $s$-space is

$$\mathcal{L}_{s\mid u}(\theta) = \mathbb{E}\bigl[\omega_{s\mid u}(t)\lVert u_\theta(z_t,t)-u\rVert^2\bigr], \qquad \omega_{s\mid u}(t)=a_{s\mid u}(t)^2>0.$$

Since $\omega_{s\mid u}$ does not depend on $\theta$, every loss space $s$ has the same Bayes-optimal predictor $u^\star(z_t,t)=\mathbb{E}[u\mid z_t,t]$.

> [!notation]
> - $u$ — the prediction-space target, one of clean data, noise or velocity.
> - $s$ — the loss space; its algebraically converted prediction is written with subscript $\theta$ in the text.
> - $a_{s\mid u}(t)$ — the time-dependent nonzero slope relating the loss-space target to the prediction-space target.
> - $c_{s\mid u}(z_t,t)$ — the intercept of that affine relation, independent of the parameters.
> - $\omega_{s\mid u}(t)$ — the induced timestep weight, equal to the squared slope.

```quote
Consequently, the residuals obey the pointwise scaling identity

$$s_{\theta}(z_{t},t)-s\;=\;a_{s\mid u}(t)\,\big(u_{\theta}(z_{t},t)-u\big)$$

(4)

and hence the squared loss in $s$-space is exactly a weighted squared loss in the direct output $u$-space:

$\displaystyle\mathcal{L}_{s\mid u}(\theta)$
$\displaystyle\;:=\;\mathbb{E}\big[\|s_{\theta}(z_{t},t)-s\|^{2}\big]$
$\displaystyle\;=\;\mathbb{E}\Big[w_{s\mid u}(t)\,\|u_{\theta}(z_{t},t)-u\|^{2}\Big],$

(5)

where $w_{s\mid u}(t):=a_{s\mid u}(t)^{2}>0$.
Since $w_{s\mid u}$ does not depend on $\theta$, the Bayes-optimal predictor $u^{\star}(z_{t},t)=\mathbb{E}[u\mid z_{t},t]$ is the same for all loss spaces $s$.
```

## Proof

The source proves the affine relation by solving the linear system among $(x,\varepsilon,v)$ at fixed $(z_t,t)$ and substituting $u_\theta$ for $u$; squaring gives the weighted loss (Appendix A.1, proof of Proposition 1). Equivalently, the claim follows from completing the square in the squared loss.

## Remarks

- The source's Table 1 gives the weights $\omega_{s\mid u}(t)$ for the linear schedule; entries can diverge at the endpoints $t=0$ and $t=1$ and are clamped in practice.
- The statement concerns a fixed prediction space. Changing the prediction space $u$ changes the Bayes-optimal predictor itself and is not covered by this equivalence.
- The source immediately notes that finite-capacity and optimization differences can still make loss spaces perform differently, despite the common Bayes-optimal predictor.
