---
type: definition
kind: quantity
summary: "The trace of the Fisher information matrix of the weights: the expected squared norm of the gradient of the log model density with respect to the weights."
source: "[[achille2017critical]]"
locator: "Section 3"
review: draft
---

Let $q_\theta(y \mid x)$ be the conditional density that a model with parameters $\theta \in \mathbb{R}^p$ assigns to the label $y$ given the input $x$, and let $F(\theta)$ be its [[Fisher information matrix]] under the input distribution $\mathcal{D}$. The **trace of the Fisher information matrix** of the model is

$$\operatorname{tr} F(\theta) = \mathbb{E}_{x \sim \mathcal{D}} \mathbb{E}_{y \sim q_\theta(\cdot \mid x)} \bigl[ \lVert \nabla_\theta \log q_\theta(y \mid x) \rVert^2 \bigr] .$$

It is a scalar measure of the overall strength of the connections of a network at $\theta$, equal to the trace of the matrix $F(\theta)$.

```quote
Unfortunately, the full FIM is too large to compute. Rather, we use its trace to measure the global or layer-wise connection strength, which we can compute efficiently using (Appendix A):
```

## Remarks

- The source writes the weights as `w`, the Fisher information matrix as `F`, and the input distribution as the empirical distribution `\hat{Q}(x)` over the dataset; this note writes the parameters as $\theta$, the matrix as $F(\theta)$, and the distribution as $\mathcal{D}$, as in [[Fisher information matrix]]. The source also writes the formula of the trace as
  $\operatorname{tr} F(\theta) = \mathbb{E}_{x \sim \mathcal{D}} \mathbb{E}_{y \sim q_\theta(\cdot \mid x)} [\lVert \nabla_\theta \log q_\theta(y \mid x) \rVert^2]$ (Appendix A.2 of the source).
- The source computes the trace by Monte-Carlo sampling of the inputs and of the model's label posterior, and for architectures whose loss landscape is less smooth than a ResNet's it estimates it by injecting noise into the weights (Section 3 and Appendix A.2 of [[achille2017critical]]).
