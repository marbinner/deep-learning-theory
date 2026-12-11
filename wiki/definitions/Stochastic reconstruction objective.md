---
type: definition
kind: object
summary: The objective that trains stochastically masked subcomponents to reproduce the target model's output for sampled masks, with losses that keep as few subcomponents causally important as possible.
axis: objective
source: "[[bushnaq2025spd]]"
locator: "Section 2.3"
review: draft
---

The **stochastic-reconstruction objective** trains the sum of a network's stochastically masked subcomponents to compute the same output as the target model, for masks drawn from the causal importance functions, and adds losses that train as few subcomponents as possible to be causally important. It is the objective of [[Stochastic Parameter Decomposition (definition)|SPD]], and is realised as a weighted sum of a stochastic-reconstruction loss, a layerwise version of it, and an importance-minimality loss.

```quote
Now we need a differentiable loss function(s) in order to be able to train the masked model $f(x|W^{\prime 1}(x,r),\dots,W^{\prime L}(x,r))$ to approximate the target model $f(x|W^{1},\dots,W^{L})$ for all values of $r\in{[0,1]}^{C\times L}$.
```

> [!notation]
> - $D$ — a divergence between the outputs of two models: the quantity the reconstruction loss measures.

## Remarks

- The stochastic-reconstruction loss averages a divergence $D$ between the masked model's output and the target's over a number of sampled masks; the source takes $D$ to be a mean squared error in its toy models.
- The layerwise loss replaces the parameters of a single layer at a time by stochastically masked subcomponents, and the importance-minimality loss penalizes causal importance values above $0$ so that the importance functions do not declare everything important.
- [[braun2025apd]] minimize the [[Mechanistic description length objective]] instead, which is not a condition this wiki states.
