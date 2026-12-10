---
type: result
summary: If the design matrix has the restricted isometry property and the target's coordinates are separated, the limiting process of a diagonal linear network takes one jump per nonzero coordinate, in decreasing order of magnitude.
rigor: proved
kind: proposition
provenance: published
source: "[[pesme2023saddle]]"
locator: "Proposition 2"
assumes: ["[[Inputs in general position]]", "[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Initialization at a vanishing scale]]", "[[Restricted isometry property of the design matrix]]", "[[Sparse target with a gap between the magnitudes of its coordinates]]"]
uses: ["[[Saddle-to-saddle dynamics in a diagonal linear network]]"]
independent-of: [regime]
about: ["[[Saddle-to-saddle dynamics]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Let the labels come from a [[Sparse target with a gap between the magnitudes of its coordinates|sparse target with a gap between the magnitudes of its coordinates]], and let the design matrix satisfy the [[Restricted isometry property of the design matrix|restricted isometry property]] with constant $\varepsilon$. Then the process of [[Saddle-to-saddle dynamics in a diagonal linear network]] takes exactly $r$ jumps, the last of which reaches the minimum $\ell_1$-norm solution. Its $k$-th value is zero outside the $k$ coordinates of $\beta^\star$ of largest magnitude and agrees with $\beta^\star$ on them to within $5\varepsilon \lVert \beta^\star \rVert$ in every coordinate, and the $k$-th jump time lies between $1/(|\beta^\star_k| + 5\varepsilon \lVert \beta^\star \rVert)$ and $1/(|\beta^\star_k| - 5\varepsilon \lVert \beta^\star \rVert)$.

```quote
Under the restricted isometry property and the gap assumption stated right above, Algorithm 1 terminates in $r$-loops and outputs: [...] Informally, this means that the algorithm terminates in exactly $r$ loops and outputs jump times and saddles roughly equal to $t_{i}=1/|\beta^{\star}_{i}|$ and $\beta_{i}=(\beta^{\star}_{1},\cdots,\beta^{\star}_{i},0,\dots,0)$.
```

## Proof

In the source, Appendix D.2, from the optimality conditions of the constrained minimization that defines each jump.

## Remarks

- The statement is the simple case of the saddle-to-saddle process: the active set grows by one coordinate at each jump and no coordinate ever deactivates. Without the two conditions the source reports that coordinates can activate and deactivate at the same step (Section 3.3).
- The bounds are those of the source, where the constant of the property is written `\tilde{\varepsilon}` and the error of the bounds is $5\tilde{\varepsilon}$; the note on the property declares the constant itself as $\varepsilon$, so the bounds carry $5\varepsilon$. Its bound for the first value has the second coordinate of the target in place of the first at the upper end, which is weaker than the statement above only in appearance: it is still within $5\varepsilon \lVert \beta^\star \rVert$ of the first coordinate.
- The number of steps is the number of nonzero coordinates of the target, so the last value is the target itself and the loss reaches zero.
