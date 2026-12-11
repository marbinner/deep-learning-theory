---
type: definition
kind: quantity
aliases: [Expected calibration error (population), Miscalibration]
summary: The expected distance between a classifier's predicted distribution and the conditional distribution of the label given that prediction.
source: "[[vaicenavicius2019evaluating]]"
locator: "Section 3.2, Eq. (5)"
review: draft
---

Let $\varrho \colon \Delta_{C-1} \times \Delta_{C-1} \to [0, \infty)$ be a distance between distributions over the classes, and let $A \subseteq \Delta_{C-1}$ be a set of predictions of interest. The **expected miscalibration** of a probabilistic classifier $g$ on $A$ with respect to $\varrho$ is

$$\mathrm{EM}_{\varrho} = \mathbb{E}\Bigl[ \varrho\bigl(r(g(X)), g(X)\bigr) \;\Big|\; g(X) \in A \Bigr],$$

the expected distance between the predicted distribution and the value of the [[Calibration function]] at that prediction, over the inputs whose prediction lies in $A$. With $\varrho$ the total variation distance and the classifier read through its predicted class alone, it is the quantity that [[Expected calibration error]] estimates from finitely many predictions by bins.

```quote
Often it is desirable to summarize the overall calibration performance in a single number. This can be achieved with the help of a distance function $𝑑 ∶ Δ_{𝑚−1} × Δ_{𝑚−1} → [0, ∞)$ gauging the closeness between the output of a probabilistic classifier and the corresponding value of the calibration function.
```

> [!notation]
> - $\mathrm{EM}_{\varrho}$ — the expected miscalibration with respect to the distance $\varrho$.
> - $\varrho$ — a distance between two distributions over the classes.
> - $A$ — a set of predicted distributions on which the miscalibration is measured.

## Remarks

- The source writes this quantity as `η_d`, with `d` the distance; here the symbol is $\mathrm{EM}_{\varrho}$ because $\eta$ is the learning rate throughout the wiki and $d$ is the input dimension.
- Taking $A$ to be the whole simplex measures miscalibration everywhere; a smaller $A$ focuses on a region of predictions, such as those with high confidence.
- The source also defines the worst-case miscalibration, $\max_{\mu \in A} \varrho(r(\mu), \mu)$, which does not average over the predictions.
- For a fixed partition and a convex distance, the binned estimate of this quantity is at most it in the limit of many samples: [[Binned estimates of the calibration error are lower bounds]].
