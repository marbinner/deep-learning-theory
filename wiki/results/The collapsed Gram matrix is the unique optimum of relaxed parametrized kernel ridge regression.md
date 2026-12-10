---
type: result
summary: The unique optimal solution of the relaxed parametrized kernel ridge regression objective is the collapsed kernel matrix, the Gram matrix of the one-hot labels, making neural collapse an implicit bias of kernel learning.
rigor: proved
kind: theorem
provenance: published
source: "[[beaglehole2024average]]"
locator: "Theorem 5.4"
models: ["[[Kernel ridge regression]]"]
assumes: ["[[Relaxed parametrized kernel ridge regression]]"]
shows: ["[[Neural collapse]]"]
about: ["[[Average gradient outer product]]"]
review: draft
---

The [[Relaxed parametrized kernel ridge regression]] problem, which optimizes the regression coefficients and the kernel matrix jointly over all positive semi-definite, entry-wise non-negative matrices with ones on the diagonal, has the collapsed kernel matrix as its unique optimal solution:

$$k^\star = I_K \otimes (\mathbf{1}_n \mathbf{1}_n^\top) = Y^\top Y,$$

where $Y$ is the matrix of one-hot labels of the training sample and $I_K \otimes (\mathbf{1}_n \mathbf{1}_n^\top)$ is the block matrix with $K$ blocks of all-ones, one block per class. The solution is unique.

```quote
The unique optimal solution to the (relaxed) parametrized kernel ridge regression objective (Problem 7) is the kernel matrix $k^{*}$ exhibiting neural collapse, $k^{*}=I_{K}\otimes(\mathbf{1}_{n}\mathbf{1}_{n}^{\top})=Y^{\top}Y.$
```

## Remarks

- The theorem says that neural collapse is not a peculiarity of one architecture or one optimizer but the optimum of a natural objective over kernels: among all kernel matrices that could be used in a kernel ridge regression on this data, the one that minimizes the training loss plus the ridge penalty is the collapsed one, where samples of the same class are identical and samples of different classes are at the maximum allowed distance.
- Theorem 5.4 states no high-dimensional or full-rank condition: it is about the relaxed problem for any data. The relaxation is without loss of generality when the data has full column rank (as in the source's asymptotic analysis): optimizing over all valid kernel matrices is then the same as optimizing over the [[Mahalanobis kernel]] matrices, so the collapsed kernel is also the unique optimum of the original parametrized problem.
- The source connects this to the [[Recursive feature machine]]: the machine sets the Mahalanobis matrix to the [[Average gradient outer product (definition)|average gradient outer product]] and then solves the regression optimally for that matrix, and the AGOP of an interpolating linear classifier gives exactly the collapsed kernel matrix when the kernel is a dot-product kernel. The claim that the machine's kernel is close to optimal is the source's argument, not a theorem.
- Together with [[Deep RFM converges exponentially to a collapsed Gram matrix in the high-dimensional limit]], this gives two routes to the same conclusion: the collapsed Gram matrix is where the Deep RFM iteration converges, and it is the optimum of the kernel objective.