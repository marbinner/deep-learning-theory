---
type: definition
kind: object
axis: architecture
summary: "A pair of forward and backward maps and a family of greedy policies whose product represents the successor measure of every policy in the family."
source: "[[touati2021learning]]"
locator: "Section 3, Definition 1; Section 2, Equation (1)"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

Let $M$ be a [[Discounted Markov decision process]] with discount factor $\gamma$, let $\rho$ be a measure on $\mathcal{S}\times\mathcal{A}$, and let $\mathbb{R}^m$ be the representation space. For a policy $g$, let the successor measure $M^g(s_0,a_0,\cdot)$ be the measure

$$M^g(s_0,a_0,X)=\sum_{t=0}^{\infty}\gamma^t\mathbb{P}((s_t,a_t)\in X\mid s_0,a_0,g)$$

of discounted state-action visits from $(s_0,a_0)$ under $g$. A **forward-backward representation** of $M$ with respect to $\rho$ is a pair of functions $F:\mathcal{S}\times\mathcal{A}\times\mathbb{R}^m\to\mathbb{R}^m$ and $\Upsilon:\mathcal{S}\times\mathcal{A}\to\mathbb{R}^m$, together with a family of policies $g_\zeta$ for $\zeta\in\mathbb{R}^m$, such that for all $\zeta$, $(s,a)$ and $(s_0,a_0)$,

$$g_\zeta(s)\in\arg\max_{a\in\mathcal{A}}F(s,a,\zeta)^\top\zeta,\qquad M^{g_\zeta}(s_0,a_0,\mathrm{d}s',\mathrm{d}a')=F(s_0,a_0,\zeta)^\top \Upsilon(s',a')\rho(\mathrm{d}s',\mathrm{d}a').$$

```quote
#### Definition 1 (Forward-backward representation) .

Let $Z={\mathbb{R}}^{d}$ be a representation space, and let $\rho$ be a measure on
$S\times A$.
A pair of
functions $F\colon S\times A\times Z\to Z$ and $B\colon S\times A\to Z$,
together with a parametric family of policies $(\pi_{z})_{z\in Z}$, is
called a forward-backward representation of the MDP with respect
to $\rho$, if
the following conditions hold for any $z\in Z$ and $(s,a),(s_{0},a_{0})\in S\times A$:

$\displaystyle\pi_{z}(s)=\argmax_{a}F(s,a,z)^{\!\top}\!z,\,\qquad M^{\pi_{z}}(s_{0},a_{0},\operatorname{d}\!{}s,\operatorname{d}\!{}a)=F(s_{0},a_{0},z)^{\!\top}\!B(s,a)\rho(\operatorname{d}\!{}s,\operatorname{d}\!{}a)$

(2)

where $M^{\pi}$ is the successor measure defined in (1), and
the last equality is between measures.
```

> [!notation]
> - $\rho$ — a measure on state-action pairs.
> - $\zeta$ — the task weight vector in the representation space $\mathbb{R}^m$.
> - $F$ — the forward representation $F:\mathcal{S}\times\mathcal{A}\times\mathbb{R}^m\to\mathbb{R}^m$.
> - $\Upsilon$ — the backward representation $\Upsilon:\mathcal{S}\times\mathcal{A}\to\mathbb{R}^m$.
> - $g_\zeta$ — the policy greedy with respect to $F(\cdot,\cdot,\zeta)^\top\zeta$.
> - $M^g$ — the successor measure of policy $g$: the expected discounted time spent in sets of state-action pairs.

## Remarks

- The source writes the policy family as `\pi_{z}`, the backward map as `B` and the representation dimension as `d`; this note writes $g_\zeta$, $\Upsilon$ and the feature count $m$, because $\pi$ is the circle constant, $B$ is the wiki's batch size, and $d$ is the input dimension in the wiki. The source uses a reward-free MDP with finite state-action notation; the dynamics are those of $M$.
- The equality between measures is meaningful when the support of $M^{g_\zeta}$ lies in that of $\rho$; the source says that without this the statement may be empty.
