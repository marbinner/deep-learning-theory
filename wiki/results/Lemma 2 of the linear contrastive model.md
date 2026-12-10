---
type: result
kind: lemma
summary: The update matrix of the gradient flow of the linear contrastive model is the difference of a weighted data covariance and a weighted augmentation covariance.
rigor: proved
provenance: published
source: "[[jing2022dimensional]]"
locator: "Lemma 2"
assumes: ["[[Linear contrastive embedding model]]", "[[InfoNCE loss]]", "[[Gradient flow (definition)]]"]
review: draft
---

In the [[Linear contrastive embedding model|linear contrastive model]], the matrix $M$ of the gradient flow $\frac{\mathrm{d}}{\mathrm{d}t} W = W M$ is a difference of two positive semi-definite matrices,

$$M = \hat{\Sigma}_0 - \hat{\Sigma}_1 ,$$

where $\hat{\Sigma}_0 = \sum_{i,j} \alpha_{ij} (x_i - x_j)(x_i - x_j)^\top$ is a weighted data covariance and $\hat{\Sigma}_1 = \sum_i (1 - \alpha_{ii}) (x'_i - x_i)(x'_i - x_i)^\top$ is a weighted augmentation covariance.

> [!notation]
> - $M$ — the update matrix of the gradient flow of the linear contrastive model: $\frac{\mathrm{d}}{\mathrm{d}t} W = W M$.
> - $\alpha_{ij}$ — the softmax weight of the similarity between the embeddings of examples $i$ and $j$.

```quote
Lemma 2. $X$ is a difference of two PSD matrices: [...] Here $\hat{\Sigma}_{0}=\sum_{i,j}\alpha_{ij}(\textbf{x}_{i}-\textbf{x}_{j})(\textbf{x}_{i}-\textbf{x}_{j})^{T}$ is a weighted data distribution covariance matrix and $\hat{\Sigma}_{1}=\sum_{i}(1-\alpha_{ii})(\textbf{x}_{i}^{\prime}-\textbf{x}_{i})(\textbf{x}_{i}^{\prime}-\textbf{x}_{i})^{T}$ is a weighted augmentation distribution covariance matrix.
```

## Remarks

- The amplitude of the augmentation decides which of the two matrices is larger, and so whether $M$ is positive definite: this is what [[Strong augmentation in the linear contrastive model]] and [[Small augmentation in the two-layer contrastive model]] say.
- The source writes the update matrix as `X` and defines it in its Equation 6; this wiki writes $M$, because $X$ is the matrix of the training inputs throughout the wiki.
- The source proves it in Appendix B.2 and compares it with Theorem 4 of Tian et al. (2020): it applies to InfoNCE with multiple negative terms, allows $\alpha_{ij}$ to vary with the pair, and holds at finite batch size.
- This wiki writes $x_i$ and $x'_i$ for the source's `\textbf{x}_{i}` and `\textbf{x}_{i}^{\prime}`.