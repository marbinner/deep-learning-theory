---
type: assumption
summary: The nonlinearity of the network is tanh or a smooth version of relu called sigma-gelu, for sufficiently small smoothing parameter.
axis: architecture
source: "[[yang2021feature]]"
locator: "Assumption 3.1"
review: draft
---

The nonlinearity $\varphi$ of the network is either tanh or $\sigma$-gelu — a smooth version of relu — for sufficiently small $\sigma > 0$, which means $\sigma$-gelu approximates relu arbitrarily well. Here $\sigma$ is the smoothing parameter of $\sigma$-gelu: the large it is, the smoother $\sigma$-gelu is, and as it tends to $0$ the function converges to relu. Since $\sigma$ is a standard deviation throughout the wiki, the source's own letter is quoted as code in the Remarks below.

```quote
Our main results in this section (and this section only) will assume $\phi$ is either tanh or a smooth version of relu called $\sigma$-gelu (see Definition H.1), for sufficiently small $\sigma>0$ (which means $\sigma$-gelu approximates relu arbitrarily well). [...] In addition, Assumption 3.1 is necessary. For example, if $\phi$ is linear, then this dichotomy doesn't hold, as a 1-hidden-layer linear network where only the first layer is trained would both admit feature learning and is in kernel regime.
```

## Remarks

- The source's Remark H.15 says the dependence on the nonlinearity being tanh or $\sigma$-gelu is only needed to explicitly construct a training routine that leads to feature learning when the stability exponent (see [[Stability exponent]]) is zero; the authors expect the results to hold for generic nonlinearities and leave this for future work, and for deriving the infinite-width limits the much weaker Assumption H.22 suffices.
- The linear counterexample of the source's Corollary 3.9 — a one-hidden-layer linear network in which only the first layer is trained both admits feature learning and is in kernel regime — shows the assumption is necessary: the dichotomy fails for a linear activation.
- This wiki writes $\varphi$ where the source writes `$\phi$`; the source's $\sigma$-gelu is its Definition H.1, and the smoothing parameter is the source's `$\sigma$`, written here as the code `\sigma`.