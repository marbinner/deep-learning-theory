---
type: definition
kind: procedure
summary: "A zero-shot RL procedure that projects a reward onto fixed features using their covariance under a reference policy and acts with the resulting Boltzmann policy."
source: "[[ollivier2025which]]"
locator: "Section 2.3, Definition 4"
uses: ["[[Successor features]]", "[[Regularized return]]"]
review: draft
---

Let $\xi:\mathcal{S}\times\mathcal{A}\to\mathbb{R}^m$ be a fixed feature map of a [[Discounted Markov decision process]], let $g_0$ be a reference policy with stationary state-action distribution $\nu$, and let $T$ be the temperature. Define $C=\mathbb{E}_{(s,a)\sim\nu}[\xi(s,a)\xi(s,a)^\top]$. **Regularized successor features** proceed as follows. At training time, compute the [[Successor features]] of $g_0$ for $\xi$, that is, the map $\psi^{g_0}$ satisfying

$$\psi^{g_0}(s_0,a_0)=\mathbb{E}\left[\sum_{t=0}^{\infty}\gamma^t\xi(s_t,a_t)\mid s_0,a_0,g_0\right].$$

At test time, given a reward $r$, estimate $\zeta=C^{-1}\mathbb{E}_{(s,a)\sim\nu}[r(s,a)\xi(s,a)]$, estimate the action-value function of $g_0$ by $\hat Q(s,a)=\zeta^\top\psi^{g_0}(s,a)$, and act with the Boltzmann policy with respect to $g_0$ at temperature $T$ and values $\hat Q$.

```quote
#### Definition 4 (Regularized successor features).

Regularized successor features (RSFs) is the following procedure for
regularized zero-shot RL.

Let $\varphi\colon S\times A\to{\mathbb{R}}^{d}$ be a fixed $d$-dimensional feature map. At train time, compute a successor feature map $\psi\colon S\times A\to{\mathbb{R}}^{d}$ satisfying

$$\psi(s_{0},a_{0})=\mathbb{E}\left[\sum_{t\geqslant 0}\gamma^{t}\varphi(s_{t},a_{t})\mid s_{0},a_{0},\pi_{0}\right],$$

(15)

namely, $\psi$ solves the vector-valued Bellman equation
$\psi=\varphi+\gamma P_{\pi_{0}}\varphi$.
Also denote $C\mathrel{\mathop{:}}=\varphi^{\!\top}\!\grave{\rho}\varphi=\mathbb{E}_{(s,a)\sim\rho}[\varphi(s,a)\varphi(s,a)^{\!\top}\!]$.

Then, at test time, given any reward function $r$, estimate

$$z=C^{-1}\mathbb{E}_{(s,a)\sim\rho}[r(s,a)\varphi(s,a)],$$

(16)

estimate the $Q$-function of $\pi_{0}$ for $r$ by

$$\hat{Q}(s,a)\mathrel{\mathop{:}}=z^{\!\top}\!\psi(s,a)$$

(17)

and apply the Boltzmann policy
$\hat{\pi}=\mathrm{Bolt}_{\pi_{0}}(\hat{Q})$.
```

> [!notation]
> - $g_0$ — the reference policy.
> - $\nu$ — the stationary distribution of state-action pairs under $g_0$.
> - $T$ — the temperature of the Boltzmann policy and the KL regularization.
> - $\psi^{g_0}$ — the successor features of $g_0$ for the feature map $\xi$.
> - $C$ — the covariance matrix of the features under $\nu$: $C=\mathbb{E}_{(s,a)\sim\nu}[\xi(s,a)\xi(s,a)^\top]$.
> - $\zeta$ — the weight vector obtained by projecting the reward onto the features.
> - $\hat Q$ — the estimated action-value function at test time.

## Remarks

- The source writes the feature map as `\varphi`, the reference policy as `\pi_{0}`, the stationary state-action distribution as `\rho`, the task weight as `z` and the policy as `\pi`; this note writes $\xi$, $g_0$, $\nu$, $\zeta$ and $g$, because $\varphi$ is the wiki's activation function and $\pi$ is the circle constant. The map written $\psi$ by the source is the successor feature map $\psi^{g_0}$ defined in [[Successor features]].
- The source uses the feature covariance $C$ and assumes after the definition that $C$ is the identity by a change of basis; the estimated policy depends only on the linear span of the features.
