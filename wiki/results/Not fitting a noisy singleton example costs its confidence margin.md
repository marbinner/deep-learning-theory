---
type: result
summary: In the unstructured long-tailed model with label noise, an algorithm that mispredicts a singleton example whose label is the more likely one pays excess error at least that margin times the singleton coefficient.
rigor: proved
kind: theorem
provenance: published
source: "[[feldman2020does]]"
locator: "Theorem 2.4"
about: ["[[Memorization and the long tail]]", "[[Long-tailed mixture model]]"]
uses: ["[[Label memorization (definition)]]"]
assumes: ["[[Point frequencies drawn independently from a prior]]", "[[Labeling function drawn from a prior]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Let the setting of [[Not fitting a training example costs excess error on long-tailed data]] hold, with the noisy labeling function $\tilde f$ of [[Labeling function drawn from a prior]], and let the confidence margin of a point be the probability that the true labeling function agrees with the observed label of the point, minus the largest probability that it assigns to any other label, truncated above at $0$ (equation (5) of the source), so the margin is non-positive. Then for every algorithm $\mathcal{A}$ and every dataset $Z$ of $n$ examples, the expected error exceeds the optimum by

$$\overline{\mathtt{err}}(\rho, \mathcal{P}, \mathcal{A} \mid Z) \ge \mathtt{opt}(\rho, \mathcal{P} \mid Z) + \tau_1 \sum_{x \,\in\, \mathrm{One}(Z)} \mathtt{conf}(Z, x, \mathcal{P})\,\mathbb{P}_{h \sim \mathcal{A}(Z)}[h(x) \ne y],$$

where $\mathrm{One}(Z)$ is the set of points that appear exactly once in $Z$, and the sum runs over the singletons the algorithm mispredicts, each weighted by its confidence margin. Taking the expectation over the dataset, the same bound holds in expectation. In particular, not fitting a noisy singleton example costs at least its confidence margin times $\tau_1$.

```quote
#### Theorem 2.4 .

Using the notation in (the proof of) Theorem 2.3, we have that

$$\overline{\mathtt{err}}(\pi,{\mathcal{F}},{\mathcal{A}}\ |\ Z)\geq\mathtt{opt}(\pi,{\mathcal{F}}\ |\ Z)+\tau_{1}\cdot\sum_{i\in[n],x_{i}\in X_{Z\#1}}\mathtt{conf}(Z,i,{\mathcal{F}})\cdot\mathop{\mathbf{Pr}}_{h\sim{\mathcal{A}}(Z)}[h(x_{i})\neq y_{i}]$$

In particular,

$$\overline{\mathtt{err}}(\pi,{\mathcal{F}},{\mathcal{A}})\geq\mathtt{opt}(\pi,{\mathcal{F}})+\tau_{1}\cdot\mathop{\mathbf{E}}_{D\sim{\mathcal{D}}_{\pi}^{X},f\sim{\mathcal{F}},S\sim(D,\tilde{f})^{n}}\left[\sum_{i\in[n],x_{i}\in X_{S\#1}}\mathtt{conf}(S,i,{\mathcal{F}})\cdot\mathop{\mathbf{Pr}}_{h\sim{\mathcal{A}}(S)}[h(x_{i})\neq y_{i}]\right].$$
```

> [!notation]
> - $\mathtt{conf}$ — the confidence margin of a point in a dataset: the probability that the true labeling function agrees with the observed label of the point, minus the largest probability that it assigns to any other label, truncated above at $0$, so the margin is non-positive; the source defines it as equation (5).
> - $\mathrm{One}(Z)$ — the set of points that appear exactly once in the dataset $Z$; the source writes it `$X_{Z\#1}$`, and the wiki writes the training sample $S$.
> - $\tau_1$ — the cost coefficient of multiplicity $1$, from [[Not fitting a training example costs excess error on long-tailed data]].
> - $h$ — a predictor drawn from the distribution that the algorithm returns.
> - $\rho$ — the frequency prior list, from [[Point frequencies drawn independently from a prior]]; the source writes `\pi`.
> - $\mathcal{P}$ — the prior over labeling functions, from [[Labeling function drawn from a prior]]; the source writes `${\mathcal{F}}`.
> - $\mathcal{A}$ — the algorithm whose expected error is bounded; the wiki's algorithm property names the training procedure.

## Remarks

- The theorem strengthens Theorem 2.3 of the source to the noisy setting: the mislabeled points are now counted with the confidence margin of the point, and only the singleton multiplicity appears, weighted by $\tau_1$.
- The confidence margin is non-positive: it is $0$ when no other label is more likely than the observed one, and negative by the amount the most likely other label exceeds it. The bound therefore counts the loss from not fitting a singleton whose observed label is the more likely one — the source's condition (Section 2.4: "if for a singleton example $(x,y)$, the posterior probability of label $y$ on $x$ is higher than that of other labels, then fitting label $y$ on $x$ is still the optimal strategy. In this case any algorithm that does not do that will be suboptimal by at least by $\tau_{1}$"). When the observed label is not the most likely one, the margin is $0$ and the term contributes nothing.
- The source states the theorem with the notation of its Section 2.2; this note translates the symbols to the wiki's, with $\rho$ for the frequency prior and $\mathcal{P}$ for the prior over labeling functions.
