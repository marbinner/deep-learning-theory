---
type: result
summary: A differentially label-private prediction algorithm cannot predict a label it has not been trained on, and in the long-tailed model its expected error exceeds the optimum by the confidence margins of the singletons it misses.
rigor: proved
kind: theorem
provenance: published
source: "[[feldman2020does]]"
locator: "Theorem 4.8"
about: ["[[Memorization and the long tail]]", "[[Long-tailed mixture model]]"]
uses: ["[[Label memorization (definition)]]"]
assumes: ["[[Point frequencies drawn independently from a prior]]", "[[Labeling function drawn from a prior]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Let $\mathcal{A}$ be an $(\varepsilon, \delta)$-differentially label-private prediction algorithm, so that for every dataset and every set of labels, the probability that $\mathcal{A}$ predicts a label in the set changes by at most a factor $\exp(\varepsilon)$, plus $\delta$, when one label of the dataset changes. Let $Q$ be an arbitrary distribution over the label set $Y$, and let $S^{\langle i, y \rangle}$ be the dataset in which the $i$-th label has been replaced by $y$. Then for every dataset, every index and every label $y$,

$$\mathbb{P}_{y \sim Q,\, h \sim \mathcal{A}(S^{\langle i, y \rangle})}[h(x) = y] \le \exp(\varepsilon) \cdot \lVert Q \rVert_\infty + \delta.$$

In particular, in the setting of [[Not fitting a noisy singleton example costs its confidence margin]], for every distribution and labeling prior, the expected normalized error at multiplicity $1$ is at least the expected sum, over the singletons, of $1 - \exp(\varepsilon)$ times the largest conditional probability of the observed label given the rest of the dataset, minus $\delta$, and consequently

$$\overline{\mathtt{err}}(\rho, \mathcal{P}, \mathcal{A}) \ge \mathtt{opt}(\rho, \mathcal{P}) + \tau_1 \cdot \mathbb{E}_{D \sim \mathcal{D}_\rho^X,\, f \sim \mathcal{P},\, S \sim (D, \tilde f)^n}\left[\sum_{x \,\in\, \mathrm{One}(S)} \mathtt{conf}(S, x, \mathcal{P})\left(1 - \exp(\varepsilon)\,\lVert \mathcal{P}(x \mid S^{\setminus x}) \rVert_\infty - \delta\right)\right].$$

Here $\mathrm{One}(S)$ is the set of points that appear exactly once in $S$; the source writes it `$X_{S\#1}$`, and $\lVert \mathcal{P}(x \mid S^{\setminus x}) \rVert_\infty$ is the largest probability the labeling prior assigns to any single label of $x$ conditioned on the rest of the dataset. Differential privacy for predictions therefore forces excess error on long-tailed data: the privacy constraint bounds how much the prediction on a point can change when its label changes, and the source proves this excess-error bound directly for such algorithms (Theorem 4.8), noting that any algorithm that satisfies this notion of privacy is $(\exp(\varepsilon) - 1 + \delta)$-memorization limited and that a slightly more careful analysis gives analogues of Lemma 4.4 and Corollary 4.6 of the source.

```quote
#### Theorem 4.8 .

Let ${\mathcal{A}}$ be an $(\epsilon,\delta)$-differentially label-private prediction algorithm and let $\rho$ be an arbitrary distribution over $Y$. For a dataset $S=(x_{i},y_{i})_{i\in[n]}$, $i\in[n]$ and $y\in Y$, we have:

$$\mathop{\mathbf{Pr}}_{y\sim\rho,h\sim{\mathcal{A}}(S^{i\leftarrow y})}\left[h(x)=y\right]\leq e^{\epsilon}\cdot\|\rho\|_{\infty}+\delta.$$

In particular, in the setting of Thm. 2.4, for every distribution $D$ and labeling prior ${\mathcal{F}}$,

$$\mathop{\mathbf{E}}_{f\sim{\mathcal{F}},S\sim(D,\tilde{f})^{n}}\left[\mathtt{errn}_{S}({\mathcal{A}},1)\right]\geq\mathop{\mathbf{E}}_{f\sim{\mathcal{F}},S\sim(D,\tilde{f})^{n}}\left[\sum_{i\in[n],\ x_{i}\in X_{S\#1}}1-e^{\epsilon}\cdot\|{\mathcal{F}}(x_{i}|S^{\setminus i})\|_{\infty}-\delta\right].$$

and, consequently,

$$\overline{\mathtt{err}}(\pi,{\mathcal{F}},{\mathcal{A}})\geq\mathtt{opt}(\pi,{\mathcal{F}})+\tau_{1}\cdot\mathop{\mathbf{E}}_{D\sim D_{\pi}^{X},f\sim{\mathcal{F}},S\sim(D,\tilde{f})^{n}}\left[\sum_{i\in[n],\ x_{i}\in X_{S\#1}}\mathtt{conf}(S,i,{\mathcal{F}})\left(1-e^{\epsilon}\cdot\|{\mathcal{F}}(x_{i}|S^{\setminus i})\|_{\infty}-\delta\right)\right].$$
```

> [!notation]
> - $Q$ — an arbitrary distribution over the label set $Y$, over which the bound is taken; the source writes it `$\rho$`.
> - $\varepsilon$ — the privacy parameter of differential label privacy for predictions: the factor by which the probability of predicting a label set may change when one label in the dataset changes; the source writes it `$\epsilon$`.
> - $\delta$ — the failure probability of the privacy condition: the additive slack in the inequality above.
> - $h$ — a predictor drawn from the distribution that the algorithm returns.
> - $\mathtt{errn}_S(\mathcal{A}, 1)$ — the normalized error at multiplicity $1$: the expected fraction of the singleton points of the sample that the algorithm mislabels.
> - $\mathtt{conf}$ — the confidence margin of a point, from [[Not fitting a noisy singleton example costs its confidence margin]].
> - $\tau_1$ — the cost coefficient of multiplicity $1$, from [[Not fitting a training example costs excess error on long-tailed data]].

## Remarks

- The theorem extends the cost of memorization to the privacy setting: an algorithm that satisfies differential label privacy for predictions is $(\exp(\varepsilon) - 1 + \delta)$-memorization limited (the source notes this just before the theorem), and the paper proves the analogous excess-error bound directly for this case (Theorem 4.8), as an analogue of Lemma 4.4 and Corollary 4.6, which bound any memorization-limited algorithm. The proof closes with "The rest of the claim follows as before": the bound of Corollary 4.6 with the memorization limit $\exp(\varepsilon) - 1 + \delta$ in place of the algorithm's memorization limit.
- The result is the source's answer to the question of what differential privacy costs on long-tailed data: the privacy constraint bounds the algorithm's ability to fit the singletons, and Theorem 4.8 turns that into excess error. The source extends the theorem to any subpopulation from which only $\ell$ examples have been observed using the group privacy property (Section 4.3).
- For the Zipf prior and $N \ge n$, any algorithm whose memorization limit is a constant strictly below $1 - 1/|Y|$ has excess error of order $1$ (Section 4.2, as the source states for Corollary 4.6).
- The theorem holds under the two conditions of the unstructured model; the mixture version follows by the same argument with the coupling strengths of Theorem 3.2.
