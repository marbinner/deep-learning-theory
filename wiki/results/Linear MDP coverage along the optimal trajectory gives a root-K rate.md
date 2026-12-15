---
type: result
summary: "If the feature covariance along the optimal trajectory is covered by the batch design matrix with high probability, PEVI's suboptimality decays as N to the minus one half in a linear MDP."
rigor: proved
kind: corollary
provenance: published
source: "[[jin2020pessimism]]"
locator: "Corollary 4.5"
assumes: ["[[Linear MDP]]", "[[Compliant dataset]]", "[[Feature covariance coverage along the optimal trajectory]]", "[[Pessimistic value iteration]]"]
independent-of: [initialization, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

Let the underlying MDP be a [[Linear MDP]] with feature map $\psi$ of dimension $m$, horizon $T$, and suppose the dataset $D$ of $N$ trajectories is [[Compliant dataset|compliant]] with it and satisfies [[Feature covariance coverage along the optimal trajectory]] with constant $c^\dagger>0$ and confidence parameter $\xi\in(0,1)$. Set $\lambda=1$ and $\beta_{\mathrm{unc}}=c\,mT\sqrt{\zeta}$ with $\zeta=\log(4mTN/\xi)$ in [[Pessimistic value iteration]]. Then, with probability at least $1-\xi$ over the data, the returned policy $\widehat g$ satisfies for every initial state $x$

$$\mathrm{SubOpt}(\widehat g;x)\leq c'\,m^{3/2}T^2N^{-1/2}\sqrt{\zeta},$$

where $c'>0$ depends only on $c^\dagger$ and $c$. If the feature covariance $\Sigma_h(x)=\mathbb{E}_{g^\star}[\psi(s_h,a_h)\psi(s_h,a_h)^\top\mid s_1=x]$ has rank at most $r$ for every $x$ and $h$, the bound improves to

$$\mathrm{SubOpt}(\widehat g;x)\leq c''\,mT^2N^{-1/2}\sqrt{\zeta},$$

with $c''$ depending only on $c^\dagger$, $c$ and $r$.

```quote
#### Corollary 4.5 (Sufficient “Coverage”) .

Suppose there exists an absolute constant $c^{\dagger}>0$ such that the event

$\displaystyle\mathcal{E}^{\dagger}=\Big\{\Lambda_{h}\geq I+c^{\dagger}\cdot K\cdot\mathbb{E}_{\pi^{*}}\bigl[\phi(s_{h},a_{h})\phi(s_{h},a_{h})^{\top}\,\big|\,s_{1}=x\bigr]~\text{for all }x\in{\mathcal{S}},h\in[H]\Big\}$

(4.9)

satisfies $\mathbb{P}_{\mathcal{D}}(\mathcal{E}^{\dagger})\geq 1-\xi/2$.
Here $\Lambda_{h}$ is defined in Equation (4.6) and $\mathbb{E}_{\pi^{*}}$ is taken with respect to the trajectory induced by $\pi^{*}$ in the underlying MDP. In Algorithm 2, we set

$\displaystyle\lambda=1,\quad\beta=c\cdot dH\sqrt{\zeta},\quad\text{where~~}\zeta=\log(4dHK/\xi).$

Here $c>0$ is an absolute constant and $\xi\in(0,1)$ is the confidence parameter. For $\texttt{Pess}(\mathcal{D})$ in Algorithm 2, the event

$\displaystyle\mathcal{E}^{\prime}=\Big\{\textrm{SubOpt}\big(\texttt{Pess}(\mathcal{D});x\big)\leq c^{\prime}\cdot d^{3/2}H^{2}K^{-1/2}\sqrt{\zeta}~\text{for all }x\in{\mathcal{S}}\Big\}$

(4.10)

satisfies $\mathbb{P}_{\mathcal{D}}(\mathcal{E}^{\prime})\geq 1-\xi$, where $c^{\prime}>0$ is an absolute constant that only depends on $c^{\dagger}$ and $c$.
In particular, if $\mathrm{rank}(\Sigma_{h}(x))\leq r$ for all $x\in{\mathcal{S}}$ at each step $h\in[H]$, where

$\displaystyle\Sigma_{h}(x)=\mathbb{E}_{\pi^{*}}\bigl[\phi(s_{h},a_{h})\phi(s_{h},a_{h})^{\top}\,|\,s_{1}=x\bigr],$

for $\texttt{Pess}(\mathcal{D})$ in Algorithm 2, the event

$\displaystyle\mathcal{E}^{\prime\prime}=\Big\{\textrm{SubOpt}\big(\texttt{Pess}(\mathcal{D});x\big)\leq c^{\prime\prime}\cdot dH^{2}K^{-1/2}\sqrt{\zeta}~\text{for all }x\in{\mathcal{S}}\Big\}$

(4.11)

satisfies $\mathbb{P}_{\mathcal{D}}(\mathcal{E}^{\prime\prime})\geq 1-\xi$, where $c^{\prime\prime}>0$ is an absolute constant that only depends on $c^{\dagger}$, $c$, and $r$.
```

> [!notation]
> - $T$ — the horizon
> - $D$ — the batch dataset of transitions.
> - $\Lambda_h$ — the regularized feature design matrix at step `h`
> - $\beta_{\mathrm{unc}}$ — the scaling parameter of the uncertainty penalty.
> - $\zeta$ — the logarithmic confidence factor `\log(4mTK/\xi)`.
> - $c^\dagger$ — the coverage constant
> - $g^\star$ — an optimal policy
> - $r$ — the rank bound on `\Sigma_h(x)`
> - $\mathrm{SubOpt}(\widehat g;x)$ — the suboptimality at initial state `x`
## Proof

The source proves the corollary in Appendix B.3 by combining the suboptimality bound of [[Linear MDP pessimism needs feature-space coverage along the optimal trajectory only]] with the event (4.9) and the elliptic-potential lemma, which bounds the sum of $\sqrt{\psi^\top\Lambda_h^{-1}\psi}$ along the optimal trajectory by $O(m^{3/2}T^2N^{-1/2}\sqrt{\zeta})$, or by $O(mT^2N^{-1/2}\sqrt{\zeta})$ when the covariance has rank at most $r$.

## Remarks

- The rate is $N^{-1/2}$ in suboptimality, up to logarithmic factors, and its dimension dependence improves from $m^{3/2}$ to $m$ in the low-rank case; [[Linear MDP pessimism needs feature-space coverage along the optimal trajectory only]] is the data-dependent event-free form.
- The source states that this kind of feature-space coverage needs no uniform coverage of all policies, no lower bound on the behavior densities and no constraint that the behavior policy stay near the optimal policy; the price is a condition on the features of the optimal trajectory only.
- [[Single-policy coverage sets the tabular minimax rate]] gives the matching minimax lower bound for tabular MDPs, showing that coverage of the optimal policy controls the rate; the linear-MDP lower bound of the source (Theorem 4.7) matches its feature-space uncertainty bound.