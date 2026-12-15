---
type: assumption
summary: "Count correction: a token in a supplied group of size m receives weight e raised to beta times its score divided by m, equivalently its pre-softmax score loses the log of m; the planted item forms a singleton group."
axis: algorithm
source: "[[park2026multiplicity]]"
locator: "Section 4"
review: draft
---

Count correction uses the supplied partition: a token with score $\mathrm{X}$ in a group of size $\mathrm{K}_{d}$ receives weight $\exp(\beta\mathrm{X})/\mathrm{K}_{d}$, equivalently its pre-softmax score $\beta\mathrm{X}$ loses $\log\mathrm{K}_{d}$. Every distractor cluster has size $\mathrm{K}_{d}$ and the planted item forms a singleton group, so the distractor denominator is $\mathcal{Z}_{d}(\beta)/\mathrm{K}_{d}$ and the planted mass is

$$A^{\mathrm{cnt}}_{\star}=\frac{\exp(\beta\mathrm{X}_{\star})}{\exp(\beta\mathrm{X}_{\star})+\mathcal{Z}_{d}(\beta)/\mathrm{K}_{d}}.$$

```quote
Count correction removes this multiplicity advantage using the supplied partition: a token with score $X$ in a group of size $m$ receives corrected weight $e^{\beta X}/m$, equivalently subtracting $\log m$ from its pre-softmax score $\beta X$. [...] Each distractor weight is therefore divided by $m_{d}$, while the planted weight is unchanged.

$$A^{\mathrm{cnt}}_{*}=\frac{e^{\beta X_{*}}}{e^{\beta X_{*}}+\mathcal{Z}_{d}(\beta)/m_{d}},\qquad h_{\mathrm{cnt}}(\beta)=\frac{F(\beta)-\alpha_{2}}{\beta}.$$
```

> [!notation]
> - $\mathrm{X}$ — a distractor token's score, as in [[Gaussian distractor scores in supplied clusters]].
> - $\mathrm{K}_{d}$ — the number of tokens in every cluster. The source writes `m_{d}`, which this wiki gives to the width of a hidden layer, so the note writes it upright, and with the letter `K` because `m` is the width and would read as the width.
> - $\mathrm{X}_{\star}$ — the score of the planted, relevant item. The source writes `X_{*}`, with the star above the line; this note writes `_\star`, the wiki's spelling.
> - $\beta$ — the inverse temperature of the softmax: larger $\beta$ means sharper attention. It equals the sharpening factor of conventional scaled dot-product attention divided by $\sqrt{d}$, so a fixed $\beta$ is not fixed conventional scaling.
> - $\mathcal{Z}_{d}$ — the total unnormalized weight of the distractors, the sum of the weights of all distractor tokens.
> - $A^{\mathrm{cnt}}_{\star}$ — the planted item's attention mass under count correction.

## Remarks

- The condition is the algorithm half of the setting of [[park2026multiplicity]]: it fixes the intervention, count correction, and leaves the law of the scores to [[Gaussian distractor scores in supplied clusters]].
- The correction needs the group sizes as input: the source assumes they are supplied and does not infer them from the keys (Section 6).
- In the basic model the planted item is the unique singleton, so group size alone reveals its location; [[park2026multiplicity]] removes that shortcut with exponentially many singleton distractors in its Corollary 6.