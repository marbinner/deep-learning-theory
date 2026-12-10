---
type: result
summary: A fixed point is locally stable exactly when every eigenvalue of the gain-weighted derivative matrix is below one, and overall stability also needs a population-average condition; the local crossing is the transition to chaos.
rigor: heuristic
provenance: published
source: "[[kadmon2015transition]]"
locator: "Section III.3, Eqs. (22) and (23)"
assumes: ["[[Random recurrent rate network]]", "[[Large network limit]]"]
independent-of: ["data", "target", "objective", "algorithm"]
shows: ["[[Chaotic dynamics]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Let a [[Random recurrent rate network]] have a fixed point, and let $\varphi$ be its transfer function. Linearize the dynamics around the fixed point. The fixed point is stable against local perturbations exactly when every eigenvalue of the matrix

$$
M = g^2\bigl\langle (\varphi')^2 \bigr\rangle
$$

has real part below one, where the average is over the distribution of the local fields at the fixed point. When an eigenvalue crosses one, the fixed point becomes unstable, and the source identifies this instability with the transition to asynchronous [[Chaotic dynamics]].

> [!notation]
> - $M$ — the stability matrix: the squared gain times the mean squared derivative of the transfer function at the fixed point.

```quote
In Appendix C we show that the matrix $\mathbf{G}$ is

$$\mathbf{G}(\omega_{1,},\omega_{2})=[(1+i\omega_{1})(1+i\omega_{2})I-\mathbf{M}]^{-1}$$

(22)

where

$$M_{kl}=g_{kl}^{2}\left\langle(\phi^{\prime}){}^{2}\right\rangle.$$

(23)

Thus, the fixed points are stable provided the real parts of all eigenvalues
of the $P$ dim matrix $\mathbf{M}$ are all less than $1$. In general,
$\mathbf{M}$ is not symmetric; however, the largest (in absolute
value) of the eigenvalues is real. We will call $\mathbf{M}$ the
stability matrix. [...] On the other hand, as we will show below, the instability
in (22) signals a transition an asynchronous chaotic
state.
```

## Derivation

The source derives the linear response of the network to an infinitesimal local field. The mean square susceptibility obeys Eq. (22), whose poles are the eigenvalues of $M$; a perturbation grows when a pole has positive real part, which is the condition that an eigenvalue of $M$ exceeds one. The source states that this instability, unlike the instability of the population-averaged activity, signals a transition to an asynchronous chaotic state (Section III.3). The derivation is a mean-field calculation in the limit of many units, not a rigorous proof.

## Remarks

- The statement is about local perturbations, not about the uniform mode. The source requires a second condition for stability against perturbations that are uniform within a population (Eq. (19)); the two conditions together are needed for the fixed point to be stable.
- The matrix $M$ is not symmetric in a network with several populations, so its largest eigenvalue is real but its eigenvectors need not be orthogonal. For one population, $M$ is the scalar $g^2\langle(\varphi')^2\rangle$.
- The source writes the transfer function as `\phi` and the stability matrix as `\mathbf{M}`; this page writes $\varphi$ and $M$.
