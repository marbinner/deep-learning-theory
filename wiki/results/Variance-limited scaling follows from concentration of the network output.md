---
type: result
summary: If the trained network's output concentrates and the loss is smooth, the mean loss differs from the loss at the mean output by the size of the fluctuations, so the loss approaches its limit at rate one over the size grown.
rigor: proved
kind: theorem
provenance: published
source: "[[bahri2024explaining]]"
locator: "Theorem 1 and Section 2.1"
assumes: ["[[Concentrated network output with a smooth loss]]"]
uses: ["[[Variance-limited scaling]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

Assume [[Concentrated network output with a smooth loss]]. Then the mean test loss differs from the loss at the mean output by the order of the fluctuations:

$$\mathbb{E}\left[\ell(f_t)\right] - \ell\left(\mathbb{E}\left[f_t\right]\right) = O(\varepsilon).$$

Applied to a network whose output concentrates over draws of a training set of size $n$, with $\varepsilon = O(n^{-1})$, this gives [[Variance-limited scaling]] of the loss: $R(n) - R(\infty) = O(n^{-1})$. Applied to a network of width $m$, whose output concentrates with $\varepsilon = O(m^{-1})$ — the source cites earlier work for this rate — it gives $R(m) - R(\infty) = O(m^{-1})$. The two exponents differ for a model grown in its number of parameters $p$: the source writes the wide-network limit as fluctuations of order one over the square root of the parameter count, so the loss approaches its limit like $p^{-1/2}$ for a deep network and like $p^{-1}$ for a linear model, whose variance is of order $p^{-1}$ (Section 2.1).

## Proof

In the source, by a Taylor expansion of the loss about the mean output. For a finite-degree polynomial loss the expansion terminates and the expectation of each term is of order $\varepsilon$ by the moment assumption. For a loss with a bounded second derivative, the quadratic mean value theorem gives the same bound. For a 2-Hölder loss, the inequality $\left|\ell(f_t) - \ell(\mathbb{E} f_t)\right| \le \text{const} \cdot \left(f_t - \mathbb{E} f_t\right)^2$ gives it directly. The dataset concentration with $\varepsilon = O(n^{-1})$ is proved in the source for polynomial losses under gradient descent and stochastic gradient descent (Appendix C); the width concentration with $\varepsilon = O(m^{-1})$ is cited from earlier work in Section 2.1.2.

## Remarks

- The theorem concerns the mean loss. The source notes that a typical instance of the loss need not concentrate at the same rate: the assumptions imply only that the mean absolute deviation of the loss is $O(\sqrt{\varepsilon})$ unless the mean output is near a minimum of the loss (Appendix B).
- The conditions on the loss are sufficient, not necessary. The source gives examples of non-smooth losses for which the conclusion fails, one with an unbounded loss at late times and one with a diverging gradient (Appendix C.3).
- The rate is the variance of the output, not its standard deviation: the first-order term of the expansion has zero mean, so the leading contribution is the second-order one, which is why the exponent is one and not one half.
