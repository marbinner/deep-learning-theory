---
type: result
summary: Every symmetric positive semi-definite function of two inputs is the reproducing kernel of exactly one reproducing kernel Hilbert space, and the kernel of such a space is always symmetric and positive semi-definite.
rigor: proved
kind: theorem
provenance: published
source: "[[manton2015primer]]"
locator: "Section 4.4"
about: ["[[Reproducing kernel Hilbert spaces]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Reproducing kernel Hilbert space (definition)]]"]
review: draft
---

Let $\mathcal{X}$ be a set and $K \colon \mathcal{X} \times \mathcal{X} \to \mathbb{R}$ a symmetric function that is positive semi-definite: every matrix $(K(x_i, x_j))_{ij}$ of its values on a finite set of points is positive semi-definite. Then there is exactly one [[Reproducing kernel Hilbert space (definition)|reproducing kernel Hilbert space]] whose reproducing kernel is $K$.

Conversely, the reproducing kernel of a reproducing kernel Hilbert space is symmetric and positive semi-definite. The correspondence between spaces and kernels is therefore a bijection, which is what lets one speak of *the* space $\mathcal{H}$ of a kernel $K$.

```quote
The fundamental property of RKHSs is the bijective correspondence between RKHSs and positive semi-definite functions: the kernel of a RKHS is positive semi-definite and every positive semi-definite function is the kernel of a unique RKHS [3].
```

> [!notation]
> - $a$ — the coefficient of a kernel section in a finite combination: $f = \sum_i a_i K(x_i, \cdot)$.

## Proof

The source states the correspondence in Section 4.4 and omits the proof, referring to Aronszajn and to textbooks ([3, 30, 59] of its bibliography). The outline below is the standard construction that it refers to, not a proof reproduced from the source; the step that the completion stays a space of functions is the one the source states as its Proposition 4.5.1. Take the finite linear combinations $\sum_i a_i K(x_i, \cdot)$ and define the bilinear form

$$\Bigl\langle \sum_i a_i K(x_i, \cdot), \sum_j b_j K(x_j, \cdot) \Bigr\rangle = \sum_{i,j} a_i b_j K(x_i, x_j).$$

Positive semi-definiteness makes the form non-negative on every element, and the Cauchy–Schwarz inequality for a non-negative bilinear form makes it well defined: an element of zero norm is orthogonal to every element, so a different representation of the same function changes the inner product by nothing. The form is an inner product after quotienting by the elements of zero norm, and completing the span in its norm gives a Hilbert space. A Cauchy sequence in the span whose pointwise limit is zero has norm tending to zero: its limit is orthogonal to every function $K(x, \cdot)$, and those functions span a dense subspace. So every element of the completion has a well-defined value at each point and the completion is a space of functions, not of equivalence classes (the source's Proposition 4.5.1). Evaluation at $x$ is the inner product with $K(x, \cdot)$, which lies in the completion, so evaluation is bounded and the space is a reproducing kernel Hilbert space with kernel $K$. Two spaces with the same kernel contain the same functions $K(x, \cdot)$ and give the same inner products on them, and each is the completion of their span, so they are equal.

## Remarks

- The source calls a positive semi-definite function also *positive definite*, following a convention it notes is common in the literature: "Confusingly, positive semi-definite functions are often referred to in the literature as positive definite functions." This wiki writes *positive semi-definite* for the condition above.
- The theorem is what makes a kernel into an object of its own: a result can name a kernel and then speak of the functions in its space, the norm $\lVert f \rVert_{\mathcal{H}}$, and the inner product, without constructing the space.
- The kernel is symmetric on a real vector space; the complex case has a conjugate symmetry, which the source treats in Section 2.5. This wiki uses real-valued functions only.
