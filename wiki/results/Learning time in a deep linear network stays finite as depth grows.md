---
type: result
summary: With a learning rate that falls as the inverse of depth, a very deep linear network learns a mode only a finite time later than a three-layer one.
rigor: heuristic
provenance: published
source: "[[saxe2013exact]]"
locator: "Section 2 and Appendix B.1, Eqs. (41) to (45)"
assumes: ["[[Whitened inputs]]", "[[Decoupled initialization]]"]
uses: ["[[The strength of a singular mode in a deep linear network obeys a scalar equation that depends on depth]]", "[[Connectivity mode]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

In the setting of [[The strength of a singular mode in a deep linear network obeys a scalar equation that depends on depth]], the largest learning rate at which the iteration stays stable falls as the depth grows, as $O\bigl(1/(L s_\alpha^2)\bigr)$ for large $L$. Taking

$$\eta = \frac{\kappa'}{L s_\alpha^2}$$

for a constant $\kappa' > 0$, the learning time at infinite depth exceeds that at depth $3$ by

$$t_\infty - t_3 \approx \frac{s_\alpha}{\kappa' \rho_\alpha(0)} ,$$

where $\rho_\alpha(0)$ is the initial strength of the mode, $\kappa'$ is small enough that the rate is below the stability threshold, and the mode counts as learned when it reaches $s_\alpha - \rho_\alpha(0)$. The difference does not grow with $L$: beyond a finite delay, depth costs no learning time.

```quote
Incorporating this dependence of the learning rate on depth, the learning time as depth approaches infinity still surprisingly remains finite: with the optimal learning rate, the difference between learning times for an $N_{l}=3$ network and an $N_{l}=\infty$ network is $t_{\infty}-t_{3}\sim O\left(s/\epsilon\right)$ for small $\epsilon$ (see Supplementary Appendix B.1). [...] Hence the difference is [...] $\approx\frac{cs}{\epsilon}$ where the final approximation is for $u_{0}=\epsilon,u_{f}=s-\epsilon$, and $\epsilon$ small. Thus very deep networks incur only a finite delay relative to shallow networks.
```

> [!notation]
> - $\kappa'$ — the constant of proportionality between the learning rate and the inverse of the largest eigenvalue of the Hessian.

## Derivation

The source computes the Hessian of the energy on the symmetric submanifold of mode strengths, finds an eigenvector with all entries equal, and evaluates its eigenvalue at the mode strength that maximises it over the trajectory. That gives the scaling of the largest eigenvalue, and hence of the largest stable learning rate. The source then sets the learning rate inversely proportional to that largest eigenvalue with a proportionality constant it writes as $c$, so that the rate is $1/c$ times the inverse of the largest eigenvalue and $c = 1/\kappa'$ here. Substituting that rate into the exact integrals of the three-layer and infinite-depth solutions gives the two learning times, and their difference reduces to the two boundary terms $s_\alpha/(\kappa' \rho_\alpha(0)) - s_\alpha/\bigl(\kappa' (s_\alpha - \rho_\alpha(0))\bigr)$, which for a small initial strength is the expression above.

## Remarks

- The exact solution of [[The strength of a singular mode in a deep linear network obeys a scalar equation that depends on depth]] is a theorem; what is estimated here is the largest learning rate a discrete implementation can use, which the source derives from the largest eigenvalue of the Hessian rather than proving is optimal.
- At a fixed learning rate the same equation gives a learning time that tends to zero with depth, but a fixed rate is above the stability threshold of a deep enough network, so the two statements are about different regimes.
- The statement counts iterations, not computation: one iteration of a deep network costs more than one iteration of a shallow one, which the source points out explicitly.
