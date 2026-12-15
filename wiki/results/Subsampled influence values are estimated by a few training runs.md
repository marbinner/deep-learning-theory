---
type: result
summary: The subsampled memorization and influence values of every training example are estimated to standard deviation sigma by running the learning algorithm on t random subsets, with squared error at most 1/(p t) + 1/((1-p) t) + exp(-p t/16)/2.
rigor: proved
kind: lemma
provenance: published
source: "[[feldman2020what]]"
locator: "Lemma 2.1"
about: ["[[Memorization and the long tail]]"]
assumes: []
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
review: draft
---

Let $S$ be a dataset of $n$ examples, $\mathcal{A}$ a learning algorithm, $m$ a subset size in $[n]$ and $t$ a number of training runs. Then there is an algorithm that runs $\mathcal{A}$ $t$ times and outputs estimates $(\mu_i)_{i \in [n]}$ such that for every example $i$ and every $p = \min(m/n, 1 - m/n)$,

$$\mathbb{E}\bigl[(\mathtt{infl}_m(\mathcal{A}, S, i, z) - \mu_i)^2\bigr] \le \frac{1}{pt} + \frac{1}{(1-p)t} + \frac{\exp(-pt/16)}{2},$$

where $\mathtt{infl}_m$ is the subsampled influence value of example $i$ on a test example $z$: the expected influence of $i$ when the algorithm is trained on a random subset of $m$ examples that includes $i$, and the expectation is over the randomness of the algorithm and of the estimator. The estimator thus estimates every memorization and influence value to standard deviation $\sigma$ with $O(1/\sigma^2)$ training runs, rather than the $O(n/\sigma^2)$ that estimating the full influence of every example would require.

```quote
#### Lemma 2.1 .

There exists an algorithm that for every dataset $S\in(X\times Y)^{n}$, learning algorithm ${\mathcal{A}}$, $m\in[n]$ and integer $t$, runs ${\mathcal{A}}$ $t$ times and outputs estimates $(\mu_{i})_{i\in[n]}$ such that for every
$i\in[n]$ and $p=\min(m/n,1-m/n)$,

$$\mathop{\mathbf{E}}\left[(\mathtt{infl}_{m}({\mathcal{A}},S,i,z)-\mu_{i})^{2}\right]\leq\frac{1}{pt}+\frac{1}{(1-p)t}+\frac{e^{-pt/16}}{2},$$

where the expectation is with respect to the randomness of ${\mathcal{A}}$ and the randomness of the estimation algorithm.
```

> [!notation]
> - $\mathcal{A}$ — the learning algorithm whose influence values are estimated; the wiki's algorithm property names the training procedure.
> - $\mathtt{infl}_m$ — the subsampled influence value: the expected influence of training example $i$ on a test example $z$ when the algorithm is trained on a random subset of $m$ examples that includes $i$. The source defines the full influence as equation (3) and the subsampled value as the expectation over subsets of size $m$.
> - $\mu_i$ — the estimate of the subsampled influence value of example $i$ output by the estimator.
> - $z$ — the test example whose accuracy the influence is measured on; the source writes it as a pair $(x'_j, y'_j)$ in equation (3).

## Remarks

- The source calls the estimator its primary technical contribution: estimating the memorization and influence values of all $n$ examples within standard deviation $\sigma$ from the full-sample influence requires training on the order of $n/\sigma^2$ models, while the subsampled values are estimated with $O(1/\sigma^2)$ runs (the source states this just before the lemma).
- The bound has three terms: two variance terms that shrink as $1/t$ and one exponential term that is negligible once $pt$ is large. The estimator runs the algorithm on $t$ random subsets of size $m$ and averages the accuracies on the subsets that contain the example with those that do not. The symbol $p$ is a quantity of the bound, $p=\min(m/n,1-m/n)$; the subsets are drawn uniformly, so an example appears in about $tm/n$ of them.
- The lemma is stated for the subsampled influence value; the memorization value of an example is its influence on itself, so the same bound estimates it.
