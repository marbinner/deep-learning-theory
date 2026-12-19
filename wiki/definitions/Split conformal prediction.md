---
type: definition
kind: procedure
axis: algorithm
summary: "A procedure that turns any point predictor into a prediction set by calibrating a score on held-out examples, so that the set contains the true label with a chosen probability."
source: "[[angelopoulos2023gentle]]"
locator: "Section 1, Equations (1) and (2)"
review: draft
---

**Split conformal prediction** turns a point predictor into a prediction set with a coverage guarantee. The source gives four steps, the first of which is to identify a heuristic notion of uncertainty in the pre-trained model; the three that follow are the procedure. First, choose a [[Nonconformity score|score function]] $s(x, y)$ that is large when the label $y$ disagrees badly with the input $x$. Second, on $n$ calibration examples $(x_i, y_i)$, $i = 1, \dots, n$, held out from training, take $\hat q$ to be the $\frac{\lceil (n+1)(1-\alpha) \rceil}{n}$ empirical quantile of the calibration scores $s_1, \dots, s_n$, where $\alpha$ is a user-chosen error rate. Third, for a new input $X_{\mathrm{test}}$, return the set of labels whose score does not exceed $\hat q$:

$$\mathcal{C}(X_{\mathrm{test}}) = \{ y : s(X_{\mathrm{test}}, y) \leq \hat q \}.$$

Under i.i.d. data this set contains the true label with probability at least $1-\alpha$, whatever the predictor and whatever the distribution of the data.

```quote
Identify a heuristic notion of uncertainty using the pre-trained model. [...] Define the score function $s(x,y)\in\mathbb{R}$. (Larger scores encode worse agreement between $x$ and $y$.) [...] Compute $\hat{q}$ as the $\frac{\lceil(n+1)(1-\alpha)\rceil}{n}$ quantile of the calibration scores $s_{1}=s(X_{1},Y_{1}),...,s_{n}=s(X_{n},Y_{n})$. [...] Use this quantile to form the prediction sets for new examples: $\mathcal{C}(X_{\rm test})=\left\{y:s(X_{\rm test},y)\leq\hat{q}\right\}.$ [...] As before, these sets satisfy the validity property in (1), for any (possibly uninformative) score function and (possibly unknown) distribution of the data.
```

> [!notation]
> - $s(x, y)$ — the conformal score: a function of an input and a label that is large when the label disagrees badly with the input.
> - $\hat q$ — the calibration threshold: the $\frac{\lceil (n+1)(1-\alpha) \rceil}{n}$ empirical quantile of the scores of the calibration examples.
> - $\alpha$ — the miscoverage level: one minus the coverage the prediction set promises.
> - $\mathcal{C}(x)$ — the prediction set: the set of labels the procedure returns for an input $x$.
> - $X_{\mathrm{test}}$ — the input of the test example. The source writes it `X_{\rm test}`.
> - $Y_{\mathrm{test}}$ — the label of the test example. The source writes it `Y_{\rm test}`.

## Remarks

- The source calls this procedure split conformal prediction, or inductive conformal prediction, and contrasts it with full conformal prediction (Section 6 of [[angelopoulos2023gentle]]), which refits the model for every candidate label and needs no calibration split.
- The source calls the level $\frac{\lceil (n+1)(1-\alpha) \rceil}{n}$ "essentially the $1-\alpha$ quantile, but with a small correction", and the correction is what the coverage guarantee of [[Split conformal prediction covers the label with probability at least one minus alpha]] rests on: the proof of Theorem 1 uses it to make the threshold the $\lceil (n+1)(1-\alpha) \rceil$-th of the $n+1$ scores.
- The score function is free: any function of the input and the label works, and the choice of it changes the size of the prediction set but not its coverage (Section 1.1 of [[angelopoulos2023gentle]] discusses the choice).
- In classification with a softmax predictor $\hat f$, the source's running example takes $s(x, y) = 1 - \hat f(x)_y$, one minus the output of the model on the true class, and the prediction set is the set of classes whose output is at least $1 - \hat q$.
- Under i.i.d. data the prediction set contains the true label $Y_{\mathrm{test}}$ with probability at least $1-\alpha$ ([[Split conformal prediction covers the label with probability at least one minus alpha]]), and this holds for any score function.