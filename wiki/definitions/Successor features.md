---
type: definition
kind: object
summary: "Features of a state-action pair giving the expected discounted sum of a feature vector under a policy, so linear rewards have action-value functions linear in them."
source: "[[barreto2017successor]]"
locator: "Section 3, Equations (2) and (3)"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

Let $M$ be a [[Discounted Markov decision process]], let $\xi:\mathcal{S}\times\mathcal{A}\to\mathbb{R}^m$ be a feature map with $m$ components, and let $\zeta\in\mathbb{R}^m$ be a weight vector. The reward function of the task with weight $\zeta$ is $r_\zeta(s,a)=\xi(s,a)^\top\zeta$. The **successor features** of a policy $g$ at $(s,a)$ are

$$\psi^g(s,a)=\mathbb{E}_g\left[\sum_{t=0}^{\infty}\gamma^t \xi(s_t,a_t)\mid s_t=s,a_t=a\right],$$

where the expectation is over trajectories following $g$ from $(s,a)$. With these definitions,

$$Q^g_{r_\zeta}(s,a)=\psi^g(s,a)^\top\zeta.$$

```quote
Suppose that the expected one-step reward associated with transition $(s,a,s^{\prime})$ can be computed as

$$r(s,a,s^{\prime})=\boldsymbol{\mathrm{\phi}}(s,a,s^{\prime})^{\top}\boldsymbol{\mathrm{w}},$$

(2)

where $\boldsymbol{\mathrm{\phi}}(s,a,s^{\prime})\in\mathbb{R}^{d}$ are features of $(s,a,s^{\prime})$ and
$\boldsymbol{\mathrm{w}}\in\mathbb{R}^{d}$ are weights.
[...]
$\displaystyle Q^{\pi}(s,a)$
$\displaystyle=\mathrm{E}^{\pi}\left[r_{t+1}+\gamma r_{t+2}+...\,|\,S_{t}=s,A_{t}=a\right]$

$\displaystyle=\mathrm{E}^{\pi}\left[\boldsymbol{\mathrm{\phi}}_{t+1}^{\top}\boldsymbol{\mathrm{w}}+\gamma\boldsymbol{\mathrm{\phi}}_{t+2}^{\top}\boldsymbol{\mathrm{w}}+...\,|\,S_{t}=s,A_{t}=a\right]$

$\displaystyle=\mathrm{E}^{\pi}\left[{\textstyle\sum_{i=t}^{\infty}}\gamma^{i-t}\boldsymbol{\mathrm{\phi}}_{i+1}\,|\,S_{t}=s,A_{t}=a\right]^{\top}\boldsymbol{\mathrm{w}}=\boldsymbol{\mathrm{\psi}}^{\pi}(s,a)^{\top}\boldsymbol{\mathrm{w}}.$

(3)

[...]
Since here we propose to look at (3)
as an extension of Dayan’s [7] SR,
we call $\boldsymbol{\mathrm{\psi}}^{\pi}(s,a)$ the
successor features (SFs) of $(s,a)$ under policy $\pi$.
```

> [!notation]
> - $\xi$ — the reward feature map, from state-action pairs to $\mathbb{R}^m$.
> - $\zeta$ — the reward weight vector in $\mathbb{R}^m$.
> - $r_\zeta$ — the reward function $r_\zeta(s,a)=\xi(s,a)^\top\zeta$ of the task with weight vector $\zeta$.
> - $\psi^g$ — the successor features of policy $g$: the expected discounted sum of $\xi(s_t,a_t)$ from a state-action pair under $g$.

## Remarks

- The source writes features on transitions $(s,a,s')$ and the policy as `\pi`, the features as `\boldsymbol{\mathrm{\phi}}`, the weights as `\boldsymbol{\mathrm{w}}` and the successor features as `\boldsymbol{\mathrm{\psi}}^{\pi}`. This note writes a state-action feature map $\xi$, a weight vector $\zeta$, a policy $g$ and successor features $\psi^g$, because $\varphi$ is the wiki's activation function and $\pi$ is the circle constant; a feature of a transition can be read as its conditional expectation given $(s,a)$.
- The decomposition is exact for the reward family linear in $\xi$; a reward outside the linear span of the features has no such inner-product expression in $\psi^g$.
