---
type: result
summary: At a fixed time, as the isotropic initialization scale vanishes, the rescaled Gram matrices and prediction of a two-layer linear network converge to explicit hyperbolic functions of the input-output correlation matrix.
rigor: proved
kind: proposition
provenance: published
source: "[[martin2026silent]]"
locator: "Proposition 7"
assumes: ["[[Deep linear network (definition)]]", "[[Whitened inputs]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Isotropic imbalance initialization at a vanishing scale]]"]
uses: ["[[Input-output correlation matrix]]", "[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
independent-of: [target, regime]
models: ["[[Deep linear network]]"]
about: ["[[Escape from successive saddles]]", "[[Learning dynamics of deep linear networks]]"]
review: draft
---

Consider a two-layer [[deep linear network (definition)|deep linear network]] with weights $U \in \mathbb{R}^{c \times m}$ and $V \in \mathbb{R}^{d \times m}$, prediction $Z(t) = U(t)V(t)^\top$, and input-output correlation matrix $C$ ([[Input-output correlation matrix]]), trained by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] with [[Whitened inputs|whitened inputs]] and initialized as in [[Isotropic imbalance initialization at a vanishing scale|the isotropic imbalance initialization]], $U_0 = 0$, $V_0 = \sqrt{2\rho}\,Q$. Then for every fixed $t \ge 0$, as $\rho \to 0$,

$$\frac{1}{\rho} U(t)U(t)^\top \to 2\sinh(tC)\,Q Q^\top \sinh(tC)^\top, \qquad \frac{1}{\rho} V(t)V(t)^\top \to 2\cosh\bigl(t(C^\top C)^{1/2}\bigr)\,Q Q^\top \cosh\bigl(t(C^\top C)^{1/2}\bigr),$$

$$\frac{1}{\rho} Z(t) \to 2\sinh(tC)\,Q Q^\top \cosh\bigl(t(C^\top C)^{1/2}\bigr),$$

where $\sinh$ is applied to each singular value of $C$ and $\cosh$ to each eigenvalue of $(C^\top C)^{1/2}$. The eigenvalues of the Gram matrices are of order $\rho$ at finite time while their eigenspaces depend on $C$ and $Q$ and not on $\rho$, which is the source's silent-alignment phase.

```quote
###### Proposition 7 (Small initialization at fixed time).

Consider $t\geq 0$ fixed. As $\rho\to 0$, under Assumptions 1 and 1, we have:

$\displaystyle\frac{1}{\rho}\mathbf{U}(t)\mathbf{U}(t)^{\top}$ $\displaystyle\xrightarrow[\rho\to 0]{}2\sinh(t\mathbf{C})\mathbf{R}\mathbf{R}^{\top}\sinh(t\mathbf{C})^{\top},$ (21)

$\displaystyle\frac{1}{\rho}\mathbf{V}(t)\mathbf{V}(t)^{\top}$ $\displaystyle\xrightarrow[\rho\to 0]{}2\cosh\left(t(\mathbf{C}^{\top}\mathbf{C})^{1/2}\right)\mathbf{R}\mathbf{R}^{\top}\cosh\left(t(\mathbf{C}^{\top}\mathbf{C})^{1/2}\right),$ (22)

$\displaystyle\frac{1}{\rho}\mathbf{Z}(t)$ $\displaystyle\xrightarrow[\rho\to 0]{}2\sinh(t\mathbf{C})\mathbf{R}\mathbf{R}^{\top}\cosh\left(t(\mathbf{C}^{\top}\mathbf{C})^{1/2}\right),$ (23)

where $\sinh$ is applied to each singular value of $\mathbf{C}$ and $\cosh$ is applied to each eigenvalue of $(\mathbf{C}^{\top}\mathbf{C})^{1/2}$.
```

> [!notation]
> - $Z(t)$ — the prediction matrix $U(t)V(t)^\top$.

## Proof

In [[martin2026silent]], Appendix D.1, as a consequence of the closed-form solution of the dynamics in Proposition 1 of that paper.

## Remarks

- The source notes after the proposition that the rescaled expression corresponds to a linearized regime where the cubic term is subleading in the Oja flow, and that the corresponding eigenspaces become independent of the vanishing scale $\rho$; together with [[The leading singular subspace aligns at a rate set by the singular-value gap]], this gives the alignment of the singular directions at fixed time.
- The source reports that at $t=\Theta(1)$ the loss remains at its initial value while this alignment is already under way (Section 5.2.3 and Theorem 13), so the loss is not a clock for the alignment phase.
