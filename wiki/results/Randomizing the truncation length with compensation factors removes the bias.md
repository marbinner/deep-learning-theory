---
type: result
summary: Drawing the truncation points at random and multiplying the carried error by the inverse of the probability of no truncation makes the gradient estimate unbiased for the full loss, for any truncation probabilities.
rigor: proved
kind: theorem
provenance: published
source: "[[tallec2017unbiasing]]"
locator: "Proposition 1"
assumes: ["[[Truncated backpropagation through time]]", "[[Additive per-step objective]]"]
independent-of: [data, target, architecture, initialization, regime]
architectures: ["[[Recurrent networks]]"]
about: ["[[Accuracy of truncated recurrent gradients]]"]
review: draft
---

Let the truncation points of [[Truncated backpropagation through time|truncated backpropagation through time]] be drawn at random, a truncation between step $t$ and $t+1$ occurring with probability $c_t$ given the truncations before it, $c_t \ne 1$, and let the backward recursion carry the error signal at a non-truncated step multiplied by the compensation factor $\frac{1}{1 - c_t}$ instead of $1$. Then the gradient estimate built from this recursion has, averaged over the random truncations, the gradient of the full loss,

$$\mathbb{E}_{X_1, \ldots, X_T}\,[\tilde g] = \frac{\partial \mathcal{L}_T}{\partial \theta},$$

for any choice of the truncation probabilities. The different choices change only the variance of the estimate, not its mean.

```quote
Then, on average over the ARTBP truncations, this is an unbiased gradient estimate of the total loss:

$$\mathbb{E}_{X_{1},\ldots,X_{T}}\left[\,\tilde{g}\,\right]=\frac{\partial\mathcal{L}_{T}}{\partial\theta}.$$ (13)

The core of the proof is as follows: With probability $c_{t}$ (truncation), $\delta\hskip-0.85358pt\tilde{\ell}_{t+1}$ does not contribute to $\delta\hskip-0.85358pt\tilde{\ell}_{t}$. With probability $1-c_{t}$ (no truncation), it contributes with a factor $\frac{1}{1-c_{t}}$. So on average, $\delta\hskip-0.85358pt\tilde{\ell}_{t+1}$ contributes to $\delta\hskip-0.85358pt\tilde{\ell}_{t}$ with a factor $1$, and ARTBP (11) reduces to standard, non-truncated BPTT (8) on average.
```

> [!notation]
> - $c_t$ — the probability that a truncation is drawn between step $t$ and $t+1$, given the truncations before it.
> - $\tilde g$ — the gradient estimate of the truncated recursion with the compensation factors; the source writes it `\tilde{g}`.

## Proof

In the source, Section 8. Backward induction on the error signals: at a non-truncated step the carried term is multiplied by $\frac{1}{1 - c_t}$, so averaging over the truncation at that step restores the untruncated backward recursion exactly, and the induction hypothesis at step $t+1$ gives the unbiasedness of the estimate at every step.

## Remarks

- The source calls the algorithm ARTBP, Anticipated Reweighted Truncated Backpropagation; the estimator is the one this note's statement defines, and the compensation is inside the backpropagation equation at every step, not a global reweighting between subsequences.
- The unbiasedness costs variance: with a constant truncation probability the accumulated compensation factors grow exponentially inside a subsequence, and the source's choice of a polynomial tail for the subsequence lengths keeps the factors growing only polynomially, which stays bounded when the dynamics has geometrically decaying memory (Section 4).
- The unbiasedness is over the random truncation points only; at a fixed parameter the estimator is unbiased, but the estimate is stochastic. On the deterministic influence-balancing task of Section 6.1 the source says the stochastic estimator cannot converge faster than $O(t^{-1/2})$, while a deterministic scheme that converges does so geometrically like $O(\mathrm{e}^{-\lambda t})$; it notes that this difference would disappear, for instance, with noisy targets or a noisy system.
- The statement holds for any truncation probabilities, so it says nothing about which probabilities make the variance small; the source's Section 4 is a heuristic choice of them.
- [[Stochastic gradient descent with bounded relative bias converges at a rate that degrades by one over one minus the bias]] is the price the other route pays: it keeps the truncation deterministic and bounds the bias instead of removing it.
