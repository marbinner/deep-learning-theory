---
type: result
summary: For power-law kernel spectra and power-law target power, the total risk of kernel regression falls as a power law in the sample size, with an exponent set by the decay of the spectrum and of the target's power.
rigor: heuristic
provenance: published
source: "[[bordelon2020spectrum]]"
locator: "SI Section 4, Eq. (SI.43)"
assumes: ["[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[Squared loss]]"]
independent-of: [data, initialization]
about: ["[[Kernel regression learning curves]]", "[[Neural scaling laws]]"]
review: draft
---

Let the fit be the [[Kernel ridge regression (definition)|kernel ridge regression]] fit with the [[exact minimizer of the training objective|exact minimizer]] of the penalized [[Squared loss|squared loss]], with penalty $\lambda > 0$, and suppose the kernel's eigenvalues and the target's power in the modes decay as power laws in the mode index,

$$\mu_\rho \asymp \rho^{-q}, \qquad \mu_\rho (w_\rho^\star)^2 \asymp \rho^{-a},$$

with $a > 1$ and $q > 0$. Then the total risk $R$ falls as

$$R \asymp n^{-\min\{a-1,\, 2q\}} \quad \text{for } n < \lambda^{-1/(q-1)}, \qquad R \asymp n^{-\min\{a-1,\, 2q\}/q} \quad \text{for } n > \lambda^{-1/(q-1)},$$

as $n \to \infty$: the exponent is the smaller of the target's decay exponent less one and twice the spectrum's decay exponent while the penalty is small relative to the sample size, and it is divided by $q$ once the penalty dominates. The mode errors themselves all fall as $n^{-2}$; the total risk's exponent is set by which modes dominate the sum.

```quote
We note that though the mode errors fall asymptotically like $p^{-2}$ (SI Section 4), the total generalization error $E_{g}$ can scale with $p$ in a nontrivial manner. For instance, if $\overline{w}^{2}_{\rho}\lambda_{\rho}\sim{\rho}^{-a}$ and $\lambda_{\rho}\sim{\rho}^{-b}$ then a simple computation (SI Section 4) shows that $E_{g}\sim p^{-\min\{a-1,2b\}}$ as $p\to\infty$ for ridgeless regression and $E_{g}\sim p^{-\min\{a-1,2b\}/b}$ for explicitly regularized regression. This is consistent with recent observations that total generalization error for neural networks and kernel regression falls in a power law $E_{g}\sim p^{-\beta}$ with $\beta$ dependent on kernel and target function (Hestness et al., 2017; Spigler et al., 2019).
```

> [!notation]
> - $\rho$ — the index of the modes of the kernel, ordered by decreasing eigenvalue.
> - $\mu_\rho$ — the $\rho$-th eigenvalue of the kernel integral operator with respect to the distribution of the inputs, in the Mercer decomposition of the kernel; the source writes it as a symbol of its own.
> - $w_\rho^\star$ — the coefficient of the target function $f^\star$ in the feature basis of the kernel.
> - $a$ — the exponent of the power-law decay of the target's power in the modes of the kernel.
> - $q$ — the exponent of the power-law decay of the kernel's eigenvalues.

## Derivation

In the source, SI Section 4: the sums over modes in the implicit equation of Proposition 3 are replaced by integrals, the integral is split at the mode index where the two power laws cross, and the two regimes $n < \lambda^{-1/(q-1)}$ and $n > \lambda^{-1/(q-1)}$ are evaluated separately; the ridgeless case is the limit $\lambda \to 0$.

## Remarks

- The source writes the sample size with a lowercase letter, the eigenvalues, the target power and the generalization error each as a symbol of its own; this note writes $n$, $\mu_\rho$, $w_\rho^\star$ and $R$, as in [[The typical generalization error of kernel regression has a closed form]]. The spectrum's decay exponent is `b` in the source, which is the bias vector in this wiki's notation ([[Notation for data and models]]), so this note writes it $q$.
- The statement is asymptotic in the sample size, and the derivation replaces sums by integrals; the source verifies the scalings numerically in Figure SI.1.
- The ridgeless scaling agrees with an independent derivation by Fourier analysis in the paper of Spigler, Geiger and Wyart that the source cites (SI Section 4 of the source); the source notes that its own earlier preprint had missed the possible $p^{-2q}$ and $p^{-2}$ scalings, corrected after that paper.
- The slower decay for $n > \lambda^{-1/(q-1)}$ says that explicit regularization hurts the asymptotic performance; the exponents also say that the spectrum should decay at least as fast as $q^{\star} > (a-1)/2$ for optimal asymptotics (source, SI Section 4).
- This is the kernel-regression account of the power-law fall of the test loss that [[Neural scaling laws]] describes: the exponent is set by the spectrum of the kernel and by the alignment of the target with it, which is what [[Theory of neural scaling laws]] collects.