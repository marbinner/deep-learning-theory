---
type: assumption
summary: The covariance of the features is well approximated by a small number of principal components, leaving only a small residual outside the leading subspace.
axis: data
source: "[[prieto2026from]]"
locator: "Section 3.1, The case of real data"
review: draft
---

The covariance $\Sigma$ of the feature vector is well approximated by a small number of principal components: most of its variance lies in a low-dimensional leading subspace, and the variance outside the top $m$ directions is small relative to the reconstructed signal. The source calls this the approximately low-rank case of real data; it is weaker than requiring the covariance to have rank at most the bottleneck $m$.

```quote
In real-world data, including the text data we consider, the covariance is often well approximated by a small number of principal components (Deerwester et al., 1990; Blei et al., 2003; Udell and Townsend, 2019), making $\mathbf{\Sigma}$ approximately low-rank.
```

> [!notation]
> - $\mathbf{\Sigma}$ — the source's covariance matrix, written $\Sigma$ in this note.

## Remarks

The source writes the feature covariance as `\Sigma`. When the covariance is only approximately low-rank, the residual outside the top $m$ subspace contaminates the interference of [[Interference in a linear autoencoder is proportional to the signal when the feature covariance has rank at most the bottleneck|the exact low-rank case]], and the source says a ReLU with negative bias can suppress the residual false positives (Section 3.1). The source gives a lower bound on the squared residual by the Frobenius norm of the best rank-$m$ approximation, and notes that the residual shrinks as the spectrum concentrates.
