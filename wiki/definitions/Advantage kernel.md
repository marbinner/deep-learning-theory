---
type: definition
kind: object
summary: "The symmetric positive semidefinite matrix whose quadratic form gives the squared L2 norm of the advantage function of a reward under a fixed policy."
source: "[[ollivier2025which]]"
locator: "Section 5, Definition 7, Equations (23) and (24)"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

Let $g_0$ be a policy of a [[Discounted Markov decision process]] with stationary distribution $\nu$ of state-action pairs. For a reward $r$, let $D^{g_0}_r(s,a)=Q^{g_0}_r(s,a)-V^{g_0}_r(s)$ be its advantage function under $g_0$. The **advantage kernel** $\mathcal{A}_{g_0}$ is the symmetric positive semidefinite matrix (or kernel, for infinite state spaces) such that

$$\lVert D^{g_0}_r\rVert^2_{L^2(\nu)}=r^\top\mathcal{A}_{g_0}r$$

for every reward $r$.

```quote
#### Definition 7.

Let $\pi$ be a fixed policy with invariant distribution $\rho$, and consider the map that to any reward
function $r$ associates
the norm $\left\lVert A^{\pi}_{r}\right\rVert^{2}_{L^{2}(\rho)}$ of its advantage function.
Since the $Q$-function is linear in $r$ for a given $\pi$, this is a
quadratic function of $r$ for fixed $\pi$.

Therefore, there exists a symmetric positive semi-definite matrix66
6

or
positive semi-definite kernel
for infinite state spaces $S$ $\mathcal{A}_{\pi}$ of size $(\#S\times\#A)\times(\#S\times\#A)$ such that

$$\left\lVert A^{\pi}_{r}\right\rVert^{2}_{L^{2}(\rho)}=r^{\!\top}\!\mathcal{A}_{\pi}r$$

(23)

for any $r$. We call this matrix the advantage kernel of policy
$\pi$.
```

> [!notation]
> - $g_0$ — the fixed policy whose advantage kernel is defined.
> - $\nu$ — the stationary distribution of state-action pairs under $g_0$.
> - $D^{g_0}_r$ — the advantage function of reward $r$ under $g_0$, $D^{g_0}_r(s,a)=Q^{g_0}_r(s,a)-V^{g_0}_r(s)$.
> - $\mathcal{A}_{g_0}$ — the advantage kernel of $g_0$.

## Remarks

- The source writes the policy as `\pi`, the stationary distribution as `\rho` and the advantage function as `A^{\pi}_{r}`; this note writes $g_0$, $\nu$ and $D^{g_0}_r$, because `\pi` is the circle constant and the wiki writes the action space as $\mathcal{A}$. The source writes the diagonal matrix of `\rho` as `\grave{\rho}` and gives `\mathcal{A}_{\pi_0}=(\Delta^{-1})^\top(\grave{\rho}-\pi_0^\top\grave{\rho}_S\pi_0)\Delta^{-1}` for the Laplacian `\Delta=I-\gamma P_{\pi_0}`.
