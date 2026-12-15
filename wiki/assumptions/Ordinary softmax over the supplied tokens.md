---
type: assumption
summary: "The planted item competes under ordinary softmax attention: every distractor token keeps its own score and the uncorrected weight e raised to beta times the score, with the inverse temperature fixed in advance."
axis: algorithm
source: "[[park2026multiplicity]]"
locator: "Section 2"
review: draft
---

Retrieval runs under [[Scaled dot-product attention|softmax]] with no correction and no averaging: every distractor token keeps its own score, and the planted item's attention mass is

$$A_{\star}=\frac{\exp(\beta\mathrm{X}_{\star})}{\exp(\beta\mathrm{X}_{\star})+\mathcal{Z}_{d}(\beta)},\qquad \mathcal{Z}_{d}(\beta)=\sum_{a=1}^{M_{d}}\sum_{j=1}^{\mathrm{K}_{d}}\exp(\beta\mathrm{X}_{aj}),$$

with the inverse temperature $\beta$ fixed in advance.

```quote
Alongside these distractors, let $X_{*}$ denote the score of the single relevant, or planted, item. At inverse temperature $\beta>0$, ordinary softmax attention assigns that item the mass

$$\mathcal{Z}_{d}(\beta)=\sum_{a=1}^{M_{d}}\sum_{j=1}^{m_{d}}e^{\beta X_{aj}},\quad L_{d}(\beta)=d^{-1}\log\mathcal{Z}_{d}(\beta),\qquad A_{*}=\frac{e^{\beta X_{*}}}{e^{\beta X_{*}}+\mathcal{Z}_{d}(\beta)}.
$$
```

> [!notation]
> - $A_{\star}$ — the attention mass that the planted item receives. The source writes `A_{*}`.
> - $a$ — the index of a distractor cluster: $a = 1, \dots, M_{d}$.
> - $M_{d}$ — the number of distractor clusters.
> - $\mathrm{K}_{d}$ — the number of tokens in every cluster. The source writes `m_{d}`, which this wiki gives to the width of a hidden layer, so the note writes it upright, and with the letter `K` because `m` is the width and would read as the width.
> - $\mathrm{X}_{aj}$ — the score of the distractor token with token index $j$ in the cluster with cluster index $a$. The source writes the score `X_{aj}`, which this wiki gives to the training-input matrix, so the note writes the score upright.
> - $\mathrm{X}_{\star}$ — the score of the planted, relevant item. The source writes `X_{*}`, with the star above the line; this note writes `_\star`, the wiki's spelling.
> - $\beta$ — the inverse temperature of the softmax: larger $\beta$ means sharper attention. It equals the sharpening factor of conventional scaled dot-product attention divided by $\sqrt{d}$, so a fixed $\beta$ is not fixed conventional scaling.
> - $\mathcal{Z}_{d}$ — the total unnormalized weight of the distractors, the sum of the weights of all distractor tokens.

## Remarks

- The condition is the algorithm half of the setting of [[park2026multiplicity]]: it fixes the intervention, ordinary softmax, and leaves the law of the scores to [[Gaussian distractor scores in supplied clusters]].
- The source writes the distractor denominator $\mathcal{Z}_{d}$ and its normalized log weight `L_{d}`; this note keeps only the distractor denominator, and the normalized log weight belongs to [[The retrieval threshold of attention to a planted item with clustered distractors]].
- Two other interventions compete with it: count correction ([[Count correction divides each token weight by the supplied group size]]) and averaging ([[Averaging replaces the scores of a cluster by their mean before exponentiation]]).