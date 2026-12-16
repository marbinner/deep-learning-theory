---
type: assumption
summary: The sample size exceeds the threshold in the finite-class posterior-sampling bound for the error tolerance and failure probability.
axis: regime
source: "[[buzu2024uniform]]"
locator: "Section 3, Corollary 3.3"
review: draft
---

The sample size $n$ is larger than $(-\log \tilde p + 6 \log(2/\delta))/\varepsilon$ with $0 < \tilde p < 1/2$, where $\tilde p$ is the prior probability of a teacher-equivalent hypothesis, $\varepsilon \in (0, 1)$ is the classification-error threshold and $\delta \in (0, 1/5)$ is the allowed probability threshold.

```quote
For $\varepsilon,\delta$ as above, and any $N$ larger than

$\displaystyle\frac{-\log\left({\tilde{p}}\right)+6\log\left(\frac{2}{\delta}\right)}{\varepsilon}\,,$

the sample complexity, we have that

$\displaystyle\mathbb{P}_{\mathcal{S}}\left(\mathbb{P}_{h\sim\mathcal{P_{S}}}\left(\mathcal{L_{D}}\left(h\right)\geq\varepsilon\right)<\delta\right)\geq 1-\delta\,.$
```

> [!notation]
> - $\tilde p$ — the prior probability that a random hypothesis agrees with the teacher with probability $1$ over inputs drawn from $\mathcal{D}$.
> - $\varepsilon$ — the classification-error threshold.
> - $\delta$ — the probability threshold and the allowed failure probability.

## Remarks

- The source writes the sample size as `$N$`; this wiki writes it as $n$.
- The condition is the sample-size threshold that the finite-class bound requires; it appears in Corollary 3.3 and is derived from Lemma 3.2 (Section 3).
