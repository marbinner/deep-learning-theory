---
type: assumption
summary: The training labels are plus or minus one, and the largest eigenvalue of the data Gram matrix grows like the number of samples.
axis: [data, target]
source: "[[li2022analyzing]]"
locator: "Appendix C.1"
review: draft
---

The training labels are $y_i \in \{-1, 1\}$ for every training example $i$, and the largest eigenvalue of the data Gram matrix $X^\top X$ satisfies

$$\lambda_{\max}(X^\top X) = \Theta(n),$$

where $n$ is the number of training samples. The source states this together with the rank condition and the eigendirection decomposition of the targets as the input distribution of Theorem 3; the source writes the norm of $X^\top X$ in the sentence it quotes below, and writes the largest eigenvalue in the statement of the theorem itself.

```quote
We assume $y_{i}=\pm 1$ for all $i\in[n]$, and $\|\mathbf{X}^{\top}\mathbf{X}\|=\Theta(n)$. [...] This property is mentioned in Hu et al. [12]. Empirically, for a randomly selected $k$-sample subset from CIFAR-10, $\|\mathbf{X}^{\top}\mathbf{X}\|/k$ is nearly constant.
```

> [!notation]
> - $\mathbf{X}$ — the data matrix as the source writes it: the training inputs as columns, the transpose of the wiki's $X$.

## Remarks

- The source states the labels $\pm 1$ and the norm condition together as the input distribution of Theorem 3 (Appendix C.1) and of its informal Theorem 1 (Section 4.1); the theorem itself writes the same order condition as $\lambda_{1}=\lambda_{\max}(\mathbf{X}^{\top}\mathbf{X})=\Theta(n)$.
- The source's remark on the norm condition: it is mentioned in Hu et al., and empirically, for a randomly selected $k$-sample subset from CIFAR-10, the norm of $X^\top X$ divided by the subset size is nearly constant.- The condition on the largest eigenvalue is a lower bound on the spectrum of the data Gram matrix, which [[Bounded spectrum of the data Gram matrix]] bounds from both sides: that note requires the largest eigenvalue to be at least twice the second largest, with no order of magnitude of its own.
- The source proves its theorem under the labels $\pm 1$; the statement of the empirical finding of [[cohen2021gradient]] is for classification with both mean squared error and cross-entropy loss.