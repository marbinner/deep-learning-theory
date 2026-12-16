---
type: assumption
summary: In a stochastic linear bandit, the action vectors have norms between positive lower and upper bounds, the true parameter has bounded norm, and the noise is bounded in absolute value.
axis: [data, target]
source: "[[lin2023transformers]]"
locator: "Section 4.1"
review: draft
---

There exist constants $\varrho, \underline{\gamma}, \overline{\gamma}, \Gamma > 0$ such that, in a [[Stochastic linear bandit|stochastic linear bandit]], the noise satisfies $|\varepsilon_t|\le \varrho$, every action vector satisfies $\underline{\gamma} \le \lVert a_{t,k}\rVert_2 \le \overline{\gamma}$, and the true parameter satisfies $\lVert w^\star\rVert_2 \le \Gamma$, for all $t\in[T]$ and $k\in[A]$.

```quote
We further assume the existence of constants $\sigma,b_{a},B_{a},B_{w}>0$ such that the following conditions hold: $|{\varepsilon}_{t}|\leq\sigma$, $b_{a}\leq\left\|{{\mathbf{a}}_{t,k}}\right\|_{2}\leq B_{a}$, and $\left\|{{\mathbf{w}}^{*}}\right\|_{2}\leq B_{w}$ for all $t\in[{T}],k\in[{A}]$. Given these, the confidence parameter is defined as: ${\alpha}=\sqrt{\lambda}B_{w}+\sigma\sqrt{2\log(2B_{a}B_{w}{T})+d\log((d\lambda+{T}B_{a}^{2})/(d\lambda))}={\tilde{\mathcal{O}}}(\sqrt{d})$. The following result shows that the soft LinUCB algorithm can be efficiently approximated by transformers, for which the proof is contained in Appendix E.4.
```

> [!notation]
> - $\varrho$ — the absolute bound on the noise; the source writes it `\sigma`.
> - $\underline{\gamma}$, $\overline{\gamma}$ — the lower and upper bounds on the norms of action vectors; the source writes them `b_a` and `B_a`.
> - $\Gamma$ — the upper bound on the norm of the true parameter $w^\star$; the source writes it `B_w`.
> - $\varepsilon_t$ — the noise at step $t$.
> - $a_{t,k}$ — the $k$-th action vector available at step $t$; the source writes it `\mathbf{a}_{t,k}`.
> - $T$ — the number of steps of the bandit; $A$ is the number of actions at a step.
> - $\alpha$ — the confidence width of soft LinUCB, defined by the source from these bounds and the ridge penalty $\lambda$.

## Remarks

- The bounds are used to define the confidence width $\alpha$ of soft LinUCB, and to bound the approximation error of a transformer construction.
- The upper bound on action norms and the lower bound away from zero are used in the source's construction of the transformer; dropping them leaves the confidence parameter and the approximation bound without a finite constant.
- Section 4.2 keeps only the action-norm bounds $\underline{\gamma}\le\lVert a_{t,k}\rVert_2\le\overline{\gamma}$ and instead assumes a Gaussian prior on $w^\star$ and Gaussian noise; it does not state the bounded-noise or bounded-parameter bounds of Section 4.1.
