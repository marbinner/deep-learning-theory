---
type: result
summary: In kernel regression without label noise, the error of each kernel eigenmode is smaller for larger eigenvalues, at every sample size, so the modes with larger eigenvalues are learned first.
rigor: heuristic
provenance: published
source: "[[canatar2021spectral]]"
locator: "Eq. (5) and Methods, modal errors"
assumes: ["[[Additive label noise with mean zero]]", "[[Squared loss]]", "[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[Noiseless labels]]"]
independent-of: [data, initialization]
shows: ["[[Spectral bias]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel regression learning curves]]"]
review: draft
---

Let the labels be noiseless, $y_i = f^\star(x_i)$, and let $\hat f_\lambda$ be the [[Kernel ridge regression (definition)|kernel ridge regression]] fit with the [[exact minimizer of the training objective|exact minimizer]] of the penalized [[Squared loss|squared loss]], under the conditions of [[The typical generalization error of kernel regression has a closed form]]. Write the risk $R$ as a sum of modal errors, $R = \sum_\rho \mu_\rho (w_\rho^\star)^2 E_\rho$, with $E_\rho$ the normalized error of the mode with eigenvalue $\mu_\rho$. Then for two modes with $\mu_\rho > \mu_{\rho'}$,

$$E_\rho < E_{\rho'} \quad \text{for every sample size } n,$$

and the relative error of mode $\rho$ falls faster with the sample size than that of mode $\rho'$. Modes with larger kernel eigenvalues are learned more rapidly as the sample grows.

```quote
One immediate observation is the spectral bias: faster rates of convergence of the error along eigenfunctions corresponding to higher eigenvalues in the noise free ($\sigma^{2}=0$) limit. The generalization error can be decomposed into a sum of modal errors $E_{g}=\sum_{\rho}\eta_{\rho}\overline{w}_{\rho}^{2}E_{\rho}$, where each normalized mode error $E_{\rho}$ represents the contribution of the mode error due to estimation of the coefficient for eigenfunction $\psi_{\rho}$ (Methods). The normalized mode errors are ordered according to their eigenvalues (Methods) [...] which implies that modes $\rho$ with large eigenvalues $\eta_{\rho}$ are learned more rapidly as $P$ increases than modes with small eigenvalues.
```

> [!notation]
> - $\rho$ — the index of the modes of the kernel, ordered by decreasing eigenvalue.
> - $E_\rho$ — the normalized error of the kernel eigenmode with eigenvalue $\mu_\rho$, divided by the target's power in it.

## Derivation

In the source, Methods: the normalized mode error is $E_\rho = \frac{1}{1-\zeta}\frac{\vartheta^2}{(\vartheta + n\mu_\rho)^2}$ with $\vartheta$ and $\zeta$ of [[The typical generalization error of kernel regression has a closed form]], and $\vartheta'(n) < 0$. Differentiating the logarithm of the ratio of two mode errors gives a negative derivative at every $n$, and the ratio starts at one at $n = 0$, so the mode with the larger eigenvalue has the smaller error at every sample size.

## Remarks

- The source writes the sample size with a capital letter, the eigenvalues as a symbol of its own and the generalization error as `E_g`; this note writes $n$, $\mu_\rho$ and $R$, as in [[The typical generalization error of kernel regression has a closed form]].
- The ordering is of the normalized mode errors, which are the same for every target; the error of a mode of a given target also carries the target's power $\mu_\rho (w_\rho^\star)^2$ in it. A target with little power in a mode is well estimated in that mode whatever the eigenvalue.
- The result needs the noiseless case: with label noise the noise term of the error does not order with the eigenvalues, and the ordering of the total error can change (source, Results, first section).
- [[bordelon2020spectrum]] prove the analogous statement for their per-mode error: when one eigenvalue is larger than another, the relative error of the mode with the larger eigenvalue falls faster than that of the mode with the smaller one (Eq. (26) of that paper, proved in SI Section 6).
- The result is the spectral bias of kernel regression: the eigenfunctions of a kernel with large eigenvalues are the ones a kernel fit estimates from few samples, which is the ordering [[Spectral bias]] describes for training dynamics too.