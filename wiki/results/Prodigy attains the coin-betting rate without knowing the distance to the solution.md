---
type: result
summary: For a convex Lipschitz objective, the dual-averaging version of Prodigy reaches, after a suitable step, the coin-betting rate whose dependence on the initial bound is the square root of a logarithm.
rigor: proved
kind: theorem
provenance: published
source: "[[mishchenko2023prodigy]]"
locator: "Theorem 2"
assumes: ["[[Convex Lipschitz objective]]", "[[Prodigy]]", "[[Number of steps at least logarithmic in the distance ratio]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[Learning-rate-free methods]]"]
review: draft
---

Let the objective $\mathcal{L}$ satisfy [[Convex Lipschitz objective]], so that it is convex and its subgradients are bounded by $G$ in norm, and let $\theta^\star$ be a minimizer. Run the dual-averaging version of [[Prodigy]] for $T$ steps, starting from an initial bound $\delta_0$ with $0 < \delta_0 \le D$, and let $\bar\theta_t$ be its returned average at the step $t \le T$ that minimizes $\delta_{t+1} \big/ \sqrt{\sum_{i=0}^{t} \delta_i^2}$. Then

$$\mathcal{L}(\bar\theta_t) - \mathcal{L}(\theta^\star) \le \frac{4GD}{\sqrt{T}} \sqrt{\log_{2+}\!\left( \frac{D}{\delta_0} \right)} ,$$

where $D$ is the [[Distance to the solution|distance to the solution]] and $\log_{2+}(x) = 1 + \log_2 x$.

```quote
Let $f$ be a convex and $G$-Lipschitz function. For Algorithm 2, it holds that:

$$f(\overline{x}_{t})-f_{*}\leq\frac{4GD}{\sqrt{n}}\sqrt{\log_{2+}\Bigl(\frac{D}{d_{0}}\Bigr)},$$

where $t=\arg\min_{k\leq n}\frac{d_{k+1}}{\sqrt{\sum_{i=0}^{k}d_{i}^{2}}}$ and $\log_{2+}(\cdot)=1+\log_{2}(\cdot)$.
```

> [!notation]
> - $T$ — the number of steps taken so far.

## Proof

In the source, Theorem 2 is proved in Appendix A.4 for the dual-averaging algorithm. The step $t$ is the one that Lemma 1 selects: that lemma bounds the smallest ratio $\delta_{t+1} \big/ \sqrt{\sum_{i=0}^{t} \delta_i^2}$ over the steps by a term with the square root of a logarithm, which is where the rate's dependence on the initial bound comes from.

## Remarks

- The bound holds once the number of steps is at least of the order of a logarithm of the ratio of the distance to the initial bound, which is sufficient for the condition of Lemma 1. The source's Theorem 2 does not repeat this condition in its statement, and its proof applies the lemma (Appendix A.4). The step $t$ is chosen after the run from the bounds the method computed (Section 2).
- The proof needs the bound $\delta_{t}$ to stay below $D$ at every step, which it obtains by induction from $\delta_0 \le D$ (Appendix A.4).
- The source writes the number of steps `n` and the initial bound `d_0`; the wiki writes $T$ and $\delta_0$.
- The dependence on the initial bound is the square root of a logarithm, where the earlier D-Adaptation bound had a logarithm; the source states that this matches the dependence of coin-betting methods (Section 4).
- The theorem is about an abstract convex objective. It names no model system and no architecture, and the source's deep learning experiments are outside its assumptions.
