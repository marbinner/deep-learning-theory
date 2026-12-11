---
type: result
summary: On separable data with the exponential loss, steepest descent in any norm converges in direction to the maximum-margin separator of the unit ball of that norm.
rigor: proved
kind: theorem
provenance: published
source: "[[gunasekar2018characterizing]]"
locator: "Theorem 6"
assumes: ["[[Linearly separable data]]", "[[Linear predictor]]", "[[Exponential loss]]", "[[No explicit regularization]]", "[[Steepest descent in a norm]]", "[[Infinite training time]]"]
independent-of: [initialization]
shows: ["[[Implicit bias]]"]
quantity: []
review: draft
---

Let the data be [[linearly separable data]] with labels $y_i \in \{-1, 1\}$, and let training minimize the training loss of a [[linear predictor]] with the [[exponential loss]], $\mathcal{L}(w) = \sum_{i=1}^n \exp(-y_i w^\top x_i)$, with no penalty. Let training run [[steepest descent in a norm]] with respect to any fixed norm $\lVert \cdot \rVert$, with dual norm $\lVert \cdot \rVert_\star$. For every initialization $w_0$ and every bounded step-size sequence with

$$\eta_t \le \min\left\{\eta_+, \; \frac{1}{M^2 \mathcal{L}(w_t)}\right\}, \qquad M = \max_i \lVert x_i \rVert_\star ,$$

where $\eta_+ < \infty$ is any finite upper bound, the normalized margins converge to the largest margin the unit ball of the norm allows,

$$\lim_{t\to\infty} \min_i \frac{y_i \, w_t^\top x_i}{\lVert w_t \rVert} = \max_{\lVert w \rVert \le 1} \min_i \; y_i \, w^\top x_i .$$

When the maximum-margin point of the ball is unique, the direction of the iterates converges to it: $\lim_{t\to\infty} w_t / \lVert w_t \rVert = w^\star$, the maximum-$\lVert \cdot \rVert$-margin separator.

```quote
For any separable dataset $\{x_{n},y_{n}\}_{n=1}^{N}$ and any norm $\lVert\cdot\rVert$, consider the steepest descent updates from eq. (12) for minimizing $\mathcal{L}(w)$ in eq. (1) with the exponential loss $\ell(u,y)=\exp(-uy)$. For all initializations ${w_{(0)}}$, and all bounded step-sizes satisfying [...] where $B:=\max_{n}\|x_{n}\|_{\star}$ and $\eta_{+}<\infty$ is any finite upper bound, the iterates ${w_{(t)}}$ satisfy the following, [...] In particular, if there is a unique maximum-$\|.\|$ margin solution [...] then the limit direction is given by [...]
```

> [!notation]
> - $M$ — the largest dual norm of the training inputs, the constant that bounds the step size.
> - $w^\star$ — the maximum-margin point of the unit ball of the norm $\lVert \cdot \rVert$.
> - $\gamma$ — the margin a unit-norm separator achieves; the lemma below holds for every $\gamma$ that some unit-norm separator achieves.

## Proof

In the source, Theorem 6. The proof follows the strategy of Telgarsky: a generalized duality lemma gives $\lVert \nabla \mathcal{L}(w) \rVert_\star \ge \gamma \mathcal{L}(w)$ for any unit-norm separator of margin $\gamma$, and from this the loss decreases faster than the norm of the iterates grows, which establishes convergence in a margin maximizing direction. The paper notes that coordinate descent, the case of the $\ell_1$ norm, is a special case of the theorem.

## Remarks

- The result is the general-norm version of [[Gradient descent on separable data converges to the maximum-margin direction]], which is the case of the Euclidean norm and a smooth decreasing loss with an exponential tail; here the norm is arbitrary and the loss is the exponential loss.
- The step-size bound is what makes the direction converge: coordinate descent with exact line search can take infinite steps and converge in a direction that is not the maximum-$\ell_1$-margin one, as the source notes.
- The conclusion is a statement about direction, not about the point: the iterates diverge, and only their direction approaches the maximum-margin separator.
- The norm appears twice: in the update, which is the steepest direction for that norm, and in the margin, which is measured in it. The two need not be the same norm; the theorem takes them to be.