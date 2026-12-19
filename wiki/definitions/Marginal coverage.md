---
type: definition
kind: property
summary: "The property that a prediction set contains the true label with probability almost exactly one minus the error level, averaged over the draw of the calibration and test examples."
source: "[[angelopoulos2023gentle]]"
locator: "Section 1, Equation (1)"
uses: ["[[Split conformal prediction]]"]
review: draft
---

A prediction set $\mathcal{C}$ has **marginal coverage** when the probability that it contains the true label is almost exactly $1-\alpha$: between $1-\alpha$ and $1-\alpha + \frac{1}{n+1}$, where $n$ is the number of calibration examples.

$$1-\alpha \leq \mathbb{P}\left( Y_{\mathrm{test}} \in \mathcal{C}(X_{\mathrm{test}}) \right) \leq 1-\alpha + \frac{1}{n+1}.$$

The lower bound holds for any score function and any distribution of the data; the upper bound holds when the scores have a continuous joint distribution, or with a tie-breaking modification, as the source's Theorems 1 and D.2 state. The probability is marginal because it is averaged over the randomness in the calibration and test points, not conditioned on the input. The name says what the guarantee is not: it is not conditional coverage, which asks for the same probability given the test input.

```quote
Using $\hat{f}$ and the calibration data, we seek to construct a prediction set of possible labels $\mathcal{C}(X_{\mathrm{test}})\subset\{1,\dots,K\}$ that is valid in the following sense: $1-\alpha\leq\mathbb{P}(Y_{\mathrm{test}}\in\mathcal{C}(X_{\mathrm{test}}))\leq 1-\alpha+\frac{1}{n+1},$ where $(X_{\mathrm{test}},Y_{\mathrm{test}})$ is a fresh test point from the same distribution, and $\alpha\in[0,1]$ is a user-chosen error rate. In words, the probability that the prediction set contains the correct label is almost exactly $1-\alpha$; we call this property marginal coverage, since the probability is marginal (averaged) over the randomness in the calibration and test points.
```

> [!notation]
> - $\mathcal{C}(x)$ — the prediction set: the set of labels the procedure returns for an input $x$.

## Remarks

- Marginal coverage is weaker than conditional coverage, $\mathbb{P}( Y_{\mathrm{test}} \in \mathcal{C}(X_{\mathrm{test}}) \mid X_{\mathrm{test}} ) \geq 1-\alpha$, which asks that the set cover the label for every input. Section 3.1 of [[angelopoulos2023gentle]] states that conditional coverage is impossible to achieve in the most general case; conformal prediction guarantees only the marginal version.
- The upper bound $1-\alpha + \frac{1}{n+1}$ holds when the scores have a continuous joint distribution (Theorem D.2 of [[angelopoulos2023gentle]]); the source notes that tie-breaking by a vanishing random amount restores it in general.
- Split conformal prediction guarantees a lower bound on this probability ([[Split conformal prediction covers the label with probability at least one minus alpha]]): the coverage is at least $1-\alpha$ for any number $n$ of calibration examples.
- The coverage is a random quantity conditionally on the calibration set: with a fixed calibration set, the coverage on an infinite test set is not exactly $1-\alpha$ but a draw from a Beta distribution ([[The coverage of split conformal prediction, conditionally on the calibration set, is Beta distributed]]).