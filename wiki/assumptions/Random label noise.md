---
type: assumption
summary: The label of an example is the label of a fixed Bayes predictor, flipped with a fixed probability that does not depend on the input.
axis: target
source: "[[manoj2023interpolation]]"
locator: "Section 2, Theorem 2.2"
review: draft
---

The labels carry **random label noise**: there is a predictor $h^\star$, a program in the fixed description language, and a noise level $\varepsilon^\star$ with $0 \le \varepsilon^\star < 0.5$, such that the label of an input $x$ is $h^\star(x)$ flipped with probability $\varepsilon^\star$, independently of $x$. The noise level is the Bayes error of the distribution, and the source calls such a distribution well specified: the label noise is independent of the input.

```quote
For a “well specified” distribution, where the label noise is independent of $X$, we obtain a tighter and more precise guarantee:

#### Theorem 2.2 (Random Label Noise) .

For any source distribution $\mathcal{D}$ where $Y|X=\mathsf{h}^{\star}(X)\oplus\mathsf{Ber}(L^{\star})$ for some program $\mathsf{h}^{\star}$ and label noise $L^{\star}$, and any sample size $m$:
```

> [!notation]
> - $h^\star$ — the predictor whose labels are flipped: the Bayes predictor of the distribution.
> - $\varepsilon^\star$ — the noise level, which is the Bayes error.

## Remarks

- The source writes the noise level as `L^*` and the predictor as `h^*`; here the noise level is $\varepsilon^\star$, because $L$ is the depth in this wiki, and the predictor keeps its letter.
- [[Uniform label noise]] is a different condition: it replaces a training label with a label drawn uniformly from the other classes, which in the binary case is the same flip, but it is stated for the training labels of a classification experiment and not for a source distribution with a Bayes predictor.
- The condition is on the target alone: the noise is independent of the input, so it fixes how the labels arise and nothing else.
