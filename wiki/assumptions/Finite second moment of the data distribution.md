---
type: assumption
summary: A draw from the data distribution has a finite second moment.
axis: data
source: "[[chen2023sampling]]"
locator: "Assumption 2"
review: draft
---

A data point $x$ drawn from the data distribution has a finite second moment: $\mathbb{E}\lVert x \rVert^2 = M_2 < \infty$.

```quote
Assumption 2 (second moment bound) .
We assume that $\mathfrak{m}_{2}^{2}\coloneqq\E_{q}[\lVert\cdot\rVert^{2}]<\infty$. [...] $\mathfrak{m}_{2}^{2}\coloneqq\E_{q}[\lVert\cdot\rVert^{2}]$ is the second moment under the data distribution.
```

> [!notation]
> - $M_2$ — the second moment of the data distribution: the expectation of the squared norm of a draw from it.

## Remarks

- The source writes the second moment as `\mathfrak{m}_2^2`, that is, as the square of a quantity; this note writes $M_2$ for the second moment itself, so that the bound of [[The total variation distance of the diffusion sampler is bounded by its score error]] has $\sqrt{M_2}$, a length, where the source has `\mathfrak{m}_2`.
- The source says this assumption is far weaker than what earlier work needed (Section 1), and that it does not assume log-concavity, a log-Sobolev inequality or dissipativity of the data distribution (Section 3.1).
- A data distribution with bounded support satisfies it, and so does any distribution with a finite variance; it rules out heavy tails with an infinite second moment.