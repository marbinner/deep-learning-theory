---
type: assumption
summary: The initial law of the annealed dynamics has finite second moment and finite free energy at the initial temperature.
axis: initialization
source: "[[chizat2022mean]]"
locator: "Section 4, Theorem 4.1"
review: draft
---

Let $\rho_0$ be a probability measure on $\mathbb{R}^D$ with finite second moment whose free energy at the initial temperature $\tau_0$ is finite: $F_{\tau_0}(\rho_0)<\infty$.

> [!notation]
> - $\rho$ — the initial probability measure of a particle, with subscript zero.
> - $\tau$ — the temperature; a subscript zero denotes the initial temperature.
> - $F$ — the free energy at the temperature shown in its subscript.
> - $D$ — the dimension of the parameter space of one particle.

```quote
The existence of a unique solution from any $\mu_{0}\in\mathcal{P}_{2}(\mathbb{R}^{d})$ follows again from the theory of McKean-Vlasov equations, now with time inhomogeneous coefficients (see e.g. [Huang et al., 2021, Thm. 3.3]).
```

## Remarks

- The source writes the initial law as `\mu_0`, the space of probability measures with finite second moment as `\mathcal{P}_2(\mathbb{R}^d)`, and the initial temperature as `\tau_0`; here they are $\rho_0$, the probability measures with finite second moment, and $\tau_0$. Theorem 4.1 additionally assumes that the initial law satisfies $F_{\tau_0}(\rho_0)<\infty$.
- The finite initial free energy is what makes the initial value in the annealed convergence bound finite; the finite second moment places the initial law in the space of the flow.
