---
type: foundation
summary: The factorization of a real matrix into two orthogonal matrices and a diagonal matrix, which reads the matrix as a sum of rank-one terms ordered by the singular values.
aliases: [SVD]
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> Every real matrix factors as $A = U D V^\top$, with $U$ and $V$ orthogonal and $D$ diagonal: an orthogonal change of coordinates, a scaling along each coordinate, and a change back. The scale factors are the singular values, they are the square roots of the nonzero eigenvalues of the two Gram matrices, and keeping the largest $k$ of them gives the closest matrix of rank $k$.

**Singular value decomposition** is the factorization of a real matrix into two orthogonal matrices and a diagonal one. It is the form in which a matrix is read as a sum of rank-one terms ordered by size, and it is the linear algebra behind three things that the rest of the wiki uses: the spectrum of the sample covariance, the minimum-norm least squares estimator, and the low-rank structure that [[Low-rank bias]] is about. For a design matrix $X \in \mathbb{R}^{n \times p}$ whose rows are the samples, the right singular vectors are the directions of the input space, and the singular values are the square roots of the nonzero eigenvalues of $X^\top X$, which are $n$ times the eigenvalues of the sample covariance $X^\top X / n$. The page states the decomposition and its two working facts from the survey of Martin and Porter [[martin2012extraordinary]], which gives both theorems and cites Strang and Golub and Van Loan for their proofs.

## Definition

The factorization and the names of its parts are stated once in the wiki, as a definition.

![[Singular value decomposition (definition)]]

For a design matrix $X \in \mathbb{R}^{n \times p}$, the factors have the sizes $U \in \mathbb{R}^{n \times n}$, $D \in \mathbb{R}^{n \times p}$ and $V \in \mathbb{R}^{p \times p}$. The matrix $D$ has $\min(n, p)$ entries on its diagonal, which are the singular values $s_1 \ge \dots \ge s_{\min(n,p)} \ge 0$ in decreasing order; the first $r = \operatorname{rank}(X)$ of them are positive and the rest zero. The rank of $X$ is at most $\min(n, p)$, so when there are more parameters than samples, $p > n$, the $\min(n, p) = n$ singular values can all be nonzero, while the $p \times p$ sample covariance has at least $p - n$ zero eigenvalues.

The simplest case is a matrix of rank one. For nonzero vectors $u$ and $v$, the matrix $A = u v^\top$ has the single nonzero singular value $\lVert u \rVert \lVert v \rVert$, with left singular vector $u / \lVert u \rVert$ and right singular vector $v / \lVert v \rVert$: the decomposition reads the matrix as one direction in the output space, one direction in the input space, and the scale that joins them.

The decomposition is useful in this form because it writes the matrix as a sum of such rank-one terms, one for each nonzero singular value.

![[A matrix is the sum of the rank-one terms of its singular value decomposition]]

Keeping the first $k$ terms of the sum gives a matrix $A_k$ of rank at most $k$, and dropping the rest is what a low-rank approximation does. The next statement says that nothing of rank $k$ does better.

## Facts used in this wiki

**The truncated decomposition is the best approximation of lower rank.** This is the Eckart–Young theorem, and it is what makes the decomposition an approximation tool rather than only a factorization.

![[The best rank-k approximation of a matrix is its truncated singular value decomposition]]

The error of the best rank-$k$ approximation is the next singular value, $s_{k+1}$, so the speed with which the singular values decay decides how well a matrix of low rank describes the matrix. The source states the theorem for the operator norm and notes that it does not extend to tensors of higher order, where the best approximation of low rank might not even exist [[martin2012extraordinary]].

**The spectrum of the sample covariance is the squared singular values.** The singular values are the square roots of the nonzero eigenvalues of $X^\top X$, and dividing by the number of samples turns them into the eigenvalues of the sample covariance.

![[The eigenvalues of the sample covariance are the squared singular values of the design matrix]]

This is the bridge between the linear algebra of a matrix and the distribution of its eigenvalues. When the rows of $X$ are drawn at random, the eigenvalues of $X^\top X / n$ are the squared singular values divided by $n$, and the question of how the singular values of a random matrix are spread is the question that the [[Marchenko-Pastur law]] answers for isotropic inputs: its limiting spectrum has edges set by the ratio $p/n$ of parameters to samples, and the lower edge reaches zero at $p/n = 1$ [[The empirical spectrum of an isotropic sample covariance follows the Marchenko-Pastur law]].

The decomposition itself says nothing about how a matrix that comes out of training is distributed, and the theorems on this page are identities that hold for every matrix. Which singular values a random design matrix has, and how a trained matrix's singular values evolve, are questions of other pages.

## Where it is used

- [[Pseudoinverse and least squares]] writes the minimum-norm least squares estimator with the pseudoinverse of $X^\top X$, the matrix that takes the place of the inverse when the design matrix does not have full column rank ([[Pseudoinverse]]).
- [[Marchenko-Pastur law]] is the limiting distribution of the eigenvalues of the sample covariance of isotropic inputs, which are the squared singular values of the design matrix divided by the number of samples.
- [[Double descent]] has its interpolation threshold at $p/n = 1$, where the smallest singular value of a random design matrix approaches zero and the minimum-norm fit amplifies the label noise.
- [[Low-rank bias]] and the result that [[Depth makes the singular values of a deep matrix factorization grow at depth-dependent rates]] are statements about singular values: the dynamics of a deep matrix factorization act on each singular value with a rate that grows with its size.
- [[Effective rank of a matrix (definition)]] measures how many directions of a matrix carry weight, from the decay of its singular values.
- [[Input-output correlation matrix]] and [[Connectivity mode]] are the singular modes of a deep linear network's input-output correlation, the pairs of directions that the network learns.
