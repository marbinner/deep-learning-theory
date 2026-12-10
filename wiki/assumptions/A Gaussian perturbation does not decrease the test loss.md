---
type: assumption
summary: A Gaussian perturbation of the parameters does not decrease the test loss, so the parameters are at a point where adding noise cannot help.
axis: objective
source: "[[foret2021sharpness]]"
locator: "Appendix A.1, Theorem 2"
review: draft
---

For the parameter vector $\theta$ at which the bound is stated, the test loss does not decrease under a Gaussian perturbation of the parameters of standard deviation $\rho$:

$$L_{\mathcal{D}}(\theta) \le \mathbb{E}_{\xi \sim \mathcal{N}(0, \rho)}\bigl[L_{\mathcal{D}}(\theta + \xi)\bigr].$$

> [!notation]
> - $\rho$ — the radius of the neighbourhood over which the training loss is maximised, and the standard deviation of the Gaussian perturbation.
> - $\xi$ — one draw of the Gaussian perturbation, distributed as $\mathcal{N}(0, \rho)$.

```quote
where $n=|\mathcal{S}|$, $k$ is the number of parameters and we assumed $L_{\mathscr{D}}(\bm{w})\leq\mathbb{E}_{\epsilon_{i}\sim{\mathcal{N}}(0,\rho)}[L_{\mathscr{D}}(\bm{w}+\bm{\epsilon})]$.

The condition $L_{\mathscr{D}}(\bm{w})\leq\mathbb{E}_{\epsilon_{i}\sim{\mathcal{N}}(0,\rho)}[L_{\mathscr{D}}(\bm{w}+\bm{\epsilon})]$ means that adding Gaussian perturbation should not decrease the test error. This is expected to hold in practice for the final solution but does not necessarily hold for any $\bm{w}$.
```

## Remarks

- The condition says the parameters are not at a point where noise would help, which the paper expects of a final trained solution but not of an arbitrary parameter vector.
- The paper says the condition is expected to hold in practice for the final solution but does not necessarily hold for any parameter vector; it is an assumption of the bound, not a property the bound proves.
- The bound of [[A generalization bound bounds the test loss by the neighbourhood training loss]] states this condition alongside the other assumptions of its PAC-Bayes proof; without it the bound does not hold.