---
type: result
summary: The population risk of a two-layer network, written as a functional of the distribution of its neurons, is convex in that distribution.
rigor: proved
kind: proposition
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

Then $R$ is convex in $\rho$ on the set of probability distributions.

> [!notation]
> - $R_{\#}$ — the risk of the predictor that outputs zero.
> - $V(\theta)$ — the linear potential of a neuron with parameters $\theta$.
> - $U(\theta,\theta')$ — the interaction kernel between two neurons.

## Proof

In the source, Section 1.1. The kernel $U$ is positive semidefinite, because it is the second moment of the unit under the data distribution: for every finite set of parameters $\theta_1,\dots,\theta_n$, the matrix with entries $U(\theta_i,\theta_j)$ is the second moment of the vector $(\upsilon(x;\theta_1),\dots,\upsilon(x;\theta_n))$, hence positive semidefinite. The first term is constant and the second is linear in $\rho$, so the quadratic term is convex.

## Remarks

The functional is convex on the space of probability distributions, not on the finite-width parameter space: the risk $R_m(\theta_1,\dots,\theta_m)$ of the network itself is generally non-convex in the parameters. This is the sense in which the mean-field limit convexifies the landscape. The source writes the unit as `σ_*`, the width as `N`, and the constant $R_{\#}$ as `R_#`.