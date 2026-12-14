---
type: result
summary: In 16 dimensions the third moment search passes the half-gain criterion in 68, 174 and 253 of 256 runs at roughly half, once and twice the predicted sample scale.
rigor: empirical
experiment: hidden-feature-threshold
assumes: ["[[One noisy signed feature from an orthogonal family]]", "[[Squared loss]]", "[[Uniform Boolean inputs]]", "[[Largest empirical correlation over a finite feature list]]", "[[Fixed finite width]]", "[[Two-layer networks on a rotated Boolean cube]]"]
quantity: ["[[Fraction of predictable squared loss recovered]]"]
uses: ["[[Fraction of predictable squared loss recovered]]", "[[On the Boolean cube the third moment finds a hidden linear or cubic feature]]", "[[Recovering hidden Boolean coordinates from observed edges]]", "[[Cubic and biased ReLU networks realize the product selected from a rotated cube]]"]
architectures: ["[[Multilayer perceptron]]"]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sparse parity]]"]
review: draft
---

Use a [[One noisy signed feature from an orthogonal family|hidden signed feature]] chosen uniformly among singletons and triples on the uniform sign cube, with independent label flips of probability $0.25$. A success [[Fraction of predictable squared loss recovered|recovers strictly more than half]] the available improvement over zero. Give the [[On the Boolean cube the third moment finds a hidden linear or cubic feature|third moment search]] no noise level, sign, support or degree.

With the axes given and $d=16$, the [[A sample threshold for learning a hidden signed feature|sample scale]] rounded to the nearest integer is 54. Each sample size below uses the same 256 starts.

| Examples | 27 | 54 | 108 |
| --- | ---: | ---: | ---: |
| Successes | 68 | 174 | 253 |

With $d=8$ and an unknown rotation, first [[Recovering hidden Boolean coordinates from observed edges|recover the axes from edges]]. Each size uses the same 64 starts.

| Examples | 19 | 37 | 74 | 148 |
| --- | ---: | ---: | ---: | ---: |
| Bases recovered | 3 | 57 | 64 | 64 |
| Successes | 0 | 37 | 61 | 64 |

The maximum absolute difference between either [[Cubic and biased ReLU networks realize the product selected from a rotated cube|constructed network]] and the selected predictor over the rotated runs and test vertices is at most $10^{-10}$.

## Method

**Generation.** Use repository generator seeds 9001 through 9256 for the given axes and 9001 through 9064 for the rotations. Enumerate singletons first in coordinate order, then triples in lexicographic order of increasing indices. At seed plus 10000 choose a zero-based index by rounding a uniform times the list length down. Use the next uniform for the sign, positive below one half. At seed plus 20000, for each block of 32 inputs, draw one uniform per coordinate in order. Take the integer part after multiplying by $2^{32}$ and unpack from the low end, using one bits for negative signs and discarding the unused final bits. At seed plus 30000 independently flip labels at uniforms at least $0.75$. Restart all streams at each size.

**Known coordinates.** Retain the first largest absolute label correlation and multiply its product by its signed empirical correlation. Compute the population score using orthogonality. For signed coefficient $a$ on the selected product and true signed coefficient $c$ on that product, the recovered fraction is $(2ac-a^2)/\beta^2$. The true coefficient on a wrong product is zero.

**Hidden coordinates.** Use a separate stream at seed plus 40000. Orthonormalize independent standard Gaussian columns in order by two passes of projection on all preceding columns, followed by normalization. Apply the same orthogonal map to all vertices. Examine unordered pairs in order of later example then earlier example. Accept squared distance four within $10^{-8}$. Subtract projections on already found lines, keep a residual of squared norm at least $10^{-8}$ and normalize it. After seven lines use the normalized residual of the standard basis vector with largest remaining norm for the last line. With fewer than seven lines return zero.

Project onto these axes and take signs. Enumerate products by increasing integer mask, with the first coordinate in the least significant bit, retaining masks with one or three set bits. Keep the first largest absolute correlation. Evaluate on all 256 vertices using the conditional mean label and check each constructed network against the chosen function there. No test vertices are used for discovering lines or selecting features.

> [!notation]
> - $a$, $c$ — empirical and true signed coefficients on the selected product.

## Remarks

The searches use a fixed list of products in known or reconstructed coordinates. The threshold is asymptotic. The tables give frequencies for the indicated generator seeds. These runs do not train the constructed hidden weights by gradient descent.
