---
type: result
summary: "In a linear MDP, PEVI's suboptimality is bounded by the feature-space uncertainty summed along the optimal policy's trajectory, with only a compliant dataset."
rigor: proved
kind: theorem
provenance: published
source: "[[jin2020pessimism]]"
locator: "Theorem 4.4"
assumes: ["[[Linear MDP]]", "[[Compliant dataset]]", "[[Pessimistic value iteration]]"]
independent-of: [initialization, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

Let the underlying MDP be a [[Linear MDP]] with feature map $\psi$, horizon $T$, feature dimension $m$, and suppose the dataset $D$ of $N$ trajectories is [[Compliant dataset|compliant]] with it. Choose the [[Pessimistic value iteration|PEVI]] parameters $\lambda=1$, $\beta_{\mathrm{unc}}=c\,mT\sqrt{\zeta}$ with $\zeta=\log(2mTN/\xi)$ and an absolute constant $c>0$. Then $\Gamma_1,\dots,\Gamma_T$ is a $\xi$-uncertainty quantifier, and on the event $\mathcal{E}$ of probability at least $1-\xi$ the policy $\widehat g=\mathrm{Pess}(D)$ produced by PEVI satisfies, for every initial state $x$,

$$\mathrm{SubOpt}(\widehat g;x)\leq2\beta_{\mathrm{unc}}\sum_{h=1,\ldots,T}\mathbb{E}_{g^\star}\Bigl[\bigl(\psi(s_h,a_h)^\top\Lambda_h^{-1}\psi(s_h,a_h)\bigr)^{1/2}\,\Big|\,s_1=x\Bigr],$$

where the expectation is over the trajectory induced by an optimal policy $g^\star$ in the underlying MDP, with $\Lambda_h$ fixed.

```quote
#### Theorem 4.4 (Suboptimality for Linear MDP).

Suppose Assumption 2.2 holds and the underlying MDP is a linear MDP. In Algorithm 2, we
[...]
$\displaystyle\lambda=1,\quad\beta=c\cdot dH\sqrt{\zeta},\quad\text{where~~}\zeta=\log(2dHK/\xi).$

Here $c>0$ is an absolute constant and $\xi\in(0,1)$ is the confidence parameter. The following statements hold: (i) $\{\Gamma_{h}\}_{h=1}^{H}$ in Algorithm 2, which is specified in Equation (4.7), is a $\xi$-uncertainty quantifier, and hence (ii) under $\mathcal{E}$ defined in Equation (4.1), which satisfies $\mathbb{P}_{\mathcal{D}}(\mathcal{E})\geq 1-\xi$, for any $x\in{\mathcal{S}}$, $\texttt{Pess}(\mathcal{D})$ in Algorithm 2 satisfies

$$\textrm{SubOpt}\big(\texttt{Pess}(\mathcal{D});x\big)\leq 2\beta\sum_{h=1}^{H}\mathbb{E}_{\pi^{*}}\Bigl[\bigl(\phi(s_{h},a_{h})^{\top}\Lambda_{h}^{-1}\phi(s_{h},a_{h})\bigr)^{1/2}\,\Big|\,s_{1}=x\Bigr].$$

(4.8)

Here $\mathbb{E}_{\pi^{*}}$ is with respect to the trajectory induced by $\pi^{*}$ in the underlying MDP given the fixed matrix $\Lambda_{h}$.
```

> [!notation]
> - $T$ — the horizon
> - $\psi$ — the known feature map of the linear MDP.
> - $D$ — the batch dataset of transitions.
> - $\Lambda_h$ — the regularized feature design matrix at step `h`.
> - $\beta_{\mathrm{unc}}$ — the scaling parameter of the uncertainty penalty.
> - $\Gamma_h$ — the uncertainty quantifier at step `h`.
> - $\zeta$ — the logarithmic confidence factor `\log(2mTN/\xi)`.
> - $\xi$ — the confidence parameter.
> - $g^\star$ — an optimal policy
> - $\mathrm{SubOpt}(\widehat g;x)$ — the suboptimality `V^\star(x)-V^{\widehat g}(x)` at initial state `x`
> - $c$ — an absolute constant.
> - $\mathcal{E}$ — the event on which the uncertainty quantifier is valid.
> - $\mathrm{Pess}$ — the PEVI map returning the greedy policy from the dataset.

## Proof

The source proves the theorem in Section 5.2 (and Appendix B): the ridge least-squares backup and the feature-space penalty satisfy the uncertainty inequality (4.1) by a martingale concentration argument, and the suboptimality decomposition of Lemma 3.1 bounds the intrinsic uncertainty term along the optimal trajectory while pessimism removes the spurious-correlation term.

## Remarks

- The only data condition is compliance; the bound contains no uniform coverage coefficient and no fixed behavior policy, and the expectation is along the optimal policy's trajectory only (Sections 4.2 and 5.2).
- The feature-space factors $\sqrt{\psi^\top\Lambda_h^{-1}\psi}$ are small exactly when the batch design matrix covers the directions the optimal trajectory visits; [[Linear MDP coverage along the optimal trajectory gives a root-K rate]] turns this into a sample-size rate under a high-probability covariance-domination event.
- The theorem is stated for an episodic linear MDP with bounded reward; it does not claim that the policy can compare arbitrary unseen actions, only that its suboptimality is controlled by the uncertainty of the observed features along the optimal trajectory.