---
type: assumption
summary: "A family of environments is the image of a connected open parameter set under a map whose probabilities are analytic in the parameter."
axis: data
source: "[[kamath2021invariant]]"
locator: "Section 5"
review: draft
---

Let $\Lambda$ be a connected open subset of a Euclidean space and let $\Pi$ map each parameter $\tau \in \Lambda$ to a probability distribution over $\mathcal{X} \times \mathcal{Y}$. The map is analytic when, for every pair of an input and a label in $\mathcal{X} \times \mathcal{Y}$, the probability of that pair under $\Pi(\tau)$ is an analytic function of $\tau$. The family of environments is the set of distributions $\Pi(\tau)$ for $\tau \in \Lambda$.

```quote
Let $\Pi_{(x,y)}(\theta):=\Pr_{(X,Y)\sim\Pi(\theta)}[X=x,Y=y]$
for each $(x,y)\in\mathcal{X}\times\mathcal{Y}$. We say the map $\Pi:\Theta\to\Delta_{\mathcal{X}\times\mathcal{Y}}$ is analytic
if, for each $(x,y)\in\mathcal{X}\times\mathcal{Y}$,
$\Pi_{(x,y)}:\Theta\to[0,1]$ is analytic in $\theta$.
```

> [!notation]
> - $\Lambda$ — the open set of parameters indexing the family of environments.
> - $\tau$ — one parameter in $\Lambda$.
> - $\Pi$ — the map from a parameter to a distribution over inputs and labels.

## Remarks

- The source assumes additionally that $\mathcal{X}$ and $\mathcal{Y}$ are finite in Proposition 8; see [[Finite input and label spaces]].
- The source writes the parameter set as $\Theta$ and a parameter as $\theta$; this note writes $\Lambda$ and $\tau$ because the wiki reserves $\Theta$ for the neural tangent kernel and $\theta$ for trainable parameters.
- Continuity alone is insufficient for the generalization of invariance; the source gives a continuous counterexample in Proposition 7.
