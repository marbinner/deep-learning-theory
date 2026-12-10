---
type: result
summary: Among all matrices of rank k, the one closest to a matrix in the operator norm is the sum of the first k terms of its singular value decomposition, and the distance is the next singular value.
rigor: proved
kind: theorem
provenance: published
source: "[[martin2012extraordinary]]"
locator: "Theorem 2"
about: ["[[Singular value decomposition]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Singular value decomposition (definition)]]"]
review: draft
---

Let $A \in \mathbb{R}^{n \times p}$ have the [[singular value decomposition (definition)|singular value decomposition]] $A = U D V^\top$ of rank $r$, with positive singular values $s_1 \ge \dots \ge s_r > 0$. For $k < r$ let

$$A_k = \sum_{i=1}^{k} s_i u_i v_i^\top$$

be the sum of the first $k$ terms of [[A matrix is the sum of the rank-one terms of its singular value decomposition|the rank-one expansion]]. Then among all matrices $A'$ of rank $k$,

$$\min_{\operatorname{rank}(A') = k} \lVert A - A' \rVert = \lVert A - A_k \rVert = s_{k+1},$$

where $\lVert \cdot \rVert$ is the operator norm, the largest singular value of a matrix.

```quote
(Eckart-Young) Let the SVD of $A$ be given by (1). If $k<r=\mathrm{rank}(A)$ and $\displaystyle A_{k}=\sum_{i=1}^{k}\sigma_{i}u_{i}v_{i}^{T},$ then $\displaystyle\min_{\mathrm{rank}(B)=k}||A-B||_{2}=||A-A_{k}||_{2}=\sigma_{k+1}\,.$
```


## Proof

The source cites Golub and Van Loan, *Matrix Computations*, for the proof and does not give one. The theorem is the Eckart–Young theorem: the truncated expansion is the best approximation of rank $k$ in the operator norm, and its error is the first singular value that is dropped.

## Remarks

- The source writes the norm as `||\cdot||_2`, which is the operator norm of a matrix, and the singular values as `\sigma_i`; this wiki writes $\lVert \cdot \rVert$ and $s_i$.
- The source states the theorem for the operator norm. It does not state the corresponding result for the Frobenius norm, where the best rank-$k$ approximation is the same matrix $A_k$.
- The source notes that this approximation result is one of the features that makes the decomposition useful in least-squares approximations and in principal component analysis, and that the result does not extend to tensors of higher order: the best rank-$k$ approximation of a tensor might not even exist.
