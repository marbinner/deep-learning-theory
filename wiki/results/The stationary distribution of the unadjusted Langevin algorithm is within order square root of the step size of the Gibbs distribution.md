---
type: result
summary: For an objective with a Lipschitz gradient that grows fast enough at infinity, the Langevin algorithm has a unique stationary distribution, within order square root of the step size of the Gibbs distribution.
rigor: proved
kind: theorem
provenance: published
source: "[[durmus2016nonasymptotic]]"
locator: "Theorem 10 and the consequence stated after its proof"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[Potential that grows superexponentially outside a ball]]", "[[Unadjusted Langevin algorithm]]", "[[Small constant learning rate]]", "[[Infinite training time]]"]
uses: ["[[Gibbs distribution]]", "[[Discretization bias of the Langevin algorithm]]"]
independent-of: [data, target, architecture, initialization]
quantity: ["[[Discretization bias of the Langevin algorithm]]"]
about: ["[[Langevin dynamics]]"]
review: draft
---

Let the training objective $\mathcal{L}$ satisfy [[Lipschitz gradient of the training objective|a Lipschitz gradient]] and [[Potential that grows superexponentially outside a ball|grow at least as a power of the distance from its minimizer outside a ball]]. Then, for every constant step size $\eta < 1/U$, where $U$ is the Lipschitz constant of the gradient, the [[Unadjusted Langevin algorithm|unadjusted Langevin algorithm]] has a unique stationary distribution, and its [[Discretization bias of the Langevin algorithm|discretization bias]] — its total variation distance from the [[Gibbs distribution]] $\mu_\beta$ — is at most a constant, independent of $\eta$, times $\sqrt{\eta}$.

```quote
Assume L 1 and H 1. Then, for all $p\geq 1$, $x\in\mathbb{R}^{d}$ and $\gamma\in\left(0,L^{-1}\right)$, we have [...] Moreover, $R_{\gamma}$ has a unique invariant distribution $\pi_{\gamma}$ [...] Note that Theorem 10 implies that there exists a constant $C\geq 0$ which does not depend on $\gamma$ such that $\|\pi-\pi_{\gamma}\|_{V^{1/2}}\leq C\gamma^{1/2}$.
```

## Proof

The source proves the bound for the Euler–Maruyama chain by a drift condition and a Foster–Lyapunov argument (Theorem 10). The bound is in the weighted total variation norm with weight the square root of the Lyapunov function, and since that weight is at least one it also bounds the total variation distance.

## Remarks

- The source writes the step size as `γ`, the target as `π`, the stationary distribution as `π_γ` and the weighted norm as `V^{1/2}`; they are $\eta$, $\mu_\beta$, the stationary distribution and the total variation distance here. The source's Lipschitz constant `L` is $U$ here, the wiki's symbol for the curvature bound of the gradient.
- The bound the source proves is of order $\sqrt{\eta}$ in its weighted norm. The source notes that a bound of order $\eta$ holds for smooth observables under stronger smoothness (Remark 11), but its uniform total variation bound is $\sqrt{\eta}$.
- The statement is about the stationary distribution, reached as the number of steps goes to infinity; it says nothing about the distribution after a finite number of steps.
- The algorithm here is the unadjusted Langevin algorithm with the exact gradient. The source does not analyse the version with a minibatch gradient, which is [[Stochastic gradient Langevin dynamics]].
