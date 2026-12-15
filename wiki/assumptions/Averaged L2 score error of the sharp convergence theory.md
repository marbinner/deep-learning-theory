---
type: assumption
summary: The score estimate is accurate in mean squared L2 to a given error, averaged over the steps of the sampler, not at every step.
axis: algorithm
source: "[[li2024sharp]]"
locator: "Section 3.1, Assumption 1, Eq. (18)"
review: draft
---

The score estimate $\{s_t\}_{1\le t\le T}$ used at the $T$ steps of the [[Denoising diffusion sampler (definition)|denoising diffusion sampler]] has mean squared $\ell_2$ error at most $\varepsilon_{\mathrm{score}}^2$ when averaged over the steps: the mean over the $T$ steps of the expected squared distance between the estimate and the true score under the noised data distribution at that step is at most $\varepsilon_{\mathrm{score}}^2$. The source states this as Assumption 1, Eq. (18), and says both its error assumptions consider the average estimation errors over all $T$ steps.

```quote
Assumption 1. Suppose that the score function estimate $\{s_{t}\}_{1\leq t\leq T}$ obeys [...] $\displaystyle\frac{1}{T}\sum_{t=1}^{T}\mathop{\mathbb{E}}_{X\sim q_{t}}\Big[\big\|s_{t}(X)-s_{t}^{\star}(X)\big\|_{2}^{2}\Big]\leq\varepsilon_{\mathsf{score}}^{2}.$ [...] Both assumptions consider the average estimation errors over all $T$ steps.
```

> [!notation]
> - $s_t$ — the score estimate used at step $t$ of the sampler, the function that stands in for the true score $\nabla \log q_t$.
> - $s_t^\star$ — the true score at step $t$: the gradient of the log-density of the noised data distribution $q_t$.
> - $\varepsilon_{\mathrm{score}}$ — the $\ell_2$ score estimation error, averaged over the steps: the square root of the mean over the $T$ steps of the expected squared distance between the estimate and the true score. The source writes `$\varepsilon_{\mathsf{score}}$`.
> - $q_t$ — the law of the data at step $t$ of the forward chain: the distribution the score is taken under when the error is measured.

## Remarks

- This is the averaged form of the score error; [[L2-accurate score estimate]] states the same bound at every step, which is a stronger condition. The source's deterministic theory relies on the averaged form of Assumption 1 together with the averaged Jacobian error of its Assumption 2, while its stochastic theory needs only Assumption 1 (Section 3.1).
- The error is measured under the noised data distribution $q_t$ at each step, and the estimate is taken as given: the source assumes access to faithful estimates and disentangles the score learning phase from the data generation phase (Section 3.1).
