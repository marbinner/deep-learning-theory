---
type: result
summary: On a mixture of subpopulations, every learning algorithm that leaves examples unfitted has expected error above the optimum by a weighted count of them; on a long-tailed mixture the singleton weight makes the excess error of order one.
rigor: proved
kind: theorem
provenance: published
source: "[[feldman2020does]]"
locator: "Theorem 2.3"
assumes: ["[[Mixture of subpopulations with a frequency prior]]"]
independent-of: ["target", "objective", "algorithm", "initialization", "regime"]
quantity: "[[Population risk]]"
about: ["[[Differential privacy and memorization]]"]
review: draft
---

Let the data come from a mixture of subpopulations with a frequency prior $\nu$, and let the labels come from any distribution $\mathcal{P}$ over labelling functions. For every learning algorithm $\mathcal{A}$, the expected error of $\mathcal{A}$ over the frequency prior, the labelling prior and a sample of $n$ examples satisfies

$$\overline{\operatorname{err}}(\nu, \mathcal{P}, \mathcal{A}) \ge \operatorname{opt}(\nu, \mathcal{P}) + \mathbb{E}\left[\sum_{\ell=1}^{n} \tau_\ell \, \operatorname{errn}_S(\mathcal{A}, \ell)\right],$$

where $\operatorname{opt}$ is the smallest expected error achievable by any algorithm in the same setting; $\operatorname{errn}_S(\mathcal{A}, \ell)$ is the expected number of indices $i$ for which $x_i$ appears exactly $\ell$ times in $S$ and is misclassified by the algorithm's output, the expectation over the algorithm's randomness, divided by $\ell$; and $\tau_\ell$ is the expected frequency of a point given that it appears $\ell$ times in the sample.

```quote
Let $\pi$ be a frequency prior with a corresponding marginal frequency distribution $\bar{\pi}^{N}$, and ${\mathcal{F}}$ be a distribution over $Y^{X}$. Then for every learning algorithm ${\mathcal{A}}$ and every dataset $Z\in(X\times Y)^{n}$:

$$\overline{\mathtt{err}}(\pi,{\mathcal{F}},{\mathcal{A}}\ |\ Z)\geq\mathtt{opt}(\pi,{\mathcal{F}}\ |\ Z)+\sum_{\ell\in[n]}\tau_{\ell}\cdot\mathtt{errn}_{Z}({\mathcal{A}},\ell),$$

where

$$\tau_{\ell}:=\frac{\mathop{\mathbf{E}}_{\alpha\sim\bar{\pi}^{N}}\left[\alpha^{\ell+1}\cdot(1-\alpha)^{n-\ell}\right]}{\mathop{\mathbf{E}}_{\alpha\sim\bar{\pi}^{N}}\left[\alpha^{\ell}\cdot(1-\alpha)^{n-\ell}\right]}.$$

In particular,

$$\overline{\mathtt{err}}(\pi,{\mathcal{F}},{\mathcal{A}})\geq\mathtt{opt}(\pi,{\mathcal{F}})+\mathop{\mathbf{E}}_{D\sim{\mathcal{D}}_{\pi}^{X},f\sim{\mathcal{F}},S\sim(D,f)^{n}}\left[\sum_{\ell\in[n]}\tau_{\ell}\cdot\mathtt{errn}_{S}({\mathcal{A}},\ell)\right].$$
```

> [!notation]
> - $\overline{\operatorname{err}}$ — the expected error of an algorithm over the random frequency prior, the random labelling and the sample.
> - $\operatorname{opt}$ — the smallest expected error that any algorithm achieves in the same setting.
> - $\operatorname{errn}_S(\mathcal{A}, \ell)$ — the expected number of indices $i$ for which $x_i$ appears exactly $\ell$ times in $S$ and is misclassified by the output of $\mathcal{A}$, the expectation over the algorithm's randomness, divided by $\ell$.
> - $\tau_\ell$ — the expected frequency of a point given that it appears $\ell$ times in the sample.
> - $\mathcal{P}$ — the distribution over labelling functions from which the labels are drawn.
> - $\mathcal{A}$ — a learning algorithm: a model together with a training procedure.

## Proof

In the source, Section 2.3. The proof conditions on the sample and writes the expected error as a sum over the points of the domain of the probability that the output misclassifies the point times the expected frequency of the point given the sample. For a point that appears $\ell$ times, the source's Lemma 2.1 evaluates that frequency as $\tau_\ell$, which gives the bound for every sample; the algorithm that fits the sample and predicts the most likely label elsewhere attains $\operatorname{opt}$.

## Remarks

- The theorem holds for every frequency prior and every labelling prior $\mathcal{P}$; what the long tail changes is the weight $\tau_\ell$, not the validity of the bound. The source notes that the optimal algorithm does not need to know the frequency prior.
- On a long-tailed prior ([[Long-tailed subpopulation frequencies]]) with a non-negligible weight at frequencies of order $1/n$, the weight $\tau_1$ of a singleton example is of order $1/n$, so an algorithm that leaves a constant fraction of the singleton examples misclassified has excess error of order one, however large $n$ is.
- The model is an unstructured finite domain in which each point is a subpopulation. The source's Section 3 extends it to continuous mixture models under a coupling condition; it shows the condition for linear predictors and expects it to apply to nearest-neighbour rules.
- The displayed bound is in expectation over the frequency prior, the labelling prior and the sample; the source also gives a version conditioned on a fixed dataset.
- The statement is about an abstract finite domain and names no model system or architecture; its page records that under "Warnings that remain".
