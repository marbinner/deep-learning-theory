---
type: assumption
summary: The target lies in the reproducing kernel Hilbert space of the kernel and is represented there by a function whose fourth moment is finite.
axis: target
source: "[[liang2020multiple]]"
locator: "Theorem 3"
models: ["[[Kernel ridge regression]]"]
uses: ["[[Inner-product kernel with positive Taylor coefficients]]"]
review: draft
---

The target function $f^\star$ lies in the reproducing kernel Hilbert space $\mathcal{H}$ of the kernel $K$ and is represented there by a function $\rho_\star$ with a finite fourth moment: $f^\star(x) = \int K(x,z)\rho_\star(z)\mathcal{D}(\mathrm{d}z)$ and $\int \rho_\star^4(x)\mathcal{D}(\mathrm{d}x) < \infty$. The kernel is bounded, $\sup_x K(x,x) \le U$.

```quote
Assume that the target function $f_{*}(x)=\mathbb{E}[Y|X=x]$ can be represented as

$\displaystyle f_{*}(x)=\int_{\mathcal{X}}k(x,z)\rho_{*}(z)\mathcal{P}_{X}(dz)$

(9)

with $\int_{\mathcal{X}}\rho_{*}^{4}(x)\mathcal{P}_{X}(dx)\leq C$ for $C>0$. Assume that $\sup_{x\in\mathcal{X}}k(x,x)\leq M$.
```

> [!notation]
> - $\rho_\star$ — the representer of the target in the reproducing kernel Hilbert space.
> - $U$ — a bound on the kernel at equal arguments, $\sup_x K(x,x)$.

## Remarks

- The source writes the kernel as `k`, the input distribution as `\mathcal{P}_X`, the representer as `\rho_*` and the kernel bound as `M`; this note writes $K$, $\mathcal{D}$, $\rho_\star$ and $U$, because $k$ is an index in the wiki and the letter M is the magnitude of a nonzero target coordinate in [[Linear sparsity]].
- A target in the unit ball of the space, as in [[Target in the unit ball of a reproducing kernel Hilbert space]], satisfies the membership but not the fourth-moment condition on the representer; this note states the condition the source uses.
