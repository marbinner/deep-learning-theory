---
type: assumption
axis: data
summary: The input of a linear recurrent network is constant over the steps or white noise, the two input processes for which the source computes the limit of the state's squared norm.
source: "[[orvieto2023resurrecting]]"
locator: "Section 3.4, Proposition 3"
review: draft
---

The input sequence $x_1, x_2, \dots$ of a [[Linear recurrent network (definition)|linear recurrent network]] is either constant — the same vector at every step — or white noise: independent across steps with mean zero and a common covariance, so that the inputs at different steps are uncorrelated, $\mathbb{E}[x_\tau x_{\tau'}^\top] = 0$ for $\tau \ne \tau'$. Under either process the source computes the limit of the expected squared norm of the state as the number of steps grows without bound: the white-noise case kills the cross terms directly through the vanishing of $\mathbb{E}[x_\tau x_{\tau'}^\top]$ at different steps, and the constant case keeps the double sum and reduces it through the expectation over the uniform phase, which is non-zero only for equal powers.

```quote
Then, under constant or white-noise input and Glorot input projection, we have that the squared norm of the state $x_{k}$ converges as $k\to\infty$ to the following quantity.
```

## Remarks

- The source verifies the formula numerically for both processes and reports it to be more accurate in the random-input setting (Appendix F.2, Figure 9).
- The condition is on the input process only; the input matrix is drawn by [[Glorot initialization]] in the source's statement of the proposition, which the result that uses this condition names separately.
- A general input process is not covered: the limit of the state's squared norm depends on the cross-covariance of the input, and the source computes it for neither a correlated nor a deterministic non-constant process.