---
type: assumption
summary: The patterns are binary vectors of length 784 drawn from skewed Rademacher distributions or from binarized MNIST, grouped into subsets selected to have a prescribed average pairwise Hamming separation.
axis: data
models: ["[[Hopfield network]]"]
source: "[[bielmeier2025effects]]"
locator: "Section 3, Dataset Construction"
review: draft
---

The patterns are **binary patterns with controlled Hamming separation**. Each pattern is a vector in $\{-1, +1\}^N$ with $N = 784$, taken from one of two sources: skewed independent Rademacher coordinates, where the distribution parameter is taken in $(0.5, 1]$ in steps of $0.01$ and the average pairwise Hamming distance ranges over $(0, 392)$; or binarized MNIST images at threshold $128$, where a greedy selection procedure produces subsets with average pairwise Hamming distance between $30$ and $190$. In both cases the patterns are grouped into subsets of $s = 50$ patterns, and the subsets are constructed so that the average pairwise Hamming distance within a subset takes a prescribed value.

> [!notation]
> - $N$ — the number of features of a pattern: $N = 784$.
> - $s$ — the number of patterns in a constructed subset: $s = 50$.

```quote
Dataset Construction. We create two main datasets to compare capacity dynamics. The first dataset is the baseline, an ”artificial” dataset that contains 50 subsets of skewed i.i.d. Rademacher patterns. This distribution is parameterized by a single parameter which determines whether we sample $1$ or $-1$. We vary the parameter between (0.5, 1] in steps of $eps=0.01$, resulting in a dataset of size $50\times\ 50\times\ 784$. The average Hamming distance consequently ranges from $(0,392)$. The second dataset consists of binarized MNIST images at threshold 128. We use a greedy selection procedure—an iterative hill-climbing algorithm—to ensure a specified Hamming distance in each subset. Specifically, we randomly sample a pattern and accept it into our subset only if it increases or maintains the target HD across all previously accepted patterns. Since data structure inherent to MNIST limits average separation in subsets to $30\leq HD\leq 190$, we create 53 subsets to evenly space out data points. This results in a dataset of size $53\times 50\times 784$.
```

## Remarks

- The synthetic dataset has 50 subsets of 50 patterns and the binarized MNIST dataset has 53 subsets of 50 patterns, all in dimension $784$.
- The source uses these two datasets to compare synthetic feature correlations with the feature correlations of binarized MNIST at a matched average separation.
