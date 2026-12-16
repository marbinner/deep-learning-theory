---
type: assumption
summary: The true linear target maps every nonzero input in the source subspace to a nonzero value.
axis: [data, target]
source: "[[lee2022surgical]]"
locator: "Appendix A.2, Defining the covariate distributions"
review: draft
---

For every nonzero source input $x$ in the subspace supporting the source distribution, the linear target satisfies $w_\star^\top x \neq 0$, where $w_\star$ is the linear target direction of [[Same noiseless linear target for source and target]].

> [!notation]
> - $w_\star$ — the linear target direction.

```quote
We assume a non-degeneracy condition—that the optimal model $w_{*}$ does not map (non-zero) source examples to $0$: for all source examples $x\in\mbox{colspace}(S_{\mathrm{src}})$, if $x\neq 0$, then $w_{*}^{\top}x\neq 0$. If $w_{*}$ were random or had some noise then this would hold with probability $1$.
```
