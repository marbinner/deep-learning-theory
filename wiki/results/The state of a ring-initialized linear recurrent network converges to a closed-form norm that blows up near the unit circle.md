---
type: result
summary: With the eigenvalues of the diagonal recurrent matrix uniform on a ring of radii below one, the expected squared norm of the state of a linear recurrent network converges to a closed form that blows up as the ring nears the unit circle.
rigor: proved
kind: proposition
provenance: published
source: "[[orvieto2023resurrecting]]"
locator: "Proposition 3 (Forward-pass blow-up)"
assumes: ["[[Linear recurrent network (definition)]]", "[[Uniform eigenvalues on a ring]]", "[[Constant or white-noise input]]", "[[Glorot initialization]]"]
independent-of: [target, objective, algorithm, regime]
models: ["[[Linear recurrent networks]]"]
review: draft
---

Let a [[Linear recurrent network (definition)|linear recurrent network]] have a diagonal recurrent matrix $A = \operatorname{diag}(\zeta_1, \dots, \zeta_m)$ whose eigenvalues are drawn independently and uniformly on the ring between radii $r_{\min} < r_{\max} < 1$, an input matrix $U$ drawn by [[Glorot initialization]], and an input sequence that is either constant or white noise. Then the expected squared norm of the state converges as the number of steps $k \to \infty$ to

$$\mathbb{E}\bigl[\lVert h_\infty \rVert^2\bigr] = \frac{1}{r_{\max}^2 - r_{\min}^2} \log\left(\frac{1 - r_{\min}^2}{1 - r_{\max}^2}\right) \mathbb{E}\bigl[\lVert U x \rVert^2\bigr].$$

The factor is the expectation over the ring of the geometric sum $\sum_{n \ge 0} r^n$ with $r = |\zeta|^2$: each eigenvalue contributes a geometric series whose ratio is its squared radius, and the factor averages it over the uniform distribution of $r$ on $[r_{\min}^2, r_{\max}^2]$. When the ring approaches the unit circle, $r_{\max}^2 - r_{\min}^2 = \varepsilon \to 0$ and $1 - r_{\max}^2 = \rho$, the factor tends to $1/\rho$: initializing an eigenvalue at radius $r$ close to $1$ amplifies the state by the factor $1/(1 - r^2)$, because the contributions of the earlier inputs take longer to decay. This is the forward-pass blow-up that the source's normalization of the input, a learned per-coordinate scale initialized at $\sqrt{1 - |\zeta_i|^2}$, is designed to remove.

> [!notation]
> - $h_\infty$ — the state of the recurrence after infinitely many steps; the source writes `x` with the limit taken as $k \to \infty$.
> - $\rho$ — the distance $1 - r_{\max}^2$ from the outer radius of the ring to the unit circle.
> - $\varepsilon$ — the width $r_{\max}^2 - r_{\min}^2$ of the ring in squared radii.
> - $r$ — the squared radius $|\zeta|^2$ of an eigenvalue, uniform on $[r_{\min}^2, r_{\max}^2]$ in the proof; the source also writes $r$ for a radius itself, as the remark on Eq. (5) does.

```quote
Let $\Lambda$ be diagonal with eigenvalues sampled uniformly on the ring in $\mathbb{C}$ between circles of radii $r_{\min}<r_{\max}<1$. Then, under constant or white-noise input and Glorot input projection, we have that the squared norm of the state $x_{k}$ converges as $k\to\infty$ to the following quantity. [...] $$\mathbb{E}[\|x_{\infty}\|^{2}_{2}]=\frac{1}{r_{\max}^{2}-r_{\min}^{2}}\log\left(\frac{1-r_{\min}^{2}}{1-r_{\max}^{2}}\right)\mathbb{E}[\|Bu\|_{2}^{2}].$$
```

## Proof

In the source, Proposition 3 and its proof in Appendix F.2. For the constant input the expected squared norm is a double sum over the powers of $A$; the phases of the eigenvalues are uniform and independent of the radii, so the cross terms with different powers cancel in the expectation over the phase and only the terms with equal powers survive, leaving $\mathbb{E}\bigl[\sum_{n \ge 0} r^n\bigr] = \mathbb{E}\bigl[1/(1-r)\bigr]$ with $r = |\zeta|^2$ uniform on $[r_{\min}^2, r_{\max}^2]$, which integrates to the stated factor. The white-noise input kills the cross terms $\mathbb{E}[x_{\tau-m} x_{\tau-n}^{\star\top}]$ for $m \ne n$ directly, and the rest of the computation is the same. The source verifies the formula numerically (Figure 9).

## Remarks

- The source writes the state `x`, the input `u` and the input matrix `B`; this note writes them $h_\tau$, $x_\tau$ and $U$, as the [[Linear recurrent network (definition)|definition]] does.
- The statement is about the expected squared norm at initialization, over the draw of the eigenvalues and of the input matrix, for an input that is constant or white noise; it is not a statement about trained networks, and the source's own derivation of the normalization uses the white-noise case (Section 3.4, Eq. (6)).
- The factor diverges as $r_{\max} \to 1$ for a ring of any width, and the source reads the limit $r_{\min} = r_{\max} = r$ as the blow-up by $1/(1-r^2)$ of an eigenvalue at radius $r$ close to the unit circle (Eq. (5) of the source). Here $r$ is the radius itself, not its square.
- The condition $r_{\max} < 1$ keeps the geometric series convergent; at $r_{\max} = 1$ the state does not converge for a constant input. The source's experiments with the normalization reach $r_{\max} = 0.999$ without degradation (Section C.2, Table 5).