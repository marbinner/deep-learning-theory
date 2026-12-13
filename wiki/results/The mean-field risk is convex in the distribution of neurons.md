---
type: result
summary: The population risk of a two-layer network, written as a functional of the distribution of its neurons, is convex in that distribution.
rigor: heuristic
provenance: published
source: "[[mei2018mean]]"
locator: "Section 1.1, Eqs. (4) and (5)"
uses: ["[[Mean-field limit (definition)]]"]
review: draft
---

Let a two-layer network have unit $\upsilon(x;\theta)$ and let the data be $(x,y)\sim\mathcal{D}$. Write its population risk as a functional of a distribution $\rho$ of the neurons,

$$R(\rho)=R_{\#}+2\int V(\theta)\,\rho(\mathrm{d}\theta)+\iint U(\theta,\theta')\,\rho(\mathrm{d}\theta)\,\rho(\mathrm{d}\theta') ,$$

where

$$R_{\#}=\mathbb{E}[y^2],\qquad V(\theta)=-\mathbb{E}\bigl[y\,\upsilon(x;\theta)\bigr],\qquad U(\theta,\theta')=\mathbb{E}\bigl[\upsilon(x;\theta)\,\upsilon(x;\theta')\bigr] .$$

In the limit of infinitely many hidden units, the source says, the risk "becomes convex in this limit": $R$ is convex in $\rho$ on the set of probability distributions, because the kernel $U$ is positive semidefinite (Section 1.1). The derivation is given in the Proof below.

```quote
In particular $U(\,\cdot\,,\,\cdot\,)$ is a symmetric positive semidefinite kernel. [...] Roughly speaking, $R(\rho)$ corresponds to the population risk when the number of hidden units goes to infinity, and the empirical distribution of parameters $\hat{\rho}^{(N)}$ converges to $\rho$. Since $U(\,\cdot\,,\,\cdot\,)$ is positive semidefinite, we obtain that the risk becomes convex in this limit.
```

> [!notation]
> - $R_{\#}$ — the risk of the predictor that outputs zero.
> - $V(\theta)$ — the linear potential of a neuron with parameters $\theta$.
> - $U(\theta,\theta')$ — the interaction kernel between two neurons.
> - $s$ — a weight in $[0,1]$ used in the convexity inequality of the Proof.

## Derivation

This is the derivation the source's remark suggests; the source itself states the claim only informally ("Roughly speaking [...] the risk becomes convex in this limit"). The kernel $U$ is positive semidefinite, because it is the second moment of the unit under the data distribution: for every finite set of parameters $\theta_1,\dots,\theta_n$, the matrix with entries $U(\theta_i,\theta_j)$ is the second moment of the vector $(\upsilon(x;\theta_1),\dots,\upsilon(x;\theta_n))$, hence positive semidefinite. For two distributions $\rho_1,\rho_2$ and $s\in[0,1]$, write $s\rho_1+(1-s)\rho_2$ into the quadratic term: expanding gives $s^2$ times the term at $\rho_1$, $(1-s)^2$ times the term at $\rho_2$, plus $2s(1-s)$ times the cross term $\iint U(\theta,\theta')\,\rho_1(\mathrm{d}\theta)\,\rho_2(\mathrm{d}\theta')$. Positive semidefiniteness of $U$ makes the cross term at most the geometric mean of the two diagonal terms, so the value at $s\rho_1+(1-s)\rho_2$ is at most $sR(\rho_1)+(1-s)R(\rho_2)$, since the first term is constant and the second is linear in $\rho$.

## Remarks

The functional is convex on the space of probability distributions, not on the finite-width parameter space: the risk $R_m(\theta_1,\dots,\theta_m)$ of the network itself is generally non-convex in the parameters. This is the sense in which the mean-field limit convexifies the landscape. The source writes the unit as `σ_*`, the width as `N`, and the constant $R_{\#}$ as `R_#`.