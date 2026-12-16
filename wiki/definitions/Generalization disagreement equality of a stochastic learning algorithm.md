---
type: definition
kind: property
aliases: [GDE]
summary: A stochastic learning algorithm satisfies the generalization disagreement equality on a distribution when the expected disagreement rate of two of its independent runs equals the expected test error of one run.
source: "[[jiang2022assessing]]"
locator: "Definition 4.1, Eq. (3)"
assumes: ["[[Two independent runs of one stochastic training algorithm]]"]
uses: ["[[Ensemble of the runs of a stochastic learning algorithm]]", "[[Disagreement rate of two hypotheses]]"]
review: draft
---

Let $\mathcal{A}$ be a stochastic learning algorithm whose runs are distributed as $h \sim \mathscr{H}_{\mathcal{A}}$, and let $\mathcal{D}$ be the distribution of the data. The algorithm **satisfies the generalization disagreement equality** (GDE) on $\mathcal{D}$ when

$$\mathbb{E}_{h, h' \sim \mathscr{H}_{\mathcal{A}}}\bigl[\texttt{Dis}_{\mathcal{D}}(h, h')\bigr] = \mathbb{E}_{h \sim \mathscr{H}_{\mathcal{A}}}\bigl[\texttt{TestErr}_{\mathcal{D}}(h)\bigr] ,$$

with $\texttt{Dis}_{\mathcal{D}}$ the [[Disagreement rate of two hypotheses]] and $\texttt{TestErr}_{\mathcal{D}}(h) = \mathbb{E}_{(x,y) \sim \mathcal{D}}[\mathbf{1}\{h(x) \neq y\}]$ the test error of one run: the expected disagreement of two independent runs of the algorithm equals the expected test error of one, both on $\mathcal{D}$. The equality is in expectation over the runs of the algorithm; it does not say that it holds for each pair, although the source observes that it does approximately in its experiments.

> [!notation]
> - $\texttt{TestErr}_{\mathcal{D}}(h)$ — the test error of the hypothesis $h$ on the distribution $\mathcal{D}$: the probability that $h$ predicts the true label wrongly on a new draw from $\mathcal{D}$.
> - $h'$ — a second hypothesis, the output of a second independent run of the same learning algorithm as $h$.
> - $\mathscr{H}_{\mathcal{A}}$ — the distribution over hypotheses that the algorithm $\mathcal{A}$ induces; $h \sim \mathscr{H}_{\mathcal{A}}$ is one run of the algorithm.

```quote
#### Definition 4.1 .

The stochastic learning algorithm ${\mathcal{A}}$ satisfies the Generalization Disagreement Equality (GDE) on the distribution $\mathscr{D}$ if,

$$\mathbb{E}_{h,h^{\prime}\sim\mathscr{H}_{\mathcal{A}}}[\texttt{Dis}_{\mathscr{D}}(h,h^{\prime})]=\mathbb{E}_{h\sim\mathscr{H}_{\mathcal{A}}}[\texttt{TestErr}_{\mathscr{D}}(h)].$$

(3)
```

## Remarks

- The equality is a property of the algorithm and the distribution, not of one pair of trained networks: a pair whose disagreement happens to equal its test error does not satisfy it, and a pair whose disagreement differs from its test error does not refute it. The source keeps the expectation form because it captures the phenomenon and is easier to analyze (its Section 4).
- [[nakkiran2020distributional]] state the earlier version of the observation as the Agreement Property (their Conjecture 2), for two classifiers trained on two independent train sets; the source of this definition names the phenomenon GDE "to be more explicit and to avoid confusion regarding certain technical differences" (its Section 1, footnote 1), and extends the observation to pairs trained on the same data.
- The theorems of [[jiang2022assessing]] give sufficient conditions: [[Class-wise calibration of an ensemble|class-wise calibration]] of the [[Ensemble of the runs of a stochastic learning algorithm|ensemble]] (its Theorem 4.1), the weaker [[Class-aggregated calibration]] (its Theorem B.1), and the [[Class aggregated calibration error]] bounds the gap when neither holds exactly (its Theorem 4.2). Calibration is sufficient but not necessary ([[jiang2022assessing]], Proposition B.1).