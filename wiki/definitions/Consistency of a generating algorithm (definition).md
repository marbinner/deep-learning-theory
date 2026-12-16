---
type: definition
kind: property
summary: "A generating algorithm is consistent when the probability that its support is not contained in the target language minus the sample tends to zero."
source: "[[kalavasis2024limits]]"
locator: "Definition 2"
review: draft
---

For a target language $\mathcal{K}$ and a sample $\mathcal{T}_n$ of $n$ strings drawn i.i.d. from a valid distribution $\mathcal{P}$, let $\mathcal{G}_n$ be the generator distribution output by the algorithm on $\mathcal{T}_n$. The generation error is

$$\mathrm{gen\_er}(\mathcal{G}_n):=\mathbb{P}_{\mathcal{T}_n\sim\mathcal{P}^n}\!\left[\operatorname{supp}(\mathcal{G}_n)\not\subseteq\mathcal{K}\setminus\mathcal{T}_n\right].$$

A generating algorithm is **consistent** for a language collection in the [[Statistical language generation (definition)|statistical language generation]] setting if, for every valid distribution $\mathcal{P}$, $\lim_{n\to\infty}\mathrm{gen\_er}(\mathcal{G}_n)=0$. Otherwise it is inconsistent. The error is the probability over samples that the support contains some string outside $\mathcal{K}$ or already in $\mathcal{T}_n$.

```quote
A generating algorithm $(\mathpzc{G}_{n})$ for a language collection $\euscr{L}$ is consistent if for any valid distribution $\euscr{P}$, it holds that $\lim_{n\to\infty}\mathrm{gen\_er}(\mathpzc{G}_{n})=0$.
Otherwise, the algorithm is said to be inconsistent.
```

> [!notation]
> - $\mathrm{gen\_er}$ — the generation error of a generator distribution on a sample.
