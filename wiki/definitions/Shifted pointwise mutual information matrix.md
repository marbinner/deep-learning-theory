---
type: definition
kind: quantity
summary: The matrix whose entry on a word and a context is their pointwise mutual information minus the logarithm of the number of negative samples.
source: "[[Levy and Goldberg (2014)]]"
locator: "Sections 3.1, 3.3 and 4.1, Equations (7), (11) and (12)"
uses: ["[[Word-context co-occurrence data]]", "[[Pointwise mutual information]]"]
review: draft
---

The **shifted pointwise mutual information matrix** is the matrix $M$ whose entry on a word $a$ and a context $z$ is their [[pointwise mutual information]] minus the logarithm of the number of negative samples,

$$M_{az} = \mathrm{PMI}(a,z) - \log \kappa ,$$

where $\mathrm{PMI}$ is the pointwise mutual information of the pair, estimated from the counts of [[Word-context co-occurrence data]], and $\kappa$ is the number of negative samples of the objective that factorizes it. The positive part of the pointwise mutual information matrix is the **positive pointwise mutual information** matrix, $\mathrm{PPMI}(a,z) = \max(\mathrm{PMI}(a,z), 0)$, and the positive part of the shifted matrix is the **shifted positive pointwise mutual information** matrix, $\max(\mathrm{PMI}(a,z) - \log \kappa, 0)$.

```quote
A sparse and consistent alternative from the NLP literature is to use the positive PMI (PPMI) metric, in which all negative values are replaced by 0: $\mathrm{PPMI}(w,c) = \max(\mathrm{PMI}(w,c),0)$ (11) When representing words, there is some intuition behind ignoring negative values: humans can easily think of positive associations (e.g. "Canada" and "snow") but find it much harder to invent negative ones ("Canada" and "desert"). [...] While the PMI matrix emerges from SGNS with $k = 1$, it was shown that different values of $k$ can substantially improve the resulting embedding. With $k > 1$, the association metric in the implicitly factorized matrix is $\mathrm{PMI}(w,c) - \log(k)$. This suggests the use of Shifted PPMI (SPPMI), a novel association metric which, to the best of our knowledge, was not explored in the NLP and word-similarity communities: $\mathrm{SPPMI}_k(w,c) = \max(\mathrm{PMI}(w,c)-\log k,0)$ (12) As with SGNS, certain values of $k$ can improve the performance of $M_{\mathrm{SPPMI}_k}$ on different tasks.
```

> [!notation]
> - $M$ — the shifted pointwise mutual information matrix; $M_{az}$ is its entry on the word $a$ and the context $z$.
> - $\kappa$ — the number of negative samples drawn for each observed pair; the source writes `k`.
> - $\mathrm{PPMI}$ — the positive pointwise mutual information of a word and a context.

## Remarks

- The source writes the shift as `log k` and defines the matrix as `PMI(w,c) − log k` (Section 3.1, Equations (6) and (7)); it calls the unshifted matrix the PMI matrix and the shifted one the shifted PMI matrix.
- The shift is not a property of the corpus: it is fixed by the number of negative samples of the objective, and the source reports that different values of it improve the resulting embeddings on some tasks (Section 4.1).
- The positive part is used because the PMI of an unobserved pair is minus infinity, and because the source reports that positive PMI performs well on word similarity tasks (Section 3.3). Setting the unobserved entries to zero instead is what the source calls inconsistent: a frequent pair that occurs together less often than independence would predict has a negative entry, while a pair that was never observed has zero.
- A matrix of pointwise mutual information is not a kernel: it need not be symmetric, since the words and the contexts are different sets, and it is not positive semi-definite in general.
