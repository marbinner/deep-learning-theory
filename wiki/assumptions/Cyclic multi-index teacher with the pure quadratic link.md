---
type: assumption
summary: "The target is a cyclic-orbit multi-index teacher whose link is the normalized quadratic Hermite polynomial."
axis: target
source: "[[waber2026symmetry]]"
locator: "Section 2.1, Assumption 1(ii)"
review: draft
---

Keep the cyclic teacher of [[Cyclic multi-index teacher with a polynomial link]] with $r$ directions $\Pi^k w^\star$, but take the pure quadratic link
$$g(z)=h_2(z)=\frac{1}{\sqrt{2}}(z^2-1).$$
Then the individual directions in the teacher orbit are not identifiable in general, and only the subspace they span is the recovery target.

```quote
We observe a sequence of samples $(x_{i},y_{i})_{i=1}^{n}$, where $x_{i}\overset{\mathrm{i.i.d.}}{\sim}\mathcal{N}(0,\mathrm{I}_{d})$ and $y_{i}=f^{\ast}(x_{i})$, where

$$f^{\ast}(x)\coloneqq\frac{1}{\sqrt{r}}\sum_{k=0}^{r-1}\sigma\left(\langle\Pi^{k}w^{\ast},x\rangle\right).$$

(1)

Here $w^{\ast}\in\mathbb{S}^{d-1}$ is the teacher direction and $\sigma\colon\mathbb{R}\to\mathbb{R}$ is a known nonlinear link function. The teacher depends on $w^{\ast}$ only through its orbit $\{\Pi^{k}w^{\ast}\colon 0\leq k<r\}$. Thus the statistical model is invariant under $w^{\ast}\mapsto\Pi^{k}w^{\ast}$.

[...]

- (ii)

Pure quadratic link.

$$\sigma(z)=h_{2}(z)=\frac{1}{\sqrt{2}}(z^{2}-1).$$
```

> [!notation]
> - $z$ — the scalar argument of the link.
> - $r$ — the number of directions in the cyclic orbit of the teacher.
> - $\Pi$ — the cyclic-shift permutation matrix of the teacher orbit.
> - $w^\star$ — the teacher direction, a unit vector.
> - $g$ — the link function of the teacher; the source writes it `\sigma`.
> - $h_2$ — the normalized quadratic Hermite polynomial.

## Remarks

- The source calls this the pure quadratic link and states that individual orbit directions are generally not identifiable; recovery is formulated for the subspace spanned by the orbit (Definition 3.6).
- The condition is used by [[Symmetry-tied and augmented online SGD recover a quadratic cyclic multi-index subspace with r times fewer samples]].
