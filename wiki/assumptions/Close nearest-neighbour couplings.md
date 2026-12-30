---
type: assumption
summary: Two ways of pairing inputs with their nearest neighbours give distributions within a specified total variation distance.
axis: [data, algorithm]
source: "[[nakkiran2020distributional]]"
locator: "Theorem 2, Appendix G.2, Eq. (26)"
review: draft
---

Draw two independent training sets $S_1$ and $S_2$ of $n$ examples each from $\mathcal{D}$. Fix a nearest-neighbour rule and form two distributions on pairs of inputs.

- For $P$, choose an input uniformly from $S_1$ and pair it with its nearest neighbour in $S_2$.
- For $Q$, draw a fresh input from the same distribution and pair its nearest neighbour in $S_1$ with its nearest neighbour in $S_2$.

The total variation distance between $P$ and $Q$, averaging over the draws of the training sets, is at most $\delta$.

```quote
If we sample two independent train sets $S_{1},S_{2}$, then the following two “couplings” are statistically close:

$\displaystyle\{(x_{i},\mathrm{NN}_{S_{2}}(x_{i}))\}_{\begin{subarray}{c}S_{1}\sim\mathcal{D}^{n}\\
S_{2}\sim\mathcal{D}^{n}\\
x_{i}\in_{R}S_{1}\end{subarray}}\quad\approx_{\delta}\quad\{(\mathrm{NN}_{S_{1}}(x),\mathrm{NN}_{S_{2}}(x))\}_{\begin{subarray}{c}S_{1}\sim\mathcal{D}^{n}\\
S_{2}\sim\mathcal{D}^{n}\\
x\sim\mathcal{D}\end{subarray}}$ (26)
```

> [!notation]
> - $P$ — the law of a random training input paired with its nearest neighbour in the other training set.
> - $Q$ — the law of the two nearest neighbours of a fresh input, one in each training set.
> - $\delta$ — an upper bound on the total variation distance between these two laws.

## Remarks

The condition concerns only the inputs and how the nearest neighbour is chosen. The proof of [[Agreement and accuracy of 1-nearest-neighbour classifiers differ by at most the coupling error]] draws the labels conditional on the inputs after forming each pair.
