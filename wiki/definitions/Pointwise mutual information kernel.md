---
type: definition
kind: quantity
aliases: [PMI kernel]
summary: The kernel whose entry on two observations is the pointwise mutual information of their co-occurrence, the similarity that a contrastive learner trained on co-occurrence is minimized by representing.
source: "[[huh2024platonic]]"
locator: "Section 4.2, Equations 3 to 5"
uses: ["[[Mutual information]]"]
review: draft
---

Let $u$ and $v$ be two observations and let $P_{\mathrm{coor}}$ be their **co-occurrence probability**, defined by the source as proportional to the summed probability that the two observations occur within a window of length $T_{\mathrm{window}}$:

$$P_{\mathrm{coor}}(u, v) \propto \sum_{(t, t'):\, |t - t'| \le T_{\mathrm{window}}} \mathbb{P}(X_t = u, X_{t'} = v) .$$

The **pointwise mutual information kernel** of the co-occurrence distribution is

$$K_{\mathrm{PMI}}(u, v) = \log \frac{P_{\mathrm{coor}}(u \mid v)}{P_{\mathrm{coor}}(u)} ,$$

the logarithm of the ratio of the conditional to the marginal co-occurrence probability. It is symmetric in $u$ and $v$.

```quote
Consider positive pairs as two observations nearby in time (sampled from $${P}_{\mathsf{coor}}$$) and negative pairs as observations drawn from any point in time (sampled independently from the marginal). [...] the dot-product kernel approximates the log odds ratio up to some offset: [...] $$=\log\frac{{P}_{\mathsf{coor}}(x_{a}\mathrel{|}x_{b})}{{P}_{\mathsf{coor}}(x_{a})}+c_{X}(x_{a})$$ $$=K_{\mathsf{PMI}}(x_{a},x_{b})+c_{X}(x_{a}),$$ where $K_{\mathsf{PMI}}$ is the pointwise mutual information (PMI) kernel, and $c_{X}(x_{a})$ is constant in $x_{b}$.
```

> [!notation]
> - $u$, $v$ — two observations: the two entries of a pair, as the source writes `x_{a}` and `x_{b}`.
> - $P_{\mathrm{coor}}$ — the co-occurrence probability of two observations, proportional to the summed probability that the two occur within a window of length $T_{\mathrm{window}}$.
> - $T_{\mathrm{window}}$ — the length of the window in which two observations count as co-occurring; the source writes it as `T_{\mathsf{window}}`, distinct from its `T`, the number of discrete events in its world model.
> - $K_{\mathrm{PMI}}$ — the pointwise mutual information kernel of the co-occurrence distribution.
> - $c_{X}$ — a function of the first observation only, the offset of the approximation; the source writes it as `c_{X}(x_{a})`, a function of the observation `x_{a}`.

## Remarks

- The source defines the co-occurrence probability as proportional to the sum over pairs of positions $(t, t')$ with $|t - t'| \le T_{\mathrm{window}}$ of the joint probability of the two observations at those positions (Section 4.2); it writes the proportionality, not an equality, and does not fix the constant of proportionality.
- The source derives this kernel as what a contrastive learner is minimized by: for the binary noise-contrastive-estimation loss and the [[InfoNCE loss]], the score that separates positive from negative pairs optimally is the log odds ratio, which equals $K_{\mathrm{PMI}}$ plus a function of the first argument (Section 4.2 and Appendix F.1).
- A kernel that equals $K_{\mathrm{PMI}}$ plus a constant is representable as the inner products of features when it is positive semi-definite, which holds under a smoothness condition on the co-occurrence distribution (Proposition F.1 of the source).
- The pointwise mutual information kernel differs from the [[Mutual information]] of two random variables: it is a function of two observations, one entry of a kernel, not a single number about a distribution. The source's derivation uses the conditional probability implied by co-occurrence, and the wiki's definition of mutual information is the expectation of this quantity over the joint distribution.