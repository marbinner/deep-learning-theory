---
type: assumption
summary: Two hypotheses are compared that come from two independent runs of one stochastic learning algorithm, so their joint distribution is the product of the algorithm's distribution over hypotheses.
axis: algorithm
source: "[[jiang2022assessing]]"
locator: "Section 3, Notations"
review: draft
---

The two hypotheses $h$ and $h'$ of a comparison are drawn independently from the distribution $\mathscr{H}_{\mathcal{A}}$ that one stochastic learning algorithm $\mathcal{A}$ induces over hypotheses, $h, h' \sim \mathscr{H}_{\mathcal{A}}$: each is the output of one run of the same algorithm, and the runs share no randomness. The stochasticity of $\mathcal{A}$ may come from any source — the random initialization of the weights, the order in which a fixed training set is presented, or the training data itself, drawn at random or split into disjoint halves — and the two runs may differ in any combination of these sources.

> [!notation]
> - $\mathcal{A}$ — a stochastic learning algorithm: any rule that turns data into a hypothesis at random.
> - $h'$ — a second hypothesis, the output of a second independent run of the same learning algorithm as $h$.
> - $\mathscr{H}_{\mathcal{A}}$ — the distribution over hypotheses that the algorithm $\mathcal{A}$ induces; $h \sim \mathscr{H}_{\mathcal{A}}$ is one run of the algorithm.

```quote
Let ${\mathcal{A}}$ be a stochastic training algorithm that induces a distribution $\mathscr{H}_{\mathcal{A}}$ over hypotheses in ${\mathcal{H}}$. Let $h,h^{\prime}\sim\mathscr{H}_{\mathcal{A}}$ denote random hypotheses output by two independent runs of the training procedure. We note that the stochasticity in ${\mathcal{A}}$ could arise from any arbitrary source. This may arise from either the fact that each $h$ is trained on a random dataset drawn from $\mathscr{D}$ or even a completely different distribution $\mathscr{D}^{\prime}$. The stochasticity could also arise from merely a different random initialization or data ordering.
```

## Remarks

- The condition fixes only that the two runs are independent draws from one algorithm's distribution over hypotheses. It says nothing about what the algorithm is, what data it saw, or how much the two runs differ: [[jiang2022assessing]] measures the disagreement of pairs that differ in initialization only (DiffInit), in data order only (DiffOrder), in the data only (DiffData) and in both (AllDiff), and all four behave alike to first order (its Section 3).
- It is weaker than an assumption that the two runs were trained on different data: the pairs of the observation include pairs trained on the same data in the same amount, differing only in the seed, and the equality still holds approximately.
- The ensemble of [[Ensemble of the runs of a stochastic learning algorithm]] is built from the same distribution $\mathscr{H}_{\mathcal{A}}$: the two runs of the pair are two independent draws from it, and the ensemble averages over all of them.