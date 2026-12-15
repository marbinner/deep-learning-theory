---
type: result
summary: On standard Gaussian inputs, the target sign of a product of r coordinates has information exponent and generative exponent both equal to r.
rigor: proved
kind: proposition
provenance: published
source: "[[arnaboldi2024repetita]]"
locator: "Proposition 6"
assumes: ["[[Multi-index model (definition)]]", "[[Isotropic Gaussian covariates]]", "[[Noiseless labels]]"]
uses: ["[[Minimal subspace of a multi-index target]]", "[[Generative exponent]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
models: ["[[Multi-index models]]"]
about: ["[[Data reuse in multi-index learning]]"]
review: draft
---

For an integer $r \ge 1$, let the inputs be standard Gaussian in $\mathbb{R}^r$ and let the target be the noiseless multi-index model $f^\star(x) = \operatorname{sign}(x_1 \cdots x_r)$ with index directions the coordinate axes. Every direction has information exponent and polynomial generative exponent at least $r$, and the direction along $(1,\dots,1)$ attains $r$; hence the information exponent and the polynomial generative exponent of the target are both $r$. Because the target takes only the two values $\pm 1$, the same holds for the generative exponent with arbitrary square-integrable transformations of the label.

```quote
Let $m\in\mathbb{N}$, and

$$h^{\star}(\mathbf{x})=\mathrm{sign}(x_{1}\dots x_{m})$$

Then the function $h^{\star}$ has Information and Generative Exponents $\ell=\ell^{\star}=m$.
```

> [!notation]
> - $r$ — the number of coordinates in the product, written $m$ in the source.
> - $\operatorname{sign}$ — the sign function, equal to $1$ on positive numbers and $-1$ on negative numbers.

## Proof

The source proves Proposition 6 in Appendix C.3. Each monomial of a Hermite polynomial of degree below $r$ in a projection misses at least one coordinate; averaging over that coordinate, which flips the sign of the target, makes the expectation with any function of the target vanish. At degree $r$ along the diagonal direction $(1,\dots,1)$, the Hermite polynomial contains the product $x_1\cdots x_r$ with a non-zero coefficient, and its expectation against the target is non-zero.

## Remarks

- The result is a hardness statement for data reuse rather than an algorithm: the source writes in Section 4.2 that sparse parities of the form $\operatorname{sign}(x_1x_2x_3)$ are hard functions even for repeated-sample SGD, and are not learned in almost linear time. It also reports simulations predicting that coupling a hard parity to an easier direction, for example the staircase target $\mathrm{He}_2(x_1) + \operatorname{sign}(x_1x_2x_3)$, lets repeated-sample SGD learn the easier direction first and then obtain order-one correlation with the hard directions, each in $O(d\log d)$ steps (Section 4.2 and Figure 3).
- The source writes the number of coordinates and the exponent as `m` and `\ell`, with the generative exponent as `\ell^*`; this note writes $r$ for the number of coordinates, keeps the polynomial generative exponent definition of the wiki, and notes in the statement that for a two-valued target arbitrary and polynomial transformations agree.
- The source states the result for the target function on $\mathbb{R}^m$ and for both the information exponent and the generative exponent; the architecture, initialization, loss and algorithm do not enter the exponent calculation, which is why they are listed under `independent-of`.
