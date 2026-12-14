---
type: result
summary: "For almost all data separable by a positive semidefinite classifier and the exponential loss, gradient descent on the factorization reaches a stationary point of the minimum-norm margin problem, under convergence-in-direction conditions."
rigor: proved
kind: theorem
provenance: published
source: "[[gunasekar2018characterizing]]"
locator: "Theorem 8"
assumes: ["[[Linear predictor]]", "[[Data separable by a positive semidefinite classifier]]", "[[Full-rank initialization of a square factorization]]", "[[Exponential loss]]", "[[Gradient descent (definition)]]", "[[No explicit regularization]]", "[[Infinite training time]]", "[[Convergence to a global minimum that fits the data]]"]
shows: ["[[Implicit bias]]"]
review: draft
---

Consider a [[linear predictor]] $W$ written as $W = UU^\top$ with $U \in \mathbb{R}^{d \times d}$, trained on data that is [[Data separable by a positive semidefinite classifier|separable by a positive semidefinite classifier]] with the [[exponential loss]] by [[Gradient descent (definition)|gradient descent]] on the factorized objective. Let the initialization $U_0$ be full rank. For almost all such datasets, if the sequence of linear predictors $W_t$ minimizes the training loss, and the updates $U_t$ and the gradients $\nabla \mathcal{L}(W_t)$ converge in direction, then the limit direction of the factors,

$$\bar{U}_\infty = \lim_{t\to\infty} \frac{U_t}{\lVert U_t \rVert_\star} ,$$

is a scaling of a first-order stationary point of

$$\min_{U} \lVert U \rVert_2^2 \quad \text{subject to} \quad \forall n,\; y_n \langle UU^\top, X_n \rangle \ge 1 ,$$

where $\lVert \cdot \rVert_2$ is the spectral norm and $\lVert \cdot \rVert_\star$ the nuclear norm. Any global minimum of that problem gives a predictor of minimum nuclear norm among positive semidefinite classifiers with unit margins, and, without rank constraints on $U$, every second-order stationary point of the factorized problem is a global minimum. The characterization is robust to the initialization and the step size: it holds for any full-rank initialization and any finite step-size sequence, under the convergence conditions the statement assumes.

```quote
For almost all datasets $\{X_{n},y_{n}\}_{n=1}^{N}$ separable by a p.s.d. linear classifier, consider the gradient descent iterates ${U_{(t)}}$ in eq. (18) for minimizing $\bar{\mathcal{L}}(U)$ with the exponential loss $\ell(u,y)=\exp(-uy)$ and the corresponding sequence of linear predictors ${W_{(t)}}$ in eq. (19). For any full rank initialization ${U_{(0)}}$ and any finite step-size sequence $\{\eta_{t}\}_{t}$, if ${W_{(t)}}$ asymptotically minimizes $\mathcal{L}$, i.e., $\mathcal{L}({W_{(t)}})\to 0$, and additionally the updates ${U_{(t)}}$ and the gradients $\nabla\mathcal{L}({W_{(t)}})$ converge in direction, then the limit direction [...] is a scaling of a first order stationary point (f.o.s.p) of the following non-convex optimization problem
```

> [!notation]
> - $\bar{U}_\infty$ — the limit direction of the factors of the factorization, if it exists.
> - $U$ — the matrix of factors, with the predictor $W = UU^\top$; $\lVert U \rVert_2$ its spectral norm and $\lVert U \rVert_\star$ its nuclear norm, the sum of its singular values.

## Proof

In the source, Theorem 8. The proof shows that the direction of the updates approaches the stationary points of the nuclear-norm margin problem, and the remark after it identifies the global minima of that problem with the minimum-nuclear-norm predictors of unit margin.

## Remarks

- The statement needs two convergence conditions beyond the loss going to zero: the updates $U_t$ and the gradients $\nabla \mathcal{L}(W_t)$ must converge in direction. The source states that relaxing this condition is of interest for future work, and that convergence in direction is necessary for the characterization to be relevant.
- The conclusion is about a first-order stationary point, not its global minimum: the source expects the stronger result that the limit is a minimum-nuclear-norm predictor, and says showing it is of interest for future work.
- This is the factorized companion of [[Steepest descent in a norm converges to the maximum-margin separator of its ball]] and [[Mirror descent converges to the minimum Bregman divergence interpolator]]: for the factorized problem the characterization is robust to the step size and the initialization only under the convergence conditions, and only up to a stationary point.
- For the squared loss the source notes that the bias towards the minimum nuclear norm is not exact at finite step sizes and finite initialization, since zero is a saddle point of the factorized objective; the theorem is for the exponential loss.