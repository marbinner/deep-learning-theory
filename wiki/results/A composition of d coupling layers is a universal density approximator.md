---
type: result
summary: A composition of d coupling layers, the i-th splitting off the first i-1 coordinates, is an autoregressive flow and, with flexible enough transformers, represents any density that is positive everywhere.
rigor: proved
kind: theorem
provenance: published
source: "[[papamakarios2021normalizing]]"
locator: "Section 3.1.2, the paragraph beginning Theoretically, it is easy to show"
assumes: ["[[Coupling layer]]", "[[Normalizing flow]]", "[[A density that is positive everywhere with differentiable conditionals]]"]
independent-of: [target, initialization, objective, algorithm, regime]
shows: ["[[Universal density approximation]]"]
review: draft
---

Compose $d$ [[Coupling layer|coupling layers]], the $i$-th of which splits the coordinates at $\kappa = i - 1$, so that each coordinate $i$ is transformed with parameters that depend only on the first $i-1$ coordinates, with strictly increasing transformers and arbitrary conditioners. The composition transforms the $i$-th coordinate by a strictly increasing function of that coordinate and of the coordinates before it, so it is an autoregressive flow. If the transformers are flexible enough to represent the conditional cumulative distribution functions of a density $q$ that is [[A density that is positive everywhere with differentiable conditionals|positive everywhere with differentiable conditional probabilities]], the composition represents $q$ exactly: the class of such [[Normalizing flow|flows]] has the [[Universal density approximation|universal density approximation property]] for this class of densities.

```quote
Theoretically, it is easy to show that a composition of $D$ coupling layers is indeed a universal approximator, as long as the index $d$ of the $i$-th coupling layer is equal to $i-1$. Observe that the $i$-th coupling layer can express any transformation of the form ${\textnormal{z}}^{\prime}_{i}=\tau({\textnormal{z}}_{i};c_{i}({\mathbf{z}}_{<i}))$, hence a composition of $D$ such layers will have transformed each dimension fully autoregressively.
```

## Proof

In the source, by the observation in the quoted passage (Section 3.1.2). At the $i$-th layer the coordinates from $i$ to $d$ are transformed with parameters that depend on the first $i-1$ coordinates, and the coordinates before them are transformed elementwise with constant parameters, so they gain no dependence on another coordinate. After all $d$ layers each coordinate has been transformed by a strictly increasing function of itself and the coordinates before it: that is the form of an autoregressive flow. The conditional cumulative distribution functions of a positive density are strictly increasing and differentiable, so they are admissible transformers, and the construction of the representation theorem for a triangular map then gives the density exactly.

## Remarks

- The source writes the dimension as `D` and the split index of a layer as `d`; this note writes them $d$ and $\kappa$, because $d$ is the input dimension throughout the wiki.
- The cost of the composition is $d$ sequential computations in each direction, one per layer, so the universality of the construction is not a claim that it is efficient. The source says the same and calls it an open problem whether fewer than $O(d)$ coupling layers can be a universal approximator.
- A single coupling layer is not a universal approximator, however flexible its conditioner: it cannot represent every autoregressive transformation, because each coordinate after $\kappa$ is transformed with parameters that depend only on the first $\kappa$ coordinates, whereas an autoregressive transformation lets the parameters of coordinate $i$ depend on every coordinate before $i$. The survey states this and draws the conclusion (Section 3.1.2).