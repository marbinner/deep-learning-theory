---
type: assumption
summary: "The group DRO model is trained by the online algorithm of the source: stochastic gradient descent on the parameters, interleaved with exponentiated gradient ascent on the group weights, each step sampling a group and a point uniformly."
axis: algorithm
source: "[[sagawa2020distributionally]]"
locator: "Section 5, Algorithm 1"
review: draft
---

The [[Group distributionally robust optimization objective]] is optimized by the online algorithm of [[sagawa2020distributionally]] (its Section 5, Algorithm 1): at every step $t$ a group $g$ is drawn uniformly from $\mathcal{G}$ and a point $(x, y)$ from $P_g$; the group weights $q$ are updated by exponentiated gradient ascent, $q'_g \leftarrow q'_g \exp(\varsigma\, \ell(\theta^{(t-1)}; (x,y)))$ renormalized over the groups, and $\theta$ takes one SGD step of size $\varsigma$ on the loss of the sampled point, weighted by $q_g$. The weights thus track the worst group rather than the model's loss alone, and the algorithm needs no batch over the whole training set.

```quote
Algorithm 1 Online optimization algorithm for group DRO [...] for $t=1,\dots,T$ do $g\sim\text{Uniform}(1,\dots,m)$ // Choose a group $g$ at random $x,y\sim P_{g}$ // Sample $x,y$ from group $g$ $q^{\prime}\leftarrow q^{(t-1)}$; $q^{\prime}_{g}\leftarrow q^{\prime}_{g}\exp({\eta_{q}\ell(\theta^{(t-1)};(x,y))})$ // Update weights for group $g$ $q^{(t)}\leftarrow q^{\prime}/\sum_{g^{\prime}}q^{\prime}_{g^{\prime}}$ // Renormalize $q$ $\theta^{(t)}\leftarrow\theta^{(t-1)}-\eta_{\theta}q_{g}^{(t)}\nabla\ell(\theta^{(t-1)};(x,y))$ // Use $q$ to update $\theta$ end for
```

> [!notation]
> - $\varsigma$ — the step size of the exponentiated gradient ascent on the group weights and of the SGD on the parameters; the source writes them `\eta_q` and `\eta_\theta`, upright `\eta` being the wiki's learning rate.

## Remarks

- The guarantee of [[Group DRO's online algorithm converges at the standard rate in the convex setting]] is stated for this algorithm in the convex setting; the source's experiments are non-convex overparameterized networks, for which no guarantee applies (Section 5).
- The key difference from the batch algorithms of prior group DRO work is that the group weights are updated by gradients rather than by picking the worst group at each iteration, which the source reports as important for stability (Section 5).