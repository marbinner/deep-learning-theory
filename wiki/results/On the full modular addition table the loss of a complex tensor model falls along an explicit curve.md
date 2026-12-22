---
type: result
summary: Trained on the full table of modular addition from a vanishing initialization, a complex tensor model learns the Fourier components one by one, and for a large modulus its loss follows an explicit curve in an explicit time.
rigor: proved
kind: theorem
provenance: published
source: "[[yarotsky2026vanishing]]"
locator: "Theorem 3, with Theorem 2, Corollary 1 and Eq. (12)"
assumes: ["[[Canonical polyadic tensor model]]", "[[The complete modular addition table as a complex tensor]]", "[[Gaussian tensor factors at a vanishing scale]]", "[[The initialization vanishes before a tensor model grows in proportion to its target]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
uses: ["[[Gradient flow on a diagonal tensor learns one component at a time in an order that the initialization draws]]"]
about: ["[[Saddle-to-saddle dynamics]]"]
models: ["[[Modular arithmetic tasks]]"]
review: draft
---

Train a [[Canonical polyadic tensor model|canonical polyadic tensor model]] of order three with $m$ complex terms by [[Gradient flow (definition)|gradient flow]] on the summed squared error over the [[The complete modular addition table as a complex tensor|complete table of addition modulo]] $N$, from [[Gaussian tensor factors at a vanishing scale|Gaussian factors at a scale]] $\alpha$. Two limits are [[The initialization vanishes before a tensor model grows in proportion to its target|taken one after the other]]: first $\alpha \to 0$, and then $N \to \infty$ with $m/N \to \gamma$.

For fixed $N$ and $m$ the model learns one Fourier component at a time, and each lowers the loss by the fraction $1/N$ of its initial value. In the limit of large $N$ these steps merge into a curve. For $s > 0$ let

$$t(s) = \frac{\sqrt 3}{\alpha \sqrt N} \Bigl[ \log N + \tfrac12 \log\log N + \log c - \log s \Bigr]^{-1/2} , \qquad c = \frac{5 \sqrt{21 \pi}}{27} ,$$

$$\rho_\gamma(s) = \frac{(\gamma - 1)\, \mathrm{e}^{-(\gamma-1)s}}{\gamma - \mathrm{e}^{-(\gamma-1)s}} \quad (\gamma \ne 1), \qquad \rho_1(s) = \frac{1}{1+s} .$$

Then the loss at the training time $t(s)$, divided by its value for the zero output, converges to $\rho_\gamma(s)$ in probability, uniformly over $s$ in every compact subset of $(0, \infty)$.

To leading order every $s$ belongs to the same training time $\sqrt 3 / (\alpha \sqrt{N \log N})$. The times of two fixed values of $s$ differ by a fraction of order $1/\log N$ of it, so the fall of the loss becomes sharp as $N$ grows.

```quote
Then, uniformly for $s$ in compact subsets of $(0,\infty)$, [...] Consequently, for every compact $K\subset(0,\infty)$ and every $\varepsilon>0$, [...] where $\ell_{\alpha}$ is the Random Edge loss curve from Proposition 1. [...] Thus, the loss transition becomes increasingly sharp relative to the characteristic learning time: its duration is smaller by a factor of order $1/\log p$.
```

> [!notation]
> - $\alpha$ — the scale of the initialization.
> - $s$ — the progress of training: in the limit, the mean number of clocks of one term that have run out.
> - $c$ — a numerical constant, about $1.50$.
> - $\rho_\gamma$ — the limiting curve of the loss divided by its value at zero output, for the ratio $\gamma$ of terms to components.

## Proof

In the source, Appendix A5. All components have the same size, so the clocks of all pairs are independent with one distribution, and their order is uniformly random. The number of pairs that a greedy matching with a random order has accepted has a known limit, which gives $\rho_\gamma$. The formula for $t(s)$ comes from the lower tail of the distribution of a clock.

## Remarks

- The table is complete, so there is no test set. The source says that the result is about the training loss and neither about generalization nor about grokking (Section 4).
- With $\gamma < 1$ the curve levels off at $1 - \gamma$: the terms run out before the components do.
- The order in which the frequencies are learned is random here, because the one-hot encoding gives them equal sizes.
- With real weights the source has a conjecture and one run in place of a theorem (Section 6).
- The source writes the ratio as `\alpha`, the scale of the initialization as `\sigma` and the curve as `\ell_\alpha`.
