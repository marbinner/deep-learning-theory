---
type: assumption
summary: "Every task reward is a linear combination of a fixed vector of state-action features, with the dynamics and discount unchanged across tasks."
axis: target
source: "[[barreto2017successor]]"
locator: "Section 3, Equation (2); Section 4, Equation (5)"
review: draft
---

Let $M$ be a [[Discounted Markov decision process]] with a fixed feature map $\xi:\mathcal{S}\times\mathcal{A}\to\mathbb{R}^m$. The setup uses **linear rewards in fixed features** when every task reward has the form $r_\zeta(s,a)=\xi(s,a)^\top\zeta$ for some weight vector $\zeta\in\mathbb{R}^m$, while the transition kernel, discount factor and initial distribution are the same for all tasks.

```quote
As described, we are interested in the scenario where
all components of an MDP are fixed, except for the reward function.
One way to formalize this model is through (2):
if we suppose that $\boldsymbol{\mathrm{\phi}}\in\mathbb{R}^{d}$ is fixed, any
$\boldsymbol{\mathrm{w}}\in\mathbb{R}^{d}$ gives rise to a new MDP.
Based on this observation, we define

$$\mathcal{M}^{\phi}(\mathcal{S},\mathcal{A},p,\gamma)\hskip-2.84526pt\equiv\{M(\mathcal{S},\mathcal{A},p,r,\gamma)\;|\;r(s,a,s^{\prime})\hskip-2.84526pt=\boldsymbol{\mathrm{\phi}}(s,a,s^{\prime})^{\top}\boldsymbol{\mathrm{w}}\},$$

(5)

that is, $\mathcal{M}^{\phi}$ is the set of MDPs induced by $\boldsymbol{\mathrm{\phi}}$ through
all possible instantiations of $\boldsymbol{\mathrm{w}}$.
```

> [!notation]
> - $\xi$ — the fixed feature map from state-action pairs to $\mathbb{R}^m$.
> - $\zeta$ — the weight vector specifying a task reward.
> - $r_\zeta$ — the reward function $r_\zeta(s,a)=\xi(s,a)^\top\zeta$.

## Remarks

- The source writes features on transitions as `\phi(s,a,s')`, weights as `w`, and the feature map as `\phi`; this note writes state-action features $\xi$ and weights $\zeta$, because $\varphi$ is the wiki's activation function. A transition feature can be read as its conditional expectation given $(s,a)$.
- The source notes that the linear form is not a restriction on one reward if the feature map is arbitrary, since one coordinate can equal that reward; the restriction is that the same fixed feature map represents every task of interest.
