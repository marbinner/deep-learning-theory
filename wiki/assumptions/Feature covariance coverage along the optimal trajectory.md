---
type: assumption
summary: "With high probability, the ridge-regression feature Gram matrix dominates a constant multiple of the expected feature covariance along the optimal policy's trajectory."
axis: data
source: "[[jin2020pessimism]]"
locator: "Corollary 4.5, Equation (4.9)"
uses: ["[[Linear MDP]]"]
review: draft
---

For a [[Linear MDP]] with feature map $\psi$ and horizon $T$, let $N$ be the number of trajectories in a dataset $D$, and for each step $h$ let

$$\Lambda_h=\sum_{\tau=1}^{N}\psi(s_h^\tau,a_h^\tau)\psi(s_h^\tau,a_h^\tau)^\top+\lambda I$$

be the regularized feature design matrix from the observed state-action pairs at step $h$. **Feature covariance coverage along the optimal trajectory** holds when there is an absolute constant $c^\dagger>0$ such that, with probability at least $1-\xi/2$ over the data-collecting process $D$,

$$\Lambda_h\succeq I+c^\dagger N\,\mathbb{E}_{g^\star}\bigl[\psi(s_h,a_h)\psi(s_h,a_h)^\top\mid s_1=x\bigr]$$

for every initial state $x$ and every step $h$, where the expectation is over the trajectory of an optimal policy $g^\star$ in the underlying MDP given $s_1=x$, and $\xi\in(0,1)$ is the confidence parameter.

```quote
#### Corollary 4.5 (Sufficient “Coverage”) .

Suppose there exists an absolute constant $c^{\dagger}>0$ such that the event

$\displaystyle\mathcal{E}^{\dagger}=\Big\{\Lambda_{h}\geq I+c^{\dagger}\cdot K\cdot\mathbb{E}_{\pi^{*}}\bigl[\phi(s_{h},a_{h})\phi(s_{h},a_{h})^{\top}\,\big|\,s_{1}=x\bigr]~\text{for all }x\in{\mathcal{S}},h\in[H]\Big\}$

(4.9)

satisfies $\mathbb{P}_{\mathcal{D}}(\mathcal{E}^{\dagger})\geq 1-\xi/2$.
Here $\Lambda_{h}$ is defined in Equation (4.6) and $\mathbb{E}_{\pi^{*}}$ is taken with respect to the trajectory induced by $\pi^{*}$ in the underlying MDP.
```

> [!notation]
> - $\psi$ — the known feature map of the linear MDP.
> - $T$ — the horizon
> - $D$ — the batch dataset of transitions.
> - $\Lambda_h$ — the regularized feature design matrix at step `h`.
> - $c^\dagger$ — the absolute coverage constant.
> - $g^\star$ — an optimal policy
> - $\xi$ — the confidence parameter.
> - $s$ — a state of the MDP.
> - $N$ — the number of trajectories.
> - $\tau$ — a trajectory index.
> - $a$ — an action available at a state.

## Remarks

- The source writes the feature map as `\phi`, the horizon as `H`, the optimal policy as `\pi^{\star}` and the trajectory distribution as `\mathbb{P}_{\mathcal{D}}`; this note writes them $\psi$, $T$, $g^\star$ and $\mathbb{P}_D$, because $\varphi$ is the wiki's activation, $H$ the Hessian, $\pi$ the circle constant and $\mathcal{D}$ the data distribution.
- This is not [[Full concentratability]]: it only asks the features visited by the optimal policy to be covered in covariance, not the full state-action space or every policy's occupancy.
- The source uses $\Lambda_h\succeq I+c^\dagger N\mathbb{E}_{g^\star}[\psi\psi^\top]$; the event is stated at $\lambda=1$ in the corollary, and the paper notes the same condition implies a rate by [[Linear MDP coverage along the optimal trajectory gives a root-K rate|Corollary 4.5]].