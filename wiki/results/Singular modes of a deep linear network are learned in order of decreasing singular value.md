---
type: result
summary: For a training-aligned student the modes are learned from the largest singular value downwards, because the time to reach half of a mode's final strength falls as its singular value grows.
rigor: proved
kind: corollary
provenance: published
source: "[[lampinen2019analytic]]"
locator: "Section 3.1, Eq. (9)"
assumes: ["[[Whitened inputs]]"]
uses: ["[[Training-aligned initialization]]", "[[Input-output correlation matrix]]", "[[Connectivity mode]]", "[[The learning time of a singular mode is inversely proportional to its singular value]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

Let a three-layer deep linear network have [[whitened inputs]], [[input-output correlation matrix]] $C = \sum_{\alpha} s_\alpha u_\alpha v_\alpha^\top$ and a [[training-aligned initialization]] with initial strength $\rho_0$. Then the strength of mode $\alpha$ at time $t$ is

$$\rho_\alpha(t) = \frac{s_\alpha \exp(2\eta s_\alpha t)}{\exp(2\eta s_\alpha t) - 1 + s_\alpha/\rho_0} ,$$

and the time at which it reaches half of its final strength, $\rho_\alpha(t) = s_\alpha/2$, is

$$t_{1/2} = \frac{1}{2\eta s_\alpha} \log \Bigl( \frac{s_\alpha}{\rho_0} - 1 \Bigr) .$$

For $s_\alpha \gg \rho_0$ this falls roughly as $1/s_\alpha$ as the singular value grows, so the modes of the training data are learned from the largest singular value downwards: at any time the modes with the largest singular values have advanced furthest, and the smaller ones rise later.

## Proof

The learning curve is Equation (9) of the source, which is the curve of [[The learning time of a singular mode is inversely proportional to its singular value]] with the common initial strength $\rho_0$ in place of $\rho_\alpha(0)$. Setting $\rho_\alpha(t) = s_\alpha/2$ in the inverse of that curve gives $t_{1/2}$.

## Remarks

- The source describes the consequence as a wave of learning that sweeps from the largest singular values to the smallest as training proceeds.
- The result is stated for a student that already has the singular vectors of the data. The source reports that a randomly initialized student follows the same order with a lag, because it must align its singular vectors with the data's first, and that the lag is longer for deeper networks.
- The expression for $t_{1/2}$ describes a mode that starts below half of its final value, $s_\alpha > 2\rho_0$. The time is not monotone in $s_\alpha$ when $s_\alpha$ is within a small factor of $\rho_0$: there every mode starts near its final value, and the ordering applies to the modes that start well below it.
