---
type: result
summary: "Among equivariant weights, training on group-averaged data has the same stationary points as training with equivariant layers; a point that is strictly stable for the first is so for the second, and not the other way round."
rigor: proved
kind: theorem
provenance: published
source: "[[nordenfors2025optimization]]"
locator: "Theorem 3.7, part 1, and Theorem 3.11; the counterexample is in Appendix C"
assumes: ["[[Compact group acting on every layer with equivariant nonlinearities]]", "[[Admissible layers compatible with the equivariant layers]]", "[[Loss invariant under a group acting on the outputs]]", "[[Augmentation averaged over a compact group]]", "[[Gradient flow (definition)]]"]
independent-of: [target, initialization, regime]
uses: ["[[Equivariant layers of an admissible architecture]]"]
architectures: ["[[Equivariant networks]]", "[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Data augmentation theory]]", "[[Stochastic collapse]]"]
review: draft
---

Let [[Compact group acting on every layer with equivariant nonlinearities|a compact group act on every layer of a network with equivariant nonlinearities]], and let [[Loss invariant under a group acting on the outputs|the loss be invariant]] and [[Admissible layers compatible with the equivariant layers|the architecture be compatible with the group]]. Compare three [[Gradient flow (definition)|gradient flows]]: on the plain loss over all admissible weights, on [[Augmentation averaged over a compact group|the loss averaged over the group]] over all admissible weights, and on the plain loss over the [[Equivariant layers of an admissible architecture|equivariant layers]] $\mathcal{A}_G$ only.

1. **Stationary points.** The points of $\mathcal{A}_G$ that are stationary for augmented training are exactly those that are stationary for equivariant training. They include all points of $\mathcal{A}_G$ that are stationary for plain training.
2. **Stability.** Call a stationary point strictly stable for a flow if the second derivative of its loss is positive in every direction that the flow can take. A point of $\mathcal{A}_G$ that is strictly stable for plain training is so for augmented training, and one that is strictly stable for augmented training is so for equivariant training.
3. **The converse fails.** There are points of $\mathcal{A}_G$ that are strictly stable for equivariant training and unstable for augmented training.

```quote
If $A\in\mathcal{E}$ is a strictly stable point for Nom, it is also strictly stable for Aug and Equi. [...] If $A\in\mathcal{E}$ is a strictly stable point for Aug, it is also strictly stable for Equi
```

> [!notation]
> - $G$ — the compact group.

## Proof

Sections 3.2 and 3.3. Part 1 uses that at equivariant weights the gradient of the averaged loss is the projection of the plain gradient onto the weights that the group leaves unchanged. Part 2 uses that the second derivative of the averaged loss has no mixed terms between the directions along $\mathcal{A}_G$ and those at right angles to it. Along the set it equals that of the plain loss, and at right angles it is an average of plain second derivatives over the group. Part 3 is an explicit example with one layer, the activation $\mathrm{e}^z$, the loss $-\hat y y$ and the group of cyclic shifts of the input (Appendix C). There the zero weights are a minimum along $\mathcal{A}_G$ and not across it.

> [!notation]
> - $z$ — the argument of the activation in the example.

## Remarks

- **What it means for training.** A network that is trained on augmented data can leave a point where an equivariant network would stay, by moving to weights that are not equivariant. The two flows agree only on the set $\mathcal{A}_G$ ([[Gradient flow on the group-averaged loss keeps equivariant layers equivariant]]).
- The statement is about points of $\mathcal{A}_G$. It does not say how many stationary points augmented training has elsewhere.
- If the layers are parametrized by orthonormal coordinates, then close to the set and to first order in the distance the part of the weights outside $\mathcal{A}_G$ follows a linear equation. Its matrix is minus the second derivative of the averaged loss across the set, taken at the current point of the set (Proposition 3.13). So for exact augmented training it is curvature that decides whether a small push off the set grows or fades. The last sentence is this note's reading.
- For gradient descent the statement about stability holds if the learning rate is small enough. The source leaves the case with minibatch noise open (Remark 3.12).
