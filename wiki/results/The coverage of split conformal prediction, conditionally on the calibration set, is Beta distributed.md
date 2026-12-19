---
type: result
summary: "For a fixed calibration set, the coverage of a split conformal prediction set on an infinite test set is a draw from a Beta distribution whose parameters are fixed by the number of calibration examples and the error level."
rigor: proved
kind: theorem
provenance: published
source: "[[angelopoulos2023gentle]]"
locator: "Section 3.2, Equation (16)"
assumes: ["[[Independent training examples]]", "[[Split conformal prediction]]"]
independent-of: [target, architecture, initialization, objective, regime]
uses: ["[[Marginal coverage]]"]
review: draft
---

Let $(x_i, y_i)$, $i = 1, \dots, n$, be [[Independent training examples|i.i.d.]] calibration examples and let $\mathcal{C}$ be the [[Split conformal prediction|split conformal prediction set]] at error rate $\alpha$ built from them. The coverage of $\mathcal{C}$ on an infinite test set, conditionally on the calibration set, is a random quantity with a Beta distribution:

$$\mathbb{P}\left( Y_{\mathrm{test}} \in \mathcal{C}(X_{\mathrm{test}}) \mid \{(x_i, y_i)\}_{i=1}^n \right) \sim \mathrm{Beta}(n+1-\zeta,\ \zeta), \qquad \zeta = \lfloor (n+1)\alpha \rfloor.$$

The parameters are fixed by $n$ and $\alpha$: a second draw of $n$ calibration examples gives the same $\zeta$, and so the same Beta distribution, but the coverage itself is a different number for the two draws, because it depends on where the test score falls among the calibration scores. Averaging over the draw of the calibration set gives the [[Marginal coverage|marginal coverage]] guarantee of [[Split conformal prediction covers the label with probability at least one minus alpha]]. The spread shrinks as $n$ grows: with $n = 1000$ calibration examples the coverage is typically between $0.88$ and $0.92$ at $\alpha = 0.1$.

```quote
The key idea is that the coverage of conformal prediction conditionally on the calibration set is a random quantity. [...] In particular, the distribution of coverage has an analytic form, first introduced by Vladimir Vovk in [14], namely, $\mathbb{P}\left(Y_{\rm test}\in\mathcal{C}\left(X_{\rm test}\right)\big|\>\{(X_{i},Y_{i})\}_{i=1}^{n}\right)\sim\textrm{Beta}\left(n+1-l,l\right),$ (16) where $l=\lfloor(n+1)\alpha\rfloor.$ Notice that the conditional expectation above is the coverage with an infinite validation data set, holding the calibration data fixed. [...] Inspecting Figure 11, we see that choosing $n=1000$ calibration points leads to coverage that is typically between $.88$ and $.92$, hence our rough guideline of choosing about $1000$ calibration points.
```

> [!notation]
> - $\mathrm{Beta}$ — the beta distribution on the interval $(0,1)$, with two positive parameters. The source writes it `\textrm{Beta}`.
> - $\zeta$ — the rank of the threshold from the top: the threshold $\hat q$ is the $\zeta$-th largest calibration score, and $\zeta = \lfloor (n+1)\alpha \rfloor$. The source writes it `l`; this wiki writes it $\zeta$ because the letter $l$ is the index of a layer ([[Notation for data and models]]).
> - $\varepsilon$, $\delta$ — the coverage slack and the failure probability in the remark below.

## Proof

In the source, Section 3.2, which cites Vovk (2012) for a simple proof. The coverage conditionally on the calibration set is the probability that the test score falls below the $\zeta$-th largest calibration score, and by exchangeability the rank of the test score is uniform, which gives the Beta distribution.

## Remarks

- The result says the coverage guarantee of [[Split conformal prediction covers the label with probability at least one minus alpha]] is finite-sample: the coverage is at least $1-\alpha$ for every $n$, and the Beta distribution says how much the coverage of one fixed calibration set differs from $1-\alpha$.
- The source states that coverage is at least $1-\alpha$ on average over the randomness in the calibration set, and that with any one fixed calibration set the coverage on an infinite validation set is some number that is not exactly $1-\alpha$; the Beta distribution is the law of that number.
- The distribution gives the number of calibration examples needed for a coverage slack: to have coverage within $\varepsilon$ of $1-\alpha$ with probability $1-\delta$, the source's Table 1 gives $n = 22$ for $\varepsilon = 0.1$, $n = 102$ for $\varepsilon = 0.05$, and $n = 244390$ for $\varepsilon = 0.001$, at $\alpha = 0.1$ and $\delta = 0.1$.
- The result is about the coverage conditionally on the calibration set, not the conditional coverage $\mathbb{P}( Y_{\mathrm{test}} \in \mathcal{C}(X_{\mathrm{test}}) \mid X_{\mathrm{test}} )$, which conformal prediction does not guarantee.