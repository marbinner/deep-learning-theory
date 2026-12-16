---
type: definition
kind: property
summary: "A generating algorithm achieves breadth when its support contains every unseen string of the target language with probability tending to one."
source: "[[kalavasis2024limits]]"
locator: "Definition 4"
review: draft
---

In the [[Statistical language generation (definition)|statistical language generation]] setting, a generating algorithm **achieves breadth** for a language collection if, for every valid distribution $\mathcal{P}$ with support $\mathcal{K}$, the generator distribution $\mathcal{G}_n$ on a sample $\mathcal{T}_n$ of $n$ i.i.d. draws satisfies

$$\lim_{n\to\infty}\mathbb{P}\!\left[\operatorname{supp}(\mathcal{G}_n)\supseteq\mathcal{K}\setminus\mathcal{T}_n\right]=1.$$

An algorithm that does not achieve breadth suffers from **mode collapse**: there is a valid distribution $\mathcal{P}$ and some $\varepsilon>0$ such that for infinitely many $n$ its support misses some unseen string of the target language with probability at least $\varepsilon$.

```quote
A generating algorithm $(\mathpzc{G}_{n})$ for a language collection $\euscr{L}$ is said to achieve breadth if,
for any
valid distribution $\euscr{P},$ it holds that
$\lim_{n\to\infty}\Pr[\operatorname{supp}(\mathpzc{G}_{n})\supseteq K\setminus S_{n}]=1$, where
$S_{n}$ is the dataset used to train $\mathpzc{G}_{n},$ i.i.d. from $\euscr{P}.$
Otherwise, the algorithm suffers from mode collapse.
```

> [!notation]
> - $\varepsilon$ — a positive lower bound on the probability that the support misses an unseen string.
