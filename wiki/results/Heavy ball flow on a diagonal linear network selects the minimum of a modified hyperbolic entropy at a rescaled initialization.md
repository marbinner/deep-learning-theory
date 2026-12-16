---
type: result
summary: On a diagonal linear network, the heavy ball flow selects the minimizer of a modified hyperbolic-entropy potential at an effective initialization rescaled along the trajectory.
rigor: proved
kind: theorem
provenance: published
source: "[[lyu2025heavy]]"
locator: "Theorem 3.1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[More parameters than samples]]", "[[Equal halves at initialization of a diagonal linear network]]", "[[Heavy ball flow]]", "[[Convergence to a global minimum that fits the data]]", "[[Infinite training time]]"]
independent-of: []
uses: ["[[Hyperbolic entropy]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Implicit bias of gradient descent]]", "[[Implicit bias of momentum]]"]
models: ["[[Diagonal linear network]]"]
architectures: []
review: draft
---

Consider the two-layer diagonal linear network written as $f(x; \theta) = x^\top w$ with $w = w_+^2 - w_-^2$, initialized with equal halves $w_{+,j}(0) = w_{-,j}(0)$, trained on the [[Squared loss]] on $n < d$ samples by the [[Heavy ball flow|heavy ball flow]] (HBF) of order $\alpha$ with step size $\eta$ and momentum $\beta$. Suppose the predictor coefficient vector $w(\infty)$ converges to an interpolating solution $X w(\infty) = y$. Define the trajectory-dependent effective scale and linear perturbation by

$$\kappa_j(t) = w_{+,j}(0) w_{-,j}(0) \exp(-\eta \varepsilon_j(t)), \qquad \varepsilon_j(t) = \int_0^t \left(\frac{\gamma^{+}_{j}(r)}{w_{+;j}(r)} + \frac{\gamma^{-}_{j}(r)}{w_{-;j}(r)}\right) \mathrm{d}r,$$

$$\chi_j(t) = \frac{\eta}{4} \int_0^t \left(\frac{\gamma^{+}_{j}(r)}{w_{+;j}(r)} - \frac{\gamma^{-}_{j}(r)}{w_{-;j}(r)}\right) \mathrm{d}r,$$

where $\gamma^\pm_j(t)$ is the counterterm of the heavy ball flow for the half $w_\pm$. Then $w(\infty)$ minimizes the potential

$$\Lambda(w; \kappa) = \sum_{j=1}^d \Lambda_j(w, \infty; \kappa(\infty)), \qquad \Lambda_j(w, \infty; \kappa) = \Lambda_j^{\mathrm{gf}}(w; \kappa) + w_j \chi_j(\infty),$$

subject to $X w = y$, where $\Lambda_j^{\mathrm{gf}}(w; \kappa) = \frac{1}{4}\bigl(w_j \operatorname{arcsinh}(w_j/(2\kappa_j)) - \sqrt{4\kappa_j^2 + w_j^2} + 2\kappa_j\bigr)$ is the gradient-flow potential of Eq. (25) of [[lyu2025heavy]].

```quote
#### Theorem 3.1 (Implicit bias of HBF for diagonal linear networks) .

If the dynamics of diagonal linear network $f(x;\mathbf{w})=x^{T}\mathbf{w}$ where $\mathbf{w}=\mathbf{w}_{+}\odot\mathbf{w}_{+}-\mathbf{w}_{-}\odot\mathbf{w}_{-}$ follows HBF defined in Theorem 2.1 and if $\mathbf{w}(\infty)$ converges to an interpolation solution, let $\kappa_{j}(t)=\mathbf{w}_{+;j}(0)\mathbf{w}_{-;j}(0)\exp(-\eta\epsilon_{j}(t))$ where $\epsilon_{j}(t)=\int_{0}^{t}ds\left(\gamma_{;j}^{\mathbf{w}_{+}}(s)/\mathbf{w}_{+;j}(s)+\gamma_{;j}^{\mathbf{w}_{-}}(s)/\mathbf{w}_{-;j}(s)\right)$, then $\mathbf{w}(\infty)$ satisfies that

$$\mathbf{w}(\infty)=\underset{\mathbf{w}}{\arg\min}\ \Lambda(\mathbf{w};\kappa)\quad s.t.\ X\mathbf{w}=y,$$

(27)

where $\Lambda(\mathbf{w};\kappa)=\sum_{j=1}^{d}\Lambda_{j}(\mathbf{w},t=\infty;\kappa(\infty))$ with

$\displaystyle\Lambda_{j}(\mathbf{w},t;\kappa(t))=\Lambda_{j}^{\gf}(\mathbf{w};\kappa(t))+\mathbf{w}_{j}\varphi_{j}(t),\ \varphi_{j}(t)=\frac{\eta}{4}\int_{0}^{t}ds\left(\frac{\gamma_{;j}^{\mathbf{w}_{+}}(s)}{\mathbf{w}_{+;j}(s)}-\frac{\gamma_{;j}^{\mathbf{w}_{-}}(s)}{\mathbf{w}_{-;j}(s)}\right).$

(28)
```

> [!notation]
> - $\alpha$ — the order of the heavy ball flow, at which its discretization error is $O(\eta^\alpha)$.
> - $\kappa_j(t)$ — the effective scale of coordinate $j$ at time $t$; at zero momentum and step size it equals the product $w_{+,j}(0)w_{-,j}(0)$ that sets the scale of the gradient-flow potential.
> - $\varepsilon_j(t)$ — the accumulated relative counterterm of coordinate $j$; the source writes it `\epsilon_j(t)`.
> - $\gamma_j$ — the $j$-th component of the counterterm of the heavy ball flow; superscripts $+$ and $-$ denote the halves $w_+$ and $w_-$.
> - $\chi_j(t)$ — the linear symmetry-breaking perturbation of coordinate $j$; the source writes it `\varphi_j(t)`.
> - $r$ — the dummy integration variable.
> - $\Lambda$ — the modified potential whose minimum subject to $X w = y$ the limit attains; its coordinate terms are $\Lambda_j = \Lambda_j^{\mathrm{gf}} + w_j \chi_j(\infty)$, where $\Lambda_j^{\mathrm{gf}}$ is the gradient-flow potential of Eq. (25).
> - $\operatorname{arcsinh}$ — the inverse hyperbolic sine.

## Proof

The source proves Theorem 3.1 in Appendix B of [[lyu2025heavy]] by differentiating the reparametrized coordinates $w_\pm$ along the heavy ball flow, obtaining a mirror flow with time-varying potential, and integrating to the KKT conditions of the constrained minimization.

## Remarks

- The theorem says that momentum changes the implicit bias of the diagonal linear network in two ways relative to gradient flow: it rescales the effective initialization from $\kappa(0)$ to $\kappa(\infty)$, and it adds the symmetry-breaking term $w_j \chi_j(\infty)$ ([[lyu2025heavy]], Section 3.1). The source describes the complete characterization of the counterterms for diagonal linear networks as an open problem.
- In Corollary 3.2 the source evaluates the $O(\eta^2)$ flow explicitly and observes that when the squared-loss-gradient integral dominates, $\kappa(\infty) < \kappa(0)$, so the potential is closer to the $\ell_1$ norm and the limit is sparser. This is consistent with the small-parameter result of [[papazov2024leveraging]].
- The theorem is stated for the continuous approximation HBF, whose discretization error is controlled relative to the discrete heavy ball iterates by Theorem 2.1, and assumes that the limit interpolates.
