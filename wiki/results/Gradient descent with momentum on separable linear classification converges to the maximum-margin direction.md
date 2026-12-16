---
type: result
summary: On separable linear classification with an exponential-tailed smooth loss, gradient descent with constant momentum and a small enough constant step size converges in direction to the L2 maximum-margin classifier.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2022does]]"
locator: "Theorem 2"
assumes: ["[[Linearly separable data]]", "[[Linear predictor]]", "[[Locally smooth exponential-tailed loss]]", "[[Heavy Ball update]]", "[[Infinite training time]]"]
independent-of: [initialization]
uses: ["[[Maximum-margin classifier]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Implicit bias of gradient descent]]", "[[Implicit bias of momentum]]"]
models: []
architectures: []
review: draft
---

Let the training data be [[Linearly separable data]], let the per-example loss satisfy [[Locally smooth exponential-tailed loss]], and let the model be a [[Linear predictor]] trained with the [[Heavy ball update|heavy ball update]] with constant momentum parameter $\beta \in [0,1)$ and constant step size satisfying the bound of Theorem 2, from an arbitrary initialization $w_0 = w_{-1}$. Then, for almost every data set, as $t \to \infty$ the parameter difference from $\log(t) \hat{w}$ is bounded and

$$\lim_{t \to \infty} \frac{w_t}{\lVert w_t \rVert_2} = \frac{\hat{w}}{\lVert \hat{w} \rVert_2},$$

where $\hat{w}$ is the [[Maximum-margin classifier|maximum-margin classifier]] of the data, the same direction reached by [[Gradient descent (definition)|gradient descent]] without momentum.

```quote
#### Theorem 2 .

Let Assumptions 1, 2, and 3. (D) hold. Let $\beta\in[0,1)$ and $\eta<2\frac{N}{\sigma_{max}^{2}H_{\ell^{-1}}(N\mathcal{L}(\bm{w}_{1}))}$ ($\ell^{-1}$ is the inverse function of $\ell$). Then, for almost every data set $S$, with arbitrary initialization point $\bm{w}(1)$, GDM (Eq. equation 1) satisfies that
$\bm{w}(t)-\ln(t)\hat{\bm{w}}$ is bounded as $t\rightarrow\infty$, and $\lim_{t\rightarrow\infty}\frac{\bm{w}(t)}{\|\bm{w}(t)\|}=\frac{\hat{\bm{w}}}{\|\hat{\bm{w}}\|}$.
```

> [!notation]
> - $\hat{w}$ — the $\ell_2$ maximum-margin classifier of the data.
> - $N$ — the number of training examples.
> - $\sigma_{\max}$ — the spectral norm of the data matrix.
> - $M_{\ell^{-1}(N\mathcal{L}(w_1))}$ — the local smoothness constant of the loss derivative at the point $\ell^{-1}(N\mathcal{L}(w_1))$; the source writes it $H_{\ell^{-1}(N\mathcal{L}(w_1))}$.

## Proof

The source proves the theorem in Section 4 and Appendix B.1. It constructs a potential function for the loss dynamics that decreases to zero, then writes the iterate as $\log(t)\hat{w}$ plus a residual and proves the residual stays bounded; hence the direction of the divergent $\log(t)\hat{w}$ term dominates.

## Remarks

- The source writes the momentum update in the form of a momentum buffer `m(t) = beta m(t-1) + (1-beta) grad L(w(t))`, `w(t+1) = w(t) - eta m(t)` with `m(0) = 0`. This has the same form as the [[Heavy ball momentum|heavy ball]] update with effective step size $(1-\beta)\eta$ and momentum $\beta$; the bound in the statement is the source's bound in its own step-size parameterization, using its smoothness constant.
- The source proves the same $\ell_2$ maximum-margin direction for stochastic gradient descent with momentum (Theorem 3), deterministic Adam (Theorem 4) and stochastic RMSProp with decaying learning rate (Theorem 5). It reports that extending these linear classification results to deep homogeneous networks remains open.
