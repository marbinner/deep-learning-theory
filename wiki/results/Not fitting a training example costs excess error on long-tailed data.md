---
type: result
summary: In the unstructured long-tailed model, every algorithm's expected error exceeds the optimum by a sum over the multiplicities of the points it does not fit, with coefficients computed from the frequency prior.
rigor: proved
kind: theorem
provenance: published
source: "[[feldman2020does]]"
locator: "Theorem 2.3"
about: ["[[Memorization and the long tail]]", "[[Long-tailed mixture model]]"]
uses: ["[[Label memorization (definition)]]"]
assumes: ["[[Point frequencies drawn independently from a prior]]", "[[Labeling function drawn from a prior]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Let the setting of [[Point frequencies drawn independently from a prior]] hold, with frequency prior $\rho$ and marginal frequency distribution $\bar\rho^N$, and let the labeling function be drawn from the prior $\mathcal{P}$ of [[Labeling function drawn from a prior]]. Then for every learning algorithm $\mathcal{A}$ and every dataset $Z$ of $n$ examples, the expected error exceeds the optimum by

$$\overline{\mathtt{err}}(\rho, \mathcal{P}, \mathcal{A} \mid Z) \ge \mathtt{opt}(\rho, \mathcal{P} \mid Z) + \sum_{\ell \in [n]} \tau_\ell \cdot \mathtt{errn}_Z(\mathcal{A}, \ell),$$

where

$$\tau_\ell := \frac{\mathbb{E}_{\alpha \sim \bar\rho^N}\bigl[\alpha^{\ell+1} (1-\alpha)^{n-\ell}\bigr]}{\mathbb{E}_{\alpha \sim \bar\rho^N}\bigl[\alpha^{\ell} (1-\alpha)^{n-\ell}\bigr]},$$

and $\mathtt{errn}_Z(\mathcal{A}, \ell)$ is the expected fraction of the points that appear exactly $\ell$ times in $Z$ and that the algorithm mislabels (Definition 2.2 of the source). Taking the expectation over the dataset gives the same bound in expectation, with the sum inside. The coefficient $\tau_\ell$ depends only on the marginal frequency distribution $\bar\rho^N$, on $n$ and on $\ell$; for the Zipf prior over $N = n = 50{,}000$ points, every example the learner does not fit costs at least about $0.47/n$ (Section 1.1, Overview).

```quote
#### Theorem 2.3 .

Let $\pi$ be a frequency prior with a corresponding marginal frequency distribution $\bar{\pi}^{N}$, and ${\mathcal{F}}$ be a distribution over $Y^{X}$. Then for every learning algorithm ${\mathcal{A}}$ and every dataset $Z\in(X\times Y)^{n}$:

$$\overline{\mathtt{err}}(\pi,{\mathcal{F}},{\mathcal{A}}\ |\ Z)\geq\mathtt{opt}(\pi,{\mathcal{F}}\ |\ Z)+\sum_{\ell\in[n]}\tau_{\ell}\cdot\mathtt{errn}_{Z}({\mathcal{A}},\ell),$$

where

$$\tau_{\ell}:=\frac{\mathop{\mathbf{E}}_{\alpha\sim\bar{\pi}^{N}}\left[\alpha^{\ell+1}\cdot(1-\alpha)^{n-\ell}\right]}{\mathop{\mathbf{E}}_{\alpha\sim\bar{\pi}^{N}}\left[\alpha^{\ell}\cdot(1-\alpha)^{n-\ell}\right]}.$$

In particular,

$$\overline{\mathtt{err}}(\pi,{\mathcal{F}},{\mathcal{A}})\geq\mathtt{opt}(\pi,{\mathcal{F}})+\mathop{\mathbf{E}}_{D\sim{\mathcal{D}}_{\pi}^{X},f\sim{\mathcal{F}},S\sim(D,f)^{n}}\left[\sum_{\ell\in[n]}\tau_{\ell}\cdot\mathtt{errn}_{S}({\mathcal{A}},\ell)\right].$$
```

> [!notation]
> - $\overline{\mathtt{err}}$ — the expected error of an algorithm on a dataset: the expectation, over the distribution and the labeling function consistent with the dataset, of the error of the algorithm's prediction. The source writes it as an overline on `err`.
> - $\mathtt{opt}$ — the optimal expected error over all algorithms on the same problem.
> - $\mathtt{errn}_Z(\mathcal{A}, \ell)$ — the normalized error at multiplicity $\ell$: the expected fraction of the points that appear exactly $\ell$ times in the dataset $Z$ and that the algorithm's prediction mislabels; the source defines it in Definition 2.2.
> - $\tau_\ell$ — the cost coefficient at multiplicity $\ell$: the expected frequency of a point that appears $\ell$ times, given that it appears, under the marginal frequency distribution $\bar\rho^N$; it depends only on $\bar\rho^N$, on $n$ and on $\ell$.
> - $\alpha$ — a value of the frequency of a single point, drawn from the marginal frequency distribution $\bar\rho^N$.
> - $Z$ — the dataset, as the source writes it; the wiki's training sample is $S$.
> - $\bar\rho^N$ — the marginal distribution over the frequency of a single point, from [[Point frequencies drawn independently from a prior]].
> - $\rho$ — the frequency prior list, from [[Point frequencies drawn independently from a prior]]; the source writes `\pi`.
> - $\mathcal{P}$ — the prior over labeling functions, from [[Labeling function drawn from a prior]]; the source writes `${\mathcal{F}}`.
> - $\mathcal{A}$ — the algorithm whose expected error is bounded; the wiki's algorithm property names the training procedure.

## Remarks

- The theorem is a lower bound on the excess error of every algorithm, including the optimal one: no algorithm can do better than the sum, and the coefficients say which multiplicities of points are worth fitting.
- The coefficient $\tau_\ell$ is computed from $\bar\rho^N$, the smoothed version of the prior list; the source shows that $\bar\rho^N$ is close to the list itself (Lemma 2.5), so the bound is a property of the prior and the sample size alone.
- For the Zipf prior, $\tau_1$ is on the order of $1/n$, which is what makes memorization necessary: an algorithm that leaves the singletons unfitted pays $\Omega(1)$ excess error, since the number of singletons in a sample of size $n$ from a long-tailed prior is on the order of $n$ (Section 2.3).
- The theorem holds under the two conditions of the unstructured model only; it says nothing about the structure of the data beyond the frequency prior and the labeling prior. The mixture version with subpopulations is [[A long tail costs an uncoupled algorithm the same excess error]].
