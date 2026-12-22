---
type: result
summary: "Gradient flow on the loss averaged over a compact group keeps equivariant layers equivariant for all time, and moves them as if equivariance had been built in, if the architecture is compatible with the group."
rigor: proved
kind: theorem
provenance: published
source: "[[nordenfors2025optimization]]"
locator: "Theorem 3.7, part 2, with Lemma 3.9 and Remark 3.8"
assumes: ["[[Compact group acting on every layer with equivariant nonlinearities]]", "[[Admissible layers compatible with the equivariant layers]]", "[[Loss invariant under a group acting on the outputs]]", "[[Augmentation averaged over a compact group]]", "[[Gradient flow (definition)]]", "[[Start with equivariant layers]]"]
independent-of: [target, regime]
uses: ["[[Equivariant layers of an admissible architecture]]"]
architectures: ["[[Equivariant networks]]", "[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Stochastic collapse]]", "[[Data augmentation theory]]", "[[Learned equivariance]]"]
review: draft
---

Let [[Compact group acting on every layer with equivariant nonlinearities|a compact group $G$ act on every layer of a network with equivariant nonlinearities]], and let [[Loss invariant under a group acting on the outputs|the loss be invariant]]. Let [[Admissible layers compatible with the equivariant layers|the projections onto the admissible and onto the equivariant weights commute]]. Train all admissible weights by [[Gradient flow (definition)|gradient flow]] on [[Augmentation averaged over a compact group|the loss averaged over the group]], in orthonormal coordinates of the admissible weights:

$$\dot\theta_t=-\Pi_{\mathcal{A}}\nabla_\theta\mathcal{L}_G(\theta_t).$$

If the [[Start with equivariant layers|start $\theta_0$ is in the set $\mathcal{A}_G$]] of [[Equivariant layers of an admissible architecture|equivariant layers]], then $\theta_t\in\mathcal{A}_G$ for all $t\ge0$. On this set the flow is the gradient flow of the plain loss restricted to equivariant layers.

The same holds for gradient descent on $\mathcal{L}_G$, for all steps. The source does not claim it for stochastic gradient descent.

```quote
If the embedding operators $L$ and $E$ are partially unitary, then $\mathcal{E}$ is an invariant set of the gradient flow of Aug. [...] The extension to SGD is more complicated, and deemed outside the scope of this work.
```

> [!notation]
> - $\dot\theta_t$ — the rate of change of the weights with time.
> - $G$ — the compact group.
> - $g$ — an element of $G$.

## Proof

Section 3.2. The key step is Lemma 3.9. Transforming the example is the same as transforming the weights in the opposite way, so at equivariant weights the gradient of $\mathcal{L}_G$ is the average of $g\cdot\nabla_\theta\mathcal{L}(\theta)$ over the group. This average is $\Pi_G\nabla_\theta\mathcal{L}(\theta)$. Under the compatibility condition $\Pi_{\mathcal{A}}\Pi_G$ is the projection onto the directions of $\mathcal{A}_G$. So the velocity points along $\mathcal{A}_G$, and equals the velocity of a network that is trained with equivariant layers only. For gradient descent the same argument holds because $\mathcal{A}_G$ is an affine space.

## Remarks

- **The average does the work.** At equivariant weights, transforming an example by $g$ transforms its gradient by $g$. The gradient on one transformed example has in general a part across $\mathcal{A}_G$. This part cancels only in the average over the whole group. A batch with one random transformation for each example therefore pushes the weights out of $\mathcal{A}_G$, already at the first step and from a point inside the set. See [[Small batches of augmented data push the layers of a network off the equivariant set]].
- **Whole orbits in a batch are enough.** The theorem holds for every distribution of the examples, so also for the uniform distribution on one batch. If the group is finite and a batch contains all transforms of each of its examples, the step on this batch stays in $\mathcal{A}_G$. This consequence is drawn by this note.
- **It is not an [[Invariant set of stochastic gradient descent|invariant set of stochastic gradient descent]].** That needs the gradient of every example to point along the set.
- **Invariant, not attracting.** The theorem concerns a start inside the set. Whether the set is stable against small errors is the subject of [[Augmented and equivariant training share their equivariant stationary points but not the stable ones]].
- The coordinates matter. If the admissible weights are trained through coordinates that are not orthonormal, the set need not be preserved.
- The same mechanism, with a symmetry of the distribution of the data in place of augmentation, is behind [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]] and [[The relabelling-symmetric weights of the search layer are invariant under gradient flow]].
