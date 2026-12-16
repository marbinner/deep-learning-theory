---
type: assumption
summary: "The inputs are drawn from the two-cluster contextual block model of its definition, with the average degree, the degree separation and the covariate strength fixed and known."
axis: data
source: "[[deshpande2018contextual]]"
locator: "Section 2, after Eqs. (1)-(3)"
models: ["[[Contextual stochastic block model]]"]
review: draft
---

The inputs are a pair of matrices $(A^G, C)$ drawn from the [[Contextual stochastic block model (definition)|contextual stochastic block model]]: the graph $G$ on $n$ nodes has its edges drawn independently with probability $c_{\mathrm{in}}/n$ inside each of two planted clusters and $c_{\mathrm{out}}/n$ across them, with $c_{\mathrm{in}} = \nu + \psi\sqrt{\nu}$ and $c_{\mathrm{out}} = \nu - \psi\sqrt{\nu}$, and every node $i$ carries the covariate vector $c_i = \sqrt{\zeta/n}\, v_i u + Z_i/\sqrt{p}$, where $v$ is the planted assignment, $u$ a latent direction and $Z_i$ independent standard Gaussian noise. The three numbers $\nu$, $\psi$, $\zeta$ are fixed and known, as the source assumes for simplicity.

```quote
We will focus on the simple case where the n objects form two latent clusters of approximately equal size, labeled + and −. [...] where $Z_{i}\in\mathbb{R}^{p}$ has independent standard normal entries. It is convenient to parametrize the edge probabilities by the average degree d and the normalized degree separation $\lambda$: [...] Here d, $\lambda$, $\mu$ are parameters of the model which, for the sake of simplicity, we assume to be fixed and known.
```

> [!notation]
> - $A^G$ — the adjacency matrix of the observed graph.
> - $C$ — the $p \times n$ matrix of the covariates, one column per node; the source writes it `B`, which this wiki uses for the batch size.
> - $c_i$ — the covariate vector of node $i$; the source writes it `b_i`.
> - $v$ — the planted two-cluster assignment, a vector in $\{\pm 1\}^n$.
> - $u$ — the latent direction shared by the covariates of a cluster.
> - $Z_i$ — the covariate noise of node $i$, with independent standard normal entries.
> - $G$ — the graph on the $n$ nodes.
> - $\nu$ — the average degree of the graph; the source writes it `d`, which this wiki uses for the input dimension.
> - $\psi$ — the normalized degree separation, the planted signal in the graph; the source writes it `$\lambda$`, which this wiki uses for the strength of a penalty.
> - $\zeta$ — the covariate signal strength, the planted signal in the covariates; the source writes it `$\mu$`.
> - $c_{\mathrm{in}}$, $c_{\mathrm{out}}$ — the within-cluster and across-cluster edge probabilities, scaled by $n$.
> - $\gamma$ — the limit of $n/p$: the ratio of the graph's vertices to the covariate dimension; the sources write $p/n \to 1/\gamma$ (deshpande2018contextual) and $n/p \to \gamma$ (lu2020contextual), the same limit.

## Remarks

- The assumption restricts the data alone: the labels are the planted partition $v$ of the model, so it names the data part of the setup only, and a result that holds under it holds for whatever target, architecture or algorithm is added.
- The proportional limit $p/n \to 1/\gamma$ is a limit on the sizes of the model, not a condition on the inputs; the results of this page that use it state it in their own text or in a regime condition.
- The source states the model for two balanced clusters with Gaussian covariates sharing one latent direction. More clusters, unequal sizes, non-Gaussian covariates and unknown strengths are outside the definition; the source writes the parameters as fixed and known "for the sake of simplicity".
- The source writes the graph as `G` with adjacency `A^G` and the latent direction as `u`; this wiki keeps those letters, because $n$, $d$, $p$ of the notation registry belong to training problems and not to a single graph. Its `c_in`, `c_out` are written here with an upright subscript.
- The two-cluster model of the stochastic block model alone is the case $\zeta = 0$, and the spiked covariance model of [[Spiked covariance model (definition)|spiked covariance]] alone is the case $\psi = 0$; the assumption joins the two, which is why the source calls it a combination of the two observation models.