---
type: definition
kind: quantity
summary: "The participation ratio of the eigenvalues of a covariance: the squared sum of the eigenvalues over the sum of their squares, a soft count of the effectively non-zero ones."
source: "[[chun2025estimating]]"
locator: "Section 2.2"
review: draft
---

Let $\Sigma$ be a covariance with eigenvalues $\nu_1 \ge \nu_2 \ge \cdots \ge 0$. The **participation ratio** of $\Sigma$ is

$$\gamma = \frac{\left(\sum_i \nu_i\right)^2}{\sum_i \nu_i^2} ,$$

the squared sum of the eigenvalues over the sum of their squares. It is at least $1$ and at most the rank of $\Sigma$: it equals the number of eigenvalues when they are all equal and zero beyond, and it moves only by $O(\varepsilon)$ when one more eigenvalue of size $\varepsilon$ is added, where the rank jumps by one. In a representation of $n$ points in $\mathbb{R}^d$, where $\Sigma$ is the covariance of the activations, the source reads $\gamma$ as the number of directions in which the representation has variance, as opposed to the rank, which counts every direction with any variance at all.

```quote
A dimensionality measure should quantify how many non-zero eigenvalues the covariance matrix [...] has. In the most strict sense, this is given by the rank of $\mathbf{K}^{(\infty)}$. However, the rank is sensitive to small eigenvalues that one might want to ignore. Therefore, a softer count of eigenvalues, participation ratio (PR) $\gamma$, has become a popular measure of dimensionality
```

> [!notation]
> - $\nu_i$ — the $i$-th largest eigenvalue of the covariance whose participation ratio is defined.
> - $\gamma$ — the participation ratio: the squared sum of the eigenvalues over the sum of their squares.
> - $\varepsilon$ — the size of the added eigenvalue in the comparison with the rank.
> - $\Phi$ — the activation matrix of a representation, whose rows are the stimuli and whose columns the neurons.
> - $s_0$ — the tail effective rank of [[Effective rank of a covariance]] with no eigenvalue left out: the participation ratio.

## Remarks

- The source writes the covariance as `K` and its eigenvalues as `\lambda_i`; this wiki writes the covariance $\Sigma$ and its eigenvalues $\nu_i$, because $K$ names a kernel and $\lambda$ the ridge penalty here.
- The participation ratio is the [[Effective rank of a covariance#Remarks|second effective rank of the tail]] $s_0$ with $k = 0$, up to the wiki's renaming: it is one member of the family that the tail effective ranks of [[Effective rank of a covariance]] read off the spectrum. The source computes it on the covariance of the centered activations, $\Phi^\top \Phi / n$ up to the centering, and reports that centering each column across stimuli gives the task dimensionality while centering each row gives the neuron dimensionality (Section 2.2).
- The participation ratio and the [[Effective rank of a matrix (definition)|effective rank]] of a matrix (its spectral entropy) both read the decay of a spectrum, but neither determines the other: the entropy weights the small eigenvalues logarithmically, while the participation ratio weights them quadratically and is dominated by the large ones.
- The source reports that the $\gamma$ largest eigenvalues of a data covariance typically explain 70 to 80 per cent of the variance (Section 2.2, citing Gao et al. 2017).