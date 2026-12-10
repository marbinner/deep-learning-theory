---
type: result
summary: "The average random-features predictor of a Gaussian random-features model equals the kernel-ridge predictor with an effective ridge larger than the nominal one, up to an error of order one over the number of features."
rigor: proved
kind: theorem
provenance: published
source: "[[jacot2020implicit]]"
locator: "Theorem 4.1"
assumes: ["[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[Exact minimizer of the training objective]]"]
independent-of: [data, target, initialization, regime]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]"]
review: draft
---

Let $m$ be the number of random features, drawn independently from the centred Gaussian process with covariance $K$ on the inputs, and let the training set be $n$ points $x_1, \ldots, x_n$ with labels $y_1, \ldots, y_n$, taken as fixed. Let the fit be the [[Exact minimizer of the training objective|exact minimizer]] of the ridge objective on those features, with ridge penalty $\lambda > 0$. Then the average over the random features of the random-features predictor is within

$$\frac{c \sqrt{K(x, x)} \, \lVert y \rVert_{K^{-1}}}{m}$$

of the [[Kernel ridge regression (definition)|kernel ridge regression]] predictor with penalty $\tilde\lambda$, where $c > 0$ depends on $\lambda$, on the ratio $\gamma = m/n$ and on the mean of the kernel diagonal on the training inputs only, and where the **effective ridge** $\tilde\lambda(\lambda, \gamma) > \lambda$ is the unique positive solution of

$$\tilde\lambda = \lambda + \frac{\tilde\lambda}{\gamma} \frac{1}{n} \sum_{i=1}^{n} \frac{d_i}{\tilde\lambda + d_i},$$

the $d_i$ being the eigenvalues of the Gram matrix $K(X, X)$ of the training inputs.

> [!notation]
> - $\tilde\lambda$ — the effective ridge: the penalty of the kernel-ridge predictor that the average random-features predictor equals, larger than the nominal penalty.
> - $\gamma$ — the ratio of the number of random features to the number of training points.
> - $c$ — a constant greater than zero in the bound, depending on $\lambda$, $\gamma$ and the mean of the kernel diagonal.

```quote
For $N,P>0$ and $\lambda>0$, we have
$$\left|\mathbb{E}[\hat{f}^{(RF)}_{\lambda,\gamma}(x)]-\hat{f}^{(K)}_{\tilde{\lambda}}(x)\right|\leq\frac{c\sqrt{K(x,x)}\left\|y\right\|_{K^{-1}}}{P}$$
where the effective ridge $\tilde{\lambda}(\lambda,\gamma)>\lambda$ is the unique
positive number satisfying
$\displaystyle\tilde{\lambda}$
$\displaystyle=\lambda+\frac{\tilde{\lambda}}{\gamma}\frac{1}{N}\sum_{i=1}^{N}\frac{d_{i}}{\tilde{\lambda}+d_{i}},$
and where $c>0$ depends on $\lambda,\gamma$, and $\frac{1}{N}\mathrm{Tr}K(X,X)$ only.
```

## Proof

In the source, Section 4, with a sketch in the main text and the details in the supplementary material: the expected predictor is written through the expected hat matrix, the Gram matrix is diagonalized, and each eigenvalue contributes through a Sherman–Morrison identity.

## Remarks

- The source writes the number of training points as `N` and the number of features as `P`, and the two predictors as `\hat{f}^{(RF)}` and `\hat{f}^{(K)}`; this note writes the wiki's $n$ and $m$, and keeps the source's symbols inside the quote.
- The source assumes the data points distinct, "a fixed dataset $(X,y)$ with distinct data points and a kernel $K$ (i.e. a positive definite symmetric function)". This note does not state that condition as one of its own: the statement compares two predictors on a given training set, and distinctness is what makes the Gram matrix invertible, which [[Kernel ridge regression (definition)]] already assumes.
- The labels enter only through the inverse kernel norm $\lVert y \rVert_{K^{-1}}^2 = y^\top K(X, X)^{-1} y$, which the wiki's $y$ already names as the vector of the training labels.
- The statement is about the average of the predictor over the random features; a single draw fluctuates around it, and the source bounds the variance of the fluctuation separately (Theorem 5.1).
- In the ridgeless regime with at least as many features as training points the average ridgeless random-features predictor equals the ridgeless kernel-ridge predictor exactly (Corollary 3.2 of the source), so in the overparameterized regime the average random-features predictor is an unbiased estimator of the ridgeless kernel predictor; the bound of Theorem 4.1 itself does not survive the ridgeless limit, its constant exploding as the penalty tends to zero, and the source says so.
- The source assumes nothing about the data distribution or the labels: the training set is fixed, and the randomness is that of the features alone. Its Section 2.1 says so explicitly, "in our decomposition no probabilistic assumption is made on the data, which is fixed". The data axis is therefore listed as one the statement does not depend on, not as a condition it holds under: it holds whatever the data distribution is, and whatever the training set is, as long as its points are distinct, which the source assumes of its fixed dataset.
- The source writes the ridge penalty as $\lambda$ and the effective ridge as $\tilde\lambda$, and the eigenvalues of the Gram matrix as `d_i`; this note keeps those three as the source has them, and writes the number of training points and of random features as the wiki's $n$ and $m$.