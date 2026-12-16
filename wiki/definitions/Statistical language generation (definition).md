---
type: definition
kind: object
summary: "The statistical task in which i.i.d. samples are drawn from an unknown distribution supported on a target language, and an algorithm outputs a distribution over strings."
axis: [data, target, algorithm, regime]
source: "[[kalavasis2024limits]]"
locator: "Section 1.1.1 and Definition 1"
review: draft
---

Let $\mathcal{X}$ be a countable domain of strings and let $\mathcal{C}$ be a countable collection of languages, each a subset of $\mathcal{X}$. An unknown target language $\mathcal{K}\in\mathcal{C}$ admits any distribution $\mathcal{P}$ over $\mathcal{X}$ whose support equals $\mathcal{K}$; such a distribution is **valid** for $\mathcal{K}$. The algorithm observes a sample $\mathcal{T}_n$ of $n$ strings drawn i.i.d. from $\mathcal{P}$ and outputs a generator distribution $\mathcal{G}_n$ over $\mathcal{X}$, given by a computable mapping from samples to distributions.

**Statistical language generation** is this task when $n$ grows without bound, and the generated strings are judged against the unseen part $\mathcal{K}\setminus\mathcal{T}_n$ of the target language. It fixes the data distribution, the target language and collection, the algorithm that maps samples to generator distributions, and the asymptotic sample-size regime.

```quote
A generating (or learning) algorithm is a sequence of computable mappings $(\mathpzc{G}_{n})=(\mathpzc{G}_{n})_{n\in\mathbb{N}}$ from samples $S\subseteq\euscr{X}^{n}$ to generators, which are simply distributions over the domain $\euscr{X}$. More formally, a generating algorithm is a sequence of mappings from samples to Turing machines that generate samples from an (explicitly or implicitly) defined distribution over strings.

In the statistical setting we consider, the learner observes samples from an unknown distribution which is valid for some unknown language $K$ in the collection $\euscr{L}=\{L_{1},L_{2},\dots\}$.

#### Definition 1 (Valid Distribution [ Ang88a ] ) .

A distribution $\euscr{P}$ over a countable domain $\euscr{X}$ is valid with respect to a countable language collection $\euscr{L}$ if its support is the same as some language
$K\in\euscr{L}.$
```

> [!notation]
> - $\mathcal{C}$ — the countable collection of candidate infinite languages.
> - $\mathcal{K}$ — the unknown target language chosen from $\mathcal{C}$.
> - $\mathcal{P}$ — a valid distribution over $\mathcal{X}$, whose support equals $\mathcal{K}$.
> - $\mathcal{T}_n$ — the set of $n$ strings drawn i.i.d. from $\mathcal{P}$.
> - $\mathcal{G}_n$ — the generator distribution over $\mathcal{X}$ output on the sample $\mathcal{T}_n$.
> - $\operatorname{supp}$ — the support of a distribution: the strings assigned positive probability.

## Remarks

The source writes the collection as `\mathcal{L}`, the target as `K`, the sample set as `S_n` and each generator as `\mathcal{G}_n`; this note writes them $\mathcal{C}$, $\mathcal{K}$, $\mathcal{T}_n$ and $\mathcal{G}_n$, because the wiki uses $K$ for a kernel and $\mathcal{L}$ for the training objective. Valid distributions are the statistical analogue of the realizable setting: every sampled string belongs to the target language, and every string of the target language has positive probability eventually as $n$ grows (Section 1.1.1).
