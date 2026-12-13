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

$$t = \frac{1}{2\eta s_\alpha} \log \frac{s_\alpha - \rho_\alpha(0)}{\rho_\alpha(0)} = O\Bigl(\frac{1}{\eta s_\alpha}\Bigr)$$

in the limit $\rho_\alpha(0) \to 0$, as the source obtains by taking the initial strength at a small cutoff $\rho_\alpha(0) = \varepsilon$ and the final strength at $s_\alpha - \varepsilon$ and letting $\varepsilon \to 0$. The strength $\rho_\alpha(t)$ rises from $\rho_\alpha(0)$ to $s_\alpha$ as a sigmoid, with a sharp transition around that time.

```quote
Here $t$ is the time it takes for $u$ to travel from $u_{0}$ to $u_{f}$. If we assume a small initial condition $u_{0}=\epsilon$, and ask when $u_{f}$ is within $\epsilon$ of the fixed point $s$, i.e. $u_{f}=s-\epsilon$, then the learning timescale in the limit $\epsilon\rightarrow 0$ is $t=\tau/s\ln\left(s/\epsilon\right)=O(\tau/s)$ (with a weak logarithmic dependence on the cutoff). This yields a key result: the timescale of learning of each input-output mode $\alpha$ of the correlation matrix ${\Sigma^{31}}$ is inversely proportional to the correlation strength $s_{\alpha}$ of the mode. Thus the stronger an input-output relationship, the quicker it is learned. [...] If this product starts at a small value $u_{0}<s$, then it displays a sigmoidal rise which asymptotes to $s$ as $t\rightarrow\infty$. This sigmoid can exhibit sharp transitions from a state of no learning to full learning.
```

> [!notation]
> - $\varepsilon$ — the cutoff: the initial strength of the mode in the source's estimate of its learning time, taken small and sent to zero.

## Proof

In the source. Equation (10) integrates the scalar equation of the decoupled mode between $\rho_\alpha(0)$ and $\rho_\alpha(t)$, and the approximation takes the initial and final strengths symmetrically at $\rho_\alpha(0)$ and $s_\alpha - \rho_\alpha(0)$. The sigmoidal shape is Equation (12) of the source.

## Remarks

- The whole content of the result is in the factor $1/s_\alpha$: the time is set by the singular value of the mode, so a mode with twice the singular value is learned in roughly half the time, up to the logarithm.
- The time is measured in iterations of gradient descent, not in computations: one iteration of a deeper or wider network costs more, and the result says nothing about that.
- The same conclusion holds when the two halves of the mode start with slightly different lengths, which the source estimates in its Appendix A for a small $c_0$ (the difference of the squared lengths of the two halves) and small initial weights.
