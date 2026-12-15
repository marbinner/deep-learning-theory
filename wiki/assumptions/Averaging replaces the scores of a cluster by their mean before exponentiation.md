---
type: assumption
summary: "Averaging: each distractor cluster receives one weight, e raised to beta times the mean of its token scores, so the token-specific noise is averaged out before exponentiation."
axis: algorithm
source: "[[park2026multiplicity]]"
locator: "Section 5"
review: draft
---

Averaging performs a different operation from count correction: for each cluster with cluster index $a$, the mean of its token scores is

$$\bar{\mathrm{X}}_{a}=\frac{1}{\mathrm{K}_{d}}\sum_{j=1}^{\mathrm{K}_{d}}\mathrm{X}_{aj},$$

and the cluster receives one attention weight $\exp(\beta\bar{\mathrm{X}}_{a})$; the planted item remains a singleton with score $\mathrm{X}_{\star}$. The planted mass is $A^{\mathrm{avg}}_{\star}=\exp(\beta\mathrm{X}_{\star})/(\exp(\beta\mathrm{X}_{\star})+\mathcal{Z}_{d}^{\mathrm{avg}})$ with $\mathcal{Z}_{d}^{\mathrm{avg}}=\sum_{a}\exp(\beta\bar{\mathrm{X}}_{a})$.

```quote
Averaging scores first performs a different operation: for each cluster $a$, compute

$$\bar{X}_{a}=\frac{1}{m_{d}}\sum_{j=1}^{m_{d}}X_{aj},$$

and then assign one attention weight $e^{\beta\bar{X}_{a}}$ to that cluster. The planted item remains a singleton with score $X_{*}$.

$$\mathcal{Z}_{d}^{\mathrm{avg}}=\sum_{a}e^{\beta\bar{X}_{a}},\quad A^{\mathrm{avg}}_{*}=\frac{e^{\beta X_{*}}}{e^{\beta X_{*}}+\mathcal{Z}_{d}^{\mathrm{avg}}},\quad h_{\mathrm{avg}}(\beta)=\frac{f(\beta;\alpha_{1},\rho)}{\beta}.$$
```

> [!notation]
> - $a$ — the index of a distractor cluster: $a = 1, \dots, M_{d}$.
> - $M_{d}$ — the number of distractor clusters.
> - $\mathrm{X}_{aj}$ — the score of the distractor token with token index $j$ in the cluster with cluster index $a$. The source writes the score `X_{aj}`, which this wiki gives to the training-input matrix, so the note writes the score upright.
> - $\mathrm{K}_{d}$ — the number of tokens in every cluster. The source writes `m_{d}`, which this wiki gives to the width of a hidden layer, so the note writes it upright, and with the letter `K` because `m` is the width and would read as the width.
> - $\mathrm{X}_{\star}$ — the score of the planted, relevant item. The source writes `X_{*}`, with the star above the line; this note writes `_\star`, the wiki's spelling.
> - $\beta$ — the inverse temperature of the softmax: larger $\beta$ means sharper attention. It equals the sharpening factor of conventional scaled dot-product attention divided by $\sqrt{d}$, so a fixed $\beta$ is not fixed conventional scaling.
> - $\bar{\mathrm{X}}_{a}$ — the mean of the token scores of the cluster with cluster index $a$.
> - $\mathcal{Z}_{d}^{\mathrm{avg}}$ — the total unnormalized weight of the distractors under averaging: the sum over the clusters of the weight of each cluster's mean score.
> - $A_{\star}$ — the attention mass that the planted item receives. The source writes `A_{*}`.

## Remarks

- The condition is the algorithm half of the setting of [[park2026multiplicity]]: it fixes the intervention, averaging, and leaves the law of the scores to [[Gaussian distractor scores in supplied clusters]].
- The groups must be supplied correctly and the planted item must be a singleton; the source says the result does not claim that arbitrary clustering or merging improves attention (Section 5).
- Averaging may erase the target when a supplied group mixes relevant and irrelevant items (Section 6).