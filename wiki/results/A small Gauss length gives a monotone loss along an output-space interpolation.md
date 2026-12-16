---
type: result
summary: A smooth curve in output space that ends at the squared-error target and has Gauss length less than pi/2 gives a monotonically decreasing squared loss.
rigor: proved
kind: theorem
provenance: published
source: "[[lucas2021analyzing]]"
locator: "Theorem 3, Section 3.3 and Appendix A"
assumes: ["[[A smooth output-space interpolation ends at the target]]", "[[The interpolation objective is squared distance to the target]]", "[[The Gauss length of the interpolation is less than pi over two]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
uses: ["[[Gauss length]]", "[[Monotonic linear interpolation (definition)]]"]
shows: ["[[Monotonic linear interpolation]]"]
quantity: ["[[Gauss length]]"]
about: ["[[Monotonic linear interpolation]]"]
review: draft
---

Let $z : (0,1) \to \mathbb{R}^{c}$ be a smooth curve in output space with $z(1) = z^\star$ for a target $z^\star \in \mathbb{R}^{c}$ and $z(0)$ at positive squared loss $\mathcal{L}(z) = \lVert z - z^\star \rVert_2^2$. If the [[Gauss length]] of $z$ is less than $\pi/2$, then $\alpha \mapsto \mathcal{L}(z(\alpha))$ is monotonically decreasing on $(0,1)$.

```quote
Let $\mathcal{L}(\mathbf{z})=\|\mathbf{z}-\mathbf{z}^{*}\|_{2}^{2}$ for $\mathbf{z}^{*}\in\mathbb{R}^{d}$, and let $\mathbf{z}:(0,1)\rightarrow\mathbb{R}^{d}$ be a smooth curve in $\mathbb{R}^{d}$ with $\mathbf{z}(1)=\mathbf{z}^{*}$ and $\mathcal{L}(\mathbf{z}(0))>0$. If the Gauss length of $\mathbf{z}$ is less than $\pi/2$, then $\mathcal{L}\circ\mathbf{z}(\alpha)$ is monotonically decreasing in $\alpha$.
```

> [!notation]
> - $z$ — the curve in output space; the source writes it `\mathbf{z}`.
> - $z^\star$ — the target point; the source writes it `\mathbf{z}^{*}`.
> - $c$ — the dimension of output space; the source writes `d`.
> - $\alpha$ — the interpolation coefficient, in $[0,1]$.
> - $a, b$ — two interpolation parameters with $a < b$.
> - $t_1, t_2$ — two times at which the tangent vectors have non-positive inner product.

## Proof

The source proves the theorem by contrapositive in Appendix A. If $\mathcal{L}(z(a)) < \mathcal{L}(z(b))$ for some $a < b$, then applying the source's Lemma 4 to the restriction of $z$ on $[a,1)$ gives two times $t_1, t_2$ at which the tangent vectors have non-positive inner product. The normalized tangents therefore make an angle of at least $\pi/2$ in projective space, so the Gauss length of the curve is at least $\pi/2$. The paper applies the theorem to logit interpolations of networks, and in Appendix A.1 to two-layer linear models.

## Remarks

- The converse does not hold: the source gives a curve that spirals towards the target, decreases monotonically, and has arbitrarily large Gauss length (Appendix A).
- The theorem is for a single output-space curve; when the loss is averaged over a dataset, the average Gauss length is used as an indicator rather than a proof of monotonicity for every logit trajectory (Section 3.3).
- [[Weight distance and Gauss length predict failures of monotonic linear interpolation]] reports that the empirical relation extends beyond the $\pi/2$ threshold.
