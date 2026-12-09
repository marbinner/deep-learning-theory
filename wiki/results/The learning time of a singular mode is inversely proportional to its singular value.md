---
type: result
summary: On a decoupled initialization the strength of a singular mode follows a sigmoid whose learning time is inversely proportional to the singular value.
rigor: proved
kind: proposition
provenance: published
source: "[[saxe2013exact]]"
locator: "Section 1.3, Eqs. (10) to (12)"
assumes: ["[[Whitened inputs]]", "[[Decoupled initialization]]"]
uses: ["[[Connectivity mode]]", "[[Gradient flow on a three-layer linear network decouples into one system per singular mode]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

In the setting of [[Gradient flow on a three-layer linear network decouples into one system per singular mode]], with a decoupled initialization in which $a^\alpha_0 = \beta^\alpha_0$, the number of iterations for the strength $\rho_\alpha$ of mode $\alpha$ to travel from $\rho_\alpha(0)$ to $\rho_\alpha(t)$ is

$$t = \frac{1}{2\eta s_\alpha} \log \frac{\rho_\alpha(t)\bigl(s_\alpha - \rho_\alpha(0)\bigr)}{\rho_\alpha(0)\bigl(s_\alpha - \rho_\alpha(t)\bigr)} .$$

When the mode ends as far below the fixed point as it started above zero, $\rho_\alpha(t) = s_\alpha - \rho_\alpha(0)$, this is

$$t = \frac{1}{\eta s_\alpha} \log \frac{s_\alpha - \rho_\alpha(0)}{\rho_\alpha(0)} \approx \frac{1}{\eta s_\alpha} \log \frac{s_\alpha}{\rho_\alpha(0)} = O\Bigl(\frac{1}{\eta s_\alpha}\Bigr)$$

for a small initial strength $\rho_\alpha(0) \ll s_\alpha$. The strength $\rho_\alpha(t)$ rises from $\rho_\alpha(0)$ to $s_\alpha$ as a sigmoid, with a sharp transition around that time.

## Proof

In the source. Equation (10) integrates the scalar equation of the decoupled mode between $\rho_\alpha(0)$ and $\rho_\alpha(t)$, and the approximation takes the initial and final strengths symmetrically at $\rho_\alpha(0)$ and $s_\alpha - \rho_\alpha(0)$. The sigmoidal shape is Equation (12) of the source.

## Remarks

- The whole content of the result is in the factor $1/s_\alpha$: the time is set by the singular value of the mode, so a mode with twice the singular value is learned in roughly half the time, up to the logarithm.
- The time is measured in iterations of gradient descent, not in computations: one iteration of a deeper or wider network costs more, and the result says nothing about that.
- The same conclusion holds up to a logarithmic factor when the two halves of the mode start with different lengths, which the source derives in its Appendix A.
