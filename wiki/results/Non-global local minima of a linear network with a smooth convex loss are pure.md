---
type: result
summary: "For a deep linear network with a smooth convex loss, every non-global local minimum has maximal possible rank in the composite matrix and is a pure critical point."
rigor: proved
kind: proposition
provenance: published
source: "[[trager2020pure]]"
locator: "Proposition 10"
assumes: ["[[Deep linear network (definition)]]", "[[Smooth convex loss of a linear network]]"]
independent-of: [data, target, initialization, algorithm, regime]
models: ["[[Deep linear network]]"]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Pure and spurious critical points]]"]
review: draft
---

Let the network be a [[Deep linear network (definition)|deep linear network]] of depth $L$ with widths $m_0=d, \ldots, m_L=c$, let

$$r = \min_{0 \le l \le L} m_l, \qquad \overline{W} = W^{(L)} W^{(L-1)} \cdots W^{(1)},$$

and let $\mathcal{M}_r = \{ \overline{W} \in \mathbb{R}^{c \times d} : \operatorname{rank}(\overline{W}) \le r \}$ be the determinantal variety of linear maps the network can compute. Under [[Smooth convex loss of a linear network|a smooth convex loss]] $\mathcal{L}(\theta) = \mathcal{J}(\overline{W})$, every non-global local minimum $\theta^\star$ of $\mathcal{L}$ satisfies $\operatorname{rank}(\overline{W}) = r$, and is therefore a [[Pure and spurious critical points|pure critical point]]. In particular, $\mathcal{L}$ has non-global local minima if and only if the restriction of $\mathcal{J}$ to $\mathcal{M}_r$ has non-global local minima.

```quote
#### Proposition 10 .

Let $\ell$ be any smooth convex function, and let $L=\ell\circ\mu_{\bm{d}}$. If $\theta$ is a non-global local minimum for $L$, then necessarily $\mathrm{rk}(\overline{W})=r$ (so $\theta$ is a pure critical point). In particular, $L$ has non-global minima if and only if $\ell|_{\mathcal{M}_{r}}$ has non-global minima.
```

> [!notation]
> - $r$ — the largest possible rank $\min_l m_l$ of the composite matrix.
> - $\mathcal{M}_r$ — the determinantal variety of matrices of rank at most $r$.
> - $\overline{W}$ — the composite matrix $W^{(L)}\cdots W^{(1)}$.
> - $e$ — the rank of a critical composite matrix when it is below the maximal rank $r$.

## Proof

The source proves it in Section 3.2 from its Theorem 4, Proposition 6 and Proposition 9. A critical point with $\operatorname{rank}(\overline{W}) = e < r$ is critical for the restriction of $\mathcal{J}$ to the smaller determinantal variety $\mathcal{M}_e$ (Proposition 7); if the gradient of $\mathcal{J}$ does not vanish there it is a saddle (Proposition 9). A smooth convex function has no non-global local minima, so any non-global local minimum of the network's objective must have rank $r$, where the differential of the matrix multiplication map has maximal rank and the critical point is pure (Proposition 6). The converse follows by pulling back a non-global local minimum on $\mathcal{M}_r$ to a rank-$r$ parameter, which is a local minimum of $\mathcal{L}$.

## Remarks

- The statement is about local minima of the loss in parameter space, not about whether gradient descent reaches them. The source shows that when the architecture fills the space of all matrices ($r = \min(d,c)$), the functional space is a linear space and every smooth convex objective has only global minima.
- Theorem 12 of the same paper counts the critical points of the squared Euclidean distance to a generic matrix on $\mathcal{M}_r$: there are $\binom{\min(c,d)}{r}$ of them, one for each choice of $r$ singular values, and the unique local minimum is the truncation to the top $r$ singular values.
- The result does not extend to arbitrary smooth convex objectives on a non-filling architecture in the sense of having no non-global minima: the paper gives quadratic smooth convex examples, obtained by a linear change of coordinates of the Euclidean distance, with non-global minima (Section 3.3).
