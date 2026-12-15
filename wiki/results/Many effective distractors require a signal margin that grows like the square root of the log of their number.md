---
type: result
summary: "In the Gaussian single-head abstraction of long-context retrieval, accuracy decays toward a chance floor as the distractor count grows, unless the signal margin grows like the square root of twice the log of that count."
rigor: proved
kind: theorem
provenance: published
source: "[[ghaffari2026context]]"
locator: "Theorem 1"
assumes: ["[[Independent Gaussian distractor logits in the extreme-value abstraction]]", "[[Softmax attention mass of the decisive item in the extreme-value abstraction]]"]
independent-of: [initialization, objective]
uses: ["[[Scaled dot-product attention]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In the extreme-value attention model of [[ghaffari2026context]] — one decisive item with attention logit $\mathrm{S}_{\star}\leq\gamma$ almost surely, $N$ effective distractors with independent logits $Z_{1},\ldots,Z_{N}$ drawn from $\mathcal{N}(0,\sigma^{2})$, attention at temperature $\tau$, and a $\rho$-faithful decoder — the expected accuracy satisfies

$$A_{N}\leq a_{0}+(1-a_{0})\left[\Phi\left(\tfrac{\gamma+\tau\log\tfrac{1-\rho}{\rho}}{\sigma}\right)\right]^{N}.$$

With $\gamma$, $\tau$, $\rho$, $\sigma$ and $a_{0}$ fixed, $A_{N}$ tends to at most $a_{0}$ as $N\to\infty$. For the bound to permit $A_{N}\geq1-\varepsilon$ with $\varepsilon<1-a_{0}$, it is necessary that

$$\gamma\geq\sigma\sqrt{2\log N}+O(1)$$

as $N\to\infty$: the decisive item's signal margin must grow like the square root of the log of the number of effective distractors.

```quote
#### Theorem 1 (Extreme-value attention poisoning) .

Fix temperature $\tau>0$, threshold $\rho\in(0,1)$, base accuracy $a_{0}\in[0,1]$, and noise scale $\sigma>0$. [...] Then the expected accuracy $A_{N}=\mathbb{P}(\widehat{y}=y^{\star})$ satisfies [...] where $\Phi$ is the standard normal cdf. Consequently, if $\gamma,\tau,\rho,\sigma$ are fixed and $a_{0}$ is fixed, then $\limsup_{N\rightarrow\infty}A_{N}\leq a_{0}$.
```

> [!notation]
> - $A_{N}$ — the expected accuracy at $N$ effective distractors.
> - $a_{0}$ — the base accuracy: the accuracy without the decisive evidence.
> - $\Phi$ — the standard normal cumulative distribution function.
> - $\mathrm{S}_{\star}$ — the attention logit of the decisive item, almost surely at most $\gamma$.
> - $\tau$ — the temperature of the attention softmax.
> - $\gamma$ — the almost-sure upper bound on the decisive item's attention logit, the signal margin.
> - $\rho$ — the attention-mass threshold above which the decoder uses the evidence.
> - $\varepsilon$ — the gap to the accuracy the bound is asked to permit.
> - $\delta$ — the probability with which the decisive item's logit exceeds $\gamma$ in Corollary 1 of the source.
> - $Z_{i}$ — the attention logit of the $i$-th effective distractor, an independent Gaussian.
> - $N$ — the number of effective distractors.
> - $r$ — the tail probability of a distractor logit in the source's proof, $r^{1/N}=\exp(-\kappa/N)$.
> - $\kappa$ — the rate parameter of that tail, fixed by the confidence level of the bound.

## Proof

The source proves it in its proof of Theorem 1: bounding the attention mass by keeping one distractor with logit above $\gamma+\tau\log\frac{1-\rho}{\rho}$ in the denominator, and using the product formula for the maximum of i.i.d. Gaussians, gives the finite-sample margin requirement, and the Gaussian upper-quantile asymptotic $\Phi^{-1}\left(1-\frac{\kappa}{N}+O(N^{-2})\right)=\sqrt{2\log N}+O(1)$ of Equation (30) turns it into the $\sqrt{2\log N}$ margin. In the source's proof, the maximum of the distractor logits is denoted `M_{N}`, the threshold above it is `b`, and `\kappa` is the rate parameter of the distractor logits' tail probability $r$ in Equation (29).

## Remarks

- The bound is on the abstraction, not on a measured model: the source's own diagnostics reject Gaussianity of the attention logits at every context length tested and independence at $N=100$, and it treats the theorem as a diagnostic baseline rather than a calibrated quantitative bound (Appendix D).
- The dependence is on the effective distractor count, not the raw token length: a gate that reduces the candidate set from $N$ to $K$ changes the bound by replacing $N$ with $K$ (Section "Interpretation").
- Corollary 1 of the source allows a random relevant logit: when $\mathrm{S}_{\star}$ exceeds $\gamma$ with probability at most $\delta$, the bound gains the additive term $\delta$.