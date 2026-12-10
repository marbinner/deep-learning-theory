---
type: result
summary: A target whose power in the kernel's eigenmodes is ordered by the eigenvalues has lower normalized generalization error at every sample size; the ordering of the target's power is the task-model alignment.
rigor: heuristic
provenance: published
source: "[[canatar2021spectral]]"
locator: "Eq. (6) and Methods, modal errors"
assumes: ["[[Additive label noise with mean zero]]", "[[Squared loss]]", "[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[Noiseless labels]]"]
independent-of: [data, initialization]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel regression learning curves]]"]
review: draft
---

Let the labels be noiseless and the fit be as in [[The typical generalization error of kernel regression has a closed form]], with the same kernel and the same distribution of the inputs. Let $T = \sum_\rho \mu_\rho (w_\rho^\star)^2$ be the power of the target, and let the cumulative power distribution of a target be

$$C(\rho) = \frac{1}{T}\sum_{\rho' \le \rho} \mu_{\rho'} (w_{\rho'}^\star)^2,$$

the proportion of the target's power in the first $\rho$ modes. Then a target whose cumulative power distribution is pointwise at least that of another target, $C(\rho) \ge C'(\rho)$ for all $\rho$, has normalized risk at every sample size at least as small,

$$\frac{R(n)}{T} \le \frac{R'(n)}{T'},$$

and a reallocation of the target's power that strictly increases $C(\rho)$ strictly reduces the risk at every sample size. The normalized risk depends on the target only through $C$.

```quote
An important implication of this result is that target functions acting on the same data distribution with higher cumulative power distributions $C(\rho)$, defined as the proportion of target power in the first $\rho$ modes [...] for all $k\geq 1$ will have lower generalization error normalized by total target power, $E_{g}(P)/E_{g}(0)$, for all $P$ (Methods). Therefore, $C(\rho)$ provides a measure of the compatibility between the kernel and the target, which we name task-model alignment. [...] We further note that the target function enters normalized generalization error only through combinations $C(\rho)-C(\rho-1)=\eta_{\rho}\overline{w}_{\rho}^{2}/\sum_{\rho}\eta_{\rho}\overline{w}_{\rho}^{2}$. Hence, the kernel eigenvalues, the cumulative power distribution, and the noise parameter completely specify the normalized generalization error.
```

> [!notation]
> - $\rho$ — the index of the modes of the kernel, ordered by decreasing eigenvalue.
> - $E_\rho$ — the normalized error of the kernel eigenmode with eigenvalue $\mu_\rho$, divided by the target's power in it.
> - $T$ — the power of the target, the sum of the target's power over all modes of the kernel.
> - $C(\rho)$ — the cumulative power distribution of the target: the proportion of the target's power in the first $\rho$ modes of the kernel.

## Derivation

In the source, Methods: the normalized risk is a convex combination of the quantities $T E_\rho(n)$ of [[Modes with larger kernel eigenvalues have smaller error in kernel regression]], which keep the ordering of the normalized mode errors at every sample size; a pointwise higher cumulative power distribution therefore lowers every term of the combination.

## Remarks

- The source writes the sample size with a capital letter, the eigenvalues, the target coefficients and the generalization error each as a symbol of its own; this note writes $n$, $\mu_\rho$, $w_\rho^\star$ and $R$, as in [[The typical generalization error of kernel regression has a closed form]].
- The comparison is for a fixed kernel and a fixed distribution of the inputs: two targets on the same data. Comparing different kernels for a fixed target needs both the change of the spectrum and the change of the cumulative power distribution (source, Methods, modal errors).
- The source names this measure of compatibility between kernel and target task-model alignment, and names the three factors that together specify the normalized error spectral bias, task-model alignment and noise (source, Results, first section).
- The statement is about the ordering of two targets' powers; it says nothing about the absolute risk of one target, which [[The typical generalization error of kernel regression has a closed form]] computes.