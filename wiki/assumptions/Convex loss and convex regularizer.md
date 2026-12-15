---
type: assumption
summary: The loss on the residual vector and the regularizer on the parameters are proper, continuous and convex, with a normalized scale and a gradient growth condition.
axis: objective
source: "[[thrampoulidis2016precise]]"
locator: "Section 2.2"
review: draft
---

In the [[Regularized M-estimator|regularized M-estimator]], the loss $\mathcal{E}:\mathbb{R}^{n}\to\mathbb{R}$ and the regularizer $r:\mathbb{R}^{p}\to\mathbb{R}$ are proper, continuous and convex. Without loss of generality $\min_{v}\mathcal{E}(v)=0$. For every size and every constant $c>0$ there is a constant $C>0$ such that $\lVert v \rVert \le c\sqrt{n}$ implies that every subgradient $s \in \partial \mathcal{E}(v)$ satisfies $\lVert s \rVert \le C\sqrt{n}$.

```quote
Regularizer: We consider regularizers $f:\mathbb{R}^{n}\rightarrow\mathbb{R}$ that are proper continuous convex functions. Loss function: The loss function $\mathcal{L}:\mathbb{R}^{n}\rightarrow\mathbb{R}$ is proper continuous and convex. Without loss of generality, we assume for simplicity that $\min_{\mathbf{v}}\mathcal{L}(\mathbf{v})=0.$ Finally, we impose a natural normalization condition as follows: for all $n\in\mathbb{N}$ and all constants $c>0$ there exists constant $C>0$, such that $\|\mathbf{v}\|_{2}\leq c\sqrt{n}\implies\sup_{\mathbf{s}\in\partial\mathcal{L}(\mathbf{v})}\|\mathbf{s}\|_{2}\leq C\sqrt{n}.$
```

> [!notation]
> - $\mathcal{E}$ — the convex loss on the residual vector, in $\mathbb{R}^{n}$.
> - $r$ — the convex regularizer on the parameters, in $\mathbb{R}^{p}$.
> - $v$ — a residual vector at which the loss is evaluated.
> - $s$ — a subgradient of the loss at $v$.
> - $C$ — the constant in the gradient growth bound, depending on $c$ and the size.
> - $c$ — the constant in the subgradient growth radius $\lVert v\rVert\le c\sqrt{n}$.

## Remarks

- The source writes the loss as `\mathcal{L}` and the regularizer as `f`; this note writes them $\mathcal{E}$ and $r$ to reserve $\mathcal{L}$ for the training objective and $f$ for the output of a model.
- No smoothness or strict convexity of the loss or regularizer is required: the source allows non-smooth regularizers such as the $\ell_1$ norm and non-smooth losses, and its scalar characterization uses Moreau envelopes ([[Summary functionals of the Moreau envelope]]).
- The source uses `n` for the signal dimension and writes the loss on $\mathbb{R}^{n}$ and the growth condition with $\sqrt{n}$ (its Eq. (1) elsewhere writes the loss on $\mathbb{R}^{m}$); this note writes $n$ for the residual and measurement dimension and states the same $\sqrt{n}$ growth condition for that dimension.
