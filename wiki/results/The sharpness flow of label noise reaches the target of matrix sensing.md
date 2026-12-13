---
type: result
summary: Under label noise on matrix sensing, as the step size goes to zero the SGD iterates follow, on the slow time scale, the sharpness flow on the interpolation manifold, whose product converges to the target.
rigor: proved
kind: theorem
provenance: published
source: "[[stephanovitch2026label]]"
locator: "Propositions 3, 4, 5 and 6; Proposition 28 in Appendix C"
assumes: ["[[Matrix sensing (definition)]]", "[[Squared loss]]", "[[No explicit regularization]]", "[[Label-noise stochastic gradient descent]]", "[[Full-row-rank common initialization of a matrix factorization]]", "[[Gaussian sensing matrices]]", "[[Noiseless labels]]"]
independent-of: []
shows: ["[[Implicit bias]]"]
models: ["[[Matrix sensing]]"]
review: draft
---

Consider [[Matrix sensing (definition)|matrix sensing]] of a fixed target $M_\star \in \mathbb{R}^{d_1 \times d_2}$ of rank $r$ from $n$ noiseless Gaussian measurements $y = \mathcal{A}(M_\star)$, with the predicting matrix written as a product $M = UV^\top$ of factors of width $m \ge d_1 + d_2$, trained on the [[Squared loss|squared loss]] with [[No explicit regularization|no explicit penalty]], and let the stacked factors of a [[Full-row-rank common initialization of a matrix factorization|common full-row-rank initialization]] have full row rank. Let $Y(s) = (U(s), V(s))$ run on the interpolation manifold $\Gamma_y = \{(U, V) : \mathcal{A}(UV^\top) = y\}$ along the **sharpness flow**, the projected gradient flow of the Laplacian $\Delta L$ of the training loss,

$$\frac{\mathrm{d}Y}{\mathrm{d}s}=-\frac{\sigma^{2}}{4}\operatorname{grad}_{\Gamma_{y}}\Delta L(Y)\qquad Y(0)=\Phi(W_{0}),$$

where $\sigma$ is the magnitude of the label perturbations, $\operatorname{grad}_{\Gamma_y}$ is the Euclidean gradient projected onto the tangent space of $\Gamma_y$, and $\Phi(W_0)$ is the feasible endpoint of the deterministic factor flow from the initialization $W_0$, which the source's Proposition 29 shows is defined and regular when $\mathcal{A}$ has full row rank and $W_0$ has full row rank. Then, on the high-probability Gaussian sensing event of the separation theorem, writing $L$ for the training loss and $J$ for

$$J(U,V)=\frac{1}{2}\left(\operatorname{tr}(U^\top \mathbf{S}_{\mathrm{L}}U)+\operatorname{tr}(V^\top \mathbf{S}_{\mathrm{R}}V)\right),\qquad \mathbf{S}_{\mathrm{L}}=\frac{1}{n}\sum_{i=1}^{n}A_{i}A_{i}^\top,\qquad \mathbf{S}_{\mathrm{R}}=\frac{1}{n}\sum_{i=1}^{n}A_{i}^\top A_{i},$$

the four claims hold, in the order of the source:

1. **(Slow-time limit, Proposition 3.)** Under the regularity conditions the source verifies in its Appendix D, for every fixed time $s > 0$, the iterates $W_k^\eta$ of [[Label-noise stochastic gradient descent|label-noise SGD]] at step size $\eta$ satisfy

$$W^{\eta}_{\lfloor s/\eta^{2}\rfloor}\;\xrightarrow[\eta\to 0]{\mathbb{P}}\;Y(s),$$

so on the slow time scale $s$ measured in units of $\eta^2$, as $\eta \to 0$ under the regularity conditions the source verifies in its Appendix D, the iterates follow the sharpness flow.

2. **(Hessian trace, Proposition 4.)** At every point of the interpolation manifold the Laplacian of the loss is twice the explicit function of the factors,

$$\Delta L(U,V)=2J(U,V)\qquad\text{for every }(U,V)\in\Gamma_{y}.$$

3. **(Weighted nuclear norm, Proposition 5.)** If $\mathbf{S}_{\mathrm{L}}, \mathbf{S}_{\mathrm{R}} \succ 0$, then for every matrix $M$,

$$\min_{(U,V)\in\Gamma_{y}}J(U,V)=\min_{\mathcal{A}(M)=y}\bigl\lVert \mathbf{S}_{\mathrm{L}}^{1/2}M\mathbf{S}_{\mathrm{R}}^{1/2}\bigr\rVert_{\star},$$

and in the Gaussian sensing regime of the separation theorem, if $n \ge Cr(d_1 + d_2)$, then with high probability $M_\star$ is the unique minimizer.

4. **(Convergence, Proposition 6.)** The projected gradient flow of $J$ on $\Gamma_y$,

$$\frac{\mathrm{d}Y}{\mathrm{d}t}=-\operatorname{grad}_{\Gamma_{y}}J(Y),\qquad Y(0)=\Phi(W_{0}),$$

is defined for all $t \ge 0$ and, writing $Y(t) = (U_t, V_t)$, its product converges to the target, $U_t V_t^\top \to M_\star$. Proposition 28 of the source proves this conclusion from any feasible factor pair whose stacked factor matrix has full row rank, under the four fixed-instance assumptions the source lists at the beginning of its Appendix C: $\mathcal{A}$ has full row rank, $\mathbf{S}_{\mathrm{L}}, \mathbf{S}_{\mathrm{R}} \succ 0$, $M_\star$ is the unique minimizer of the weighted nuclear norm, and the generic transversality property proved there holds.

```quote
###### Proposition 3 (Slow-time limit of label noise SGD).

Let $W_{k}^{\eta}$ be the label noise SGD iterates with step-size $\eta$. Under the regularity conditions established in appendix D, for every fixed time $s>0$, [...] We call the deterministic flow in Equation (17) the sharpness flow. [...]

###### Proposition 6 (The sharpness flow reaches the recovering solution).

Consider the high-probability Gaussian sensing event used in Theorem 1. The projected gradient flow [...] is defined for all $t\geq 0$ and, writing $Y(t)=(U_{t},V_{t})$, [...] Proposition 28 proves this conclusion from any factorization whose stacked factor matrix has full row rank.
```

> [!notation]
> - $M_\star$ — the target matrix that the measurements determine; the source writes it `M_{\star}`.
> - $U$ — the left factor of the product $M = UV^\top$, of size $d_1 \times m$.
> - $V$ — the right factor of the product, of size $d_2 \times m$.
> - $\Gamma_y$ — the interpolation manifold: the set of factor pairs whose product fits the measurements.
> - $Y$ — a point of the interpolation manifold along the flow, written $Y(s) = (U(s), V(s))$.
> - $s$ — the slow time of the sharpness flow, measured in units of $\eta^2$; distinct from the training sample, which this note does not use.
> - $\Phi$ — the map that sends a factor pair to the feasible endpoint of the deterministic factor flow started from it; $\Phi(W_0)$ is where the sharpness flow starts.
> - $W_{0}$ — the stacked matrix of the two initial factors, of full row rank.
> - $\Delta L$ — the Laplacian of the training loss, the trace of its Hessian.
> - $J$ — the explicit function of the factors whose twice-fold value is the Laplacian of the loss at an interpolator.
> - $\mathbf{S}$ — a measurement-weighted matrix of the factors, with a label subscript: $\mathbf{S}_{\mathrm{L}} = \frac{1}{n}\sum_i A_i A_i^\top$ weights the left factors and $\mathbf{S}_{\mathrm{R}} = \frac{1}{n}\sum_i A_i^\top A_i$ weights the right factors; the source writes them `S_L` and `S_R`.
> - $\operatorname{grad}_{\Gamma_y}$ — the Euclidean gradient of a function projected onto the tangent space of $\Gamma_y$.
> - $C$ — a numerical constant, independent of the problem sizes.

## Proof

Sections 3.2 and 3.3 and Appendices C and D of the source. The slow-time limit (Proposition 3) is the main theorem of the framework the source cites as [19], built on [16], applied to this setting: the regularity conditions are verified in Appendix D. The identity $\Delta L = 2J$ (Proposition 4) is Proposition 14 of the source, a direct computation of the Hessian of the squared loss at a point where every residual vanishes. The weighted nuclear norm identity (Proposition 5) is Proposition 16 with Proposition 34 for the uniqueness of the minimizer, and the convergence (Proposition 6) is Proposition 28: the trajectory stays bounded and regular, converges to a constrained critical point, and at a critical point other than $M_\star$ the first-order conditions force an expanding direction that makes the factors grow exponentially, contradicting boundedness; full row rank of the stack is what puts that direction in the factors.

## Remarks

- The flow is the mechanism behind part (b) of [[Label-noise SGD recovers a low-rank matrix that gradient descent does not]]: the slow-time limit says the iterates track the sharpness flow for a number of steps of order $\eta^{-2}$, and the convergence says the flow's product reaches the target, so label noise SGD reaches any fixed relative accuracy.
- The sharpness flow is the label-noise analogue of the regularizers of [[Implicit regularizer of label-noise SGD]] and [[Sharpness-penalizing regularizer of label-noise SGD]]: the noise keeps the iterates moving on the interpolation manifold in the direction of the Laplacian of the loss, and here that motion is shown to descend an explicit function of the factors whose minimizers are the minimizers of a data-weighted nuclear norm.
- The convergence claim is asymptotic in the step size: the tracking of the flow holds as $\eta \to 0$ with the number of steps of order $\eta^{-2}$, under the regularity conditions the source verifies in its Appendix D.
- The source notes that the sharpness objective is not convex and can have spurious constrained critical points (Appendix C.1), so the convergence is proved by an argument that rules out every critical point but the target rather than by convexity.
- Under Gaussian sensing the weighted nuclear norm is close to a multiple of the nuclear norm ($\mathbb{E}[S_L] = d_2 I_{d_1}$ and $\mathbb{E}[S_R] = d_1 I_{d_2}$), so minimizing the sharpness approximately asks for a low-nuclear-norm interpolator, as the source reads it (Section 3.3 of [[stephanovitch2026label]]).