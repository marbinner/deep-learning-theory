---
type: assumption
summary: The measuring function of an F-divergence takes values in a bounded interval and is Lipschitz continuous.
axis: objective
source: "[[arora2017generalization]]"
locator: "Section 3.3"
review: draft
---

The measuring function $\psi$ of the [[F-divergence with a measuring function|F-divergence]] takes values in $[-\Delta,\Delta]$ and is $\kappa_\psi$-Lipschitz: $|\psi(t)-\psi(t')| \le \kappa_\psi |t-t'|$ for all $t,t' \in [0,1]$. Concavity of $\psi$ is part of the definition of the divergence.

```quote
We assume that the measuring function takes values in $[-\Delta,\Delta]$ and that it is $L_{\phi}$-Lipschitz.
```

> [!notation]
> - $\psi$ — the concave measuring function on $[0,1]$ of the F-divergence.
> - $\Delta$ — the bound on the absolute value of the measuring function.
> - $\kappa_\psi$ — the Lipschitz constant of the measuring function.

## Remarks

- The source writes the measuring function as `\phi` and its Lipschitz constant as `L_{\phi}`; this note writes them $\psi$ and $\kappa_\psi$ because $\varphi$ is the activation function and `\phi` is not used.
- The condition restricts the objective through the measuring function that defines the divergence. The source also assumes concavity of the measuring function before stating the definition of the divergence; that part is recorded in [[F-divergence with a measuring function]].
