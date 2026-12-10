---
type: result
summary: A finite combination of kernel sections has squared reproducing kernel Hilbert space norm equal to the quadratic form of its coefficients in the Gram matrix of the kernel.
rigor: proved
kind: proposition
provenance: published
source: "[[manton2015primer]]"
locator: "Eq. (4.4) and Section 4.6.2"
about: ["[[Reproducing kernel Hilbert spaces]]"]
assumes: ["[[Reproducing kernel Hilbert space (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
review: draft
---

Let $\mathcal{H}$ be the [[Reproducing kernel Hilbert space (definition)|reproducing kernel Hilbert space]] of a kernel $K$, and let $f = \sum_i a_i K(x_i, \cdot)$ be a finite combination of the kernel at inputs $x_i$, with coefficients $a_i$. Then

$$\lVert f \rVert_{\mathcal{H}}^2 = \sum_{i,j} a_i a_j K(x_i, x_j) = a^\top K(X, X)\, a,$$

where $K(X, X)$ is the Gram matrix of the kernel on those inputs. The RKHS norm is therefore a quadratic form in the coefficients, and it is the penalty that [[Kernel ridge regression (definition)|kernel ridge regression]] adds to the squared error.

```quote
The kernel of a RKHS is automatically symmetric; choosing $f(y)=K(y,x)$ in Definition 4.2.2 shows $$\langle K(\cdot,x),K(\cdot,y)\rangle=K(y,x),\qquad x,y\in X.$$ (4.4) The symmetry of inner products implies $K(x,y)=K(y,x)$, as claimed.
```

> [!notation]
> - $a$ — the coefficient of a kernel section in a finite combination: $f = \sum_i a_i K(x_i, \cdot)$.

## Proof

The source derives $\langle K(\cdot, x), K(\cdot, y) \rangle = K(y, x)$ from the reproducing property in Section 4.4, equation (4.4). The inner product is bilinear, so

$$\Bigl\langle \sum_i a_i K(x_i, \cdot), \sum_j a_j K(x_j, \cdot) \Bigr\rangle = \sum_{i,j} a_i a_j \langle K(x_i, \cdot), K(x_j, \cdot) \rangle = \sum_{i,j} a_i a_j K(x_i, x_j),$$

which is $a^\top K(X, X) a$ by the definition of the Gram matrix. The source makes the same computation with every coefficient free in Section 4.6.2, where it uses it to decide when the Gram matrix is invertible. It computes the bilinear form for one combination of kernel sections against the empirical mean element in equation (9.2), with the coefficients of that second element fixed at $1/n$.

## Remarks

- The quadratic form is positive semi-definite because it is a squared norm, and it is positive definite on the coefficients when the Gram matrix is invertible. The kernel sections are then linearly independent, and the source gives strict positive definiteness of the kernel as a sufficient condition for the Gram matrix to be invertible (Sections 4.6.2 and 6.1).
- This is the form in which the penalty of kernel ridge regression is computed: the infinite-dimensional norm of the fit becomes a finite quadratic form in the $n$ coefficients, which is what makes the estimator computable from the Gram matrix alone.
