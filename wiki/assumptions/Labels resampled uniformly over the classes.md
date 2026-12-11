---
type: assumption
summary: Each training label is replaced, with a fixed probability, by a label drawn uniformly from the two classes, so that it is wrong with probability half of that.
axis: target
source: "[[liu2020early]]"
locator: "Section 3"
review: draft
---

Each training label is kept with probability $1-\Delta_{\text{rep}}$ and otherwise replaced, independently of the other examples, by a label drawn uniformly from the two classes, so that it is wrong with probability $\Delta_{\text{rep}}/2$. The labels are drawn once, before training, and stay the same in every epoch.

```quote
where $\{\tilde{\mathbf{y}}^{[i]}\}_{i=1}^{n}$ are i.i.d. random one-hot vectors which take values $(1,0)$ and $(0,1)$ with equal probability.
```

> [!notation]
> - $\Delta_{\text{rep}}$ — the probability that a training label is replaced by a label drawn uniformly from the two classes, so that a label is wrong with probability $\Delta_{\text{rep}}/2$.

## Remarks

- The source writes the replacement probability as `\Delta`; this note writes it $\Delta_{\text{rep}}$, because the wiki uses `\Delta` for the noise level of [[Uniform label noise]], the probability that a label is wrong.
- This is not [[Uniform label noise]]: there the noise level is the probability that the label is wrong and the replacement is drawn from the incorrect classes only, so the two models agree only after halving one of the probabilities.
