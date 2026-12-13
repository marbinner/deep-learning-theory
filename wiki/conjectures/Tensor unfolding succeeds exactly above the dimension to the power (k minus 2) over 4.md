---
type: conjecture
summary: "For the spiked tensor model of order k, tensor unfolding succeeds exactly when the signal-to-noise ratio exceeds a constant times the dimension to the power (k-2)/4."
status: open
provenance: published
source: "[[montanari2014statistical]]"
locator: "Section 4.2, with Section 3 and Section 3.2"
models: ["[[Tensor PCA]]"]
assumes: ["[[Spiked tensor model]]", "[[Tensor unfolding]]", "[[Dimension tending to infinity]]"]
independent-of: [target, architecture, initialization, objective]
review: draft
---

In the [[Spiked tensor model]] of order $k$, [[Tensor unfolding]] succeeds — its estimate of the vectorized planted tensor has loss tending to zero — if and only if, up to constants,

$$\beta \gtrsim d^{(k-2)/4} ,$$

that is $\beta \gtrsim d^{1/4}$ for tensors of order $3$. The proved threshold of the source is $\beta \gtrsim d^{(\lceil k/2\rceil-1)/2}$, which is larger by a factor $d^{1/4}$ when $k$ is odd, so the conjecture is that the proof loses that factor and no more.

```quote
Tensor unfolding is guaranteed to succeed provided $\beta\gtrsim n^{b}$, with $b=(\lceil k/2\rceil-1)/2$. We conjecture that a necessary and sufficient condition is in fact $\beta\gtrsim n^{(k-2)/4}$ (e.g. $\beta\gtrsim n^{1/4}$ for order $3$ tensors).
```

## Remarks

- The source writes the dimension `n` and the exponent `b`; this note writes $d$ for the dimension and quotes the proved exponent without a letter.
- For even orders and the square unfolding, the conjecture is proved under the symmetric noise of the model, as a statement about the lifted signal $(v^\star)^{\otimes (k/2)}$: [[Square unfolding of a symmetric spiked tensor of even order detects the signal exactly above the dimension to the power (k minus 2) over 4]] gives the threshold with its constant. Odd orders, including the order $3$ of the example, and recovery of $v^\star$ itself remain open.
- The conjecture is stated for the symmetric noise of the model. The source proves the corresponding statement for even $k$ under asymmetric Gaussian noise, with a two-step recursive unfolding: below a constant fraction of $d^{(k-2)/4}$ the estimate is orthogonal to the signal and above it its loss tends to zero (Theorem 5, Section 3.2).
- The source calls the threshold "the tight threshold" of unfolding and says that numerical simulations confirm the conjecture for $k = 3$ (Section 1 and Section 3); a simulation is no proof.
- The conjecture is not a lower bound for every polynomial-time algorithm: it says where unfolding, a particular procedure, stops working. The source writes that the gap between this threshold and the constant threshold of the maximum likelihood estimator is "possibly related to a fundamental limitation of computationally tractable estimators for this problem" (Abstract).
