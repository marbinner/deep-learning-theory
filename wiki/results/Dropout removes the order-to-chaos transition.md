---
type: result
summary: With dropout in every layer the correlation map has no fixed point at unit correlation, so there is no sharp critical point and no diverging correlation depth scale.
rigor: heuristic
provenance: published
source: "[[schoenholz2017deep]]"
locator: "Section 3.1, eqs. (12) and (13)"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]", "[[Bounded activation]]", "[[Dropout in every layer]]", "[[Asymptotic depth]]"]
independent-of: [data, target, objective]
excludes: ["[[Order-to-chaos transition]]"]
quantity: ["[[Correlation depth scale]]"]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a fully connected network have $L$ layers with the [[Gaussian initialization of a fully connected network|Gaussian initialization]] of its weights and biases, let every hidden width be large ([[Wide hidden layers]]), let the activation be bounded ([[bounded activation]]), and let [[Dropout in every layer|dropout]] keep each unit with probability $\rho < 1$, with the masks drawn independently for the two inputs. Then, under the approximation that the squared length of each of the two inputs has reached the fixed point $\bar q^\star$ of the length map with dropout, a correlation of one is not a fixed point of the [[Correlation of two inputs after l layers|correlation map]]: if the correlation of two inputs is one in some layer, it is strictly below one in the next,

$$c^{(l+1)} = 1 - \frac{1-\rho}{\rho\, \bar q^\star}\, \sigma_w^2\, \mathbb{E}_\zeta\bigl[\varphi(\sqrt{\bar q^\star}\zeta)^2\bigr] < 1 ,$$

where $\bar q^\star$ is the fixed point of the length map with dropout. It follows that there is no sharp critical point at any pair of variances, and the source concludes that the [[Correlation depth scale|correlation depth scale]] does not diverge.

```quote
The second term is positive for any $\rho<1$. This implies that if $\bar{c}^{l}_{ab}=1$ for any $l$ then $\bar{c}^{l+1}_{ab}<1$. Thus, $c^{*}=1$ is not a fixed point of eq. 12 for any $\rho<1$. Since eq. 12 is identical in form to eq. 4 it follows that the depth scale for signal propagation with dropout will likewise be given by eq. 9 with the substitutions $q^{*}\to\bar{q}^{*}$ and $c^{*}\to\bar{c}^{*}$ computed using eq. 11 and eq. 12 respectively. Importantly, since there is no longer a sharp critical point with dropout we do not expect a diverging depth scale.
```

> [!notation]
> - $\bar q^\star$ — the fixed point of the length map when the network has dropout.

## Derivation

The source recomputes the two recursions with dropout masks and finds that the variance of one input obeys the recursion without dropout with the weight variance divided by $\rho$ (Appendix 7.3), whereas the covariance of two inputs obeys a recursion of the same form as without dropout (Appendix 7.4). Substituting a correlation of one into that recursion gives the expression above (Appendix 7.5), whose second term is positive whenever $\rho < 1$. The argument is inside the mean-field approximation, and it assumes that the dropout masks of the two inputs are independent.

## Remarks

- The result excludes the transition in the sense that the phenomenon it names does not occur in this setting: there is no critical point and no diverging scale.
- The claim that there is no sharp critical point at any pair of variances rests on the same approximation as the inequality: the source computes the next-layer correlation at a correlation of one with both squared lengths at the fixed variance, which it makes "for simplicity" by way of the short range of the length scale (Section 3.1 and Appendix 7.5, "subject to the approximation"). The conclusion is the source's own: "since there is no longer a sharp critical point with dropout we do not expect a diverging depth scale".
- The source reports that even small amounts of dropout limit the depth to which a network can be trained, and that the correlation depth scale computed with dropout predicts the trainable region (Section 5 and fig. 6).
- The squared length with dropout behaves as it does without dropout with a larger weight variance, so the statement that dropout removes the transition is about the correlation and not about the scale of the activations.
