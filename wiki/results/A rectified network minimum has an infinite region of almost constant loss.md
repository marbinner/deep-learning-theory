---
type: result
summary: Around any minimum of a one-hidden-layer rectified network whose two weight matrices are not zero, the largest connected set of parameters on which the loss is within any fixed tolerance of its value has infinite volume.
rigor: proved
kind: theorem
provenance: published
source: "[[dinh2017sharp]]"
locator: "Theorem 2"
assumes: ["[[Bias-free fully connected ReLU network]]", "[[The training loss is continuous in the parameters]]"]
independent-of: [data, target, initialization, algorithm, regime]
about: ["[[Flat minima]]", "[[Flatness after removing symmetries]]"]
review: draft
---

Let $f$ be a [[Bias-free fully connected ReLU network]] with one hidden layer and a linear output layer, $f(x;\theta) = \varphi(\theta_1 x)\,\theta_2$, and let $\theta$ be a local minimum of the training objective with $\theta_1 \neq 0$ and $\theta_2 \neq 0$. For every tolerance $\tau > 0$, the largest connected set of parameters that contains $\theta$ and on which the loss stays below $\mathcal{L}(\theta) + \tau$ has infinite volume.

> [!notation]
> - $\tau$ — the tolerance within which the loss is allowed to rise around the minimum.
> - $n_1$, $n_2$ — the numbers of entries of the first and second weight matrices.
> - $s$ — the factor by which the first layer's weights are multiplied and the second layer's divided.

```quote
Theorem 2. For a one-hidden layer rectified neural network of the form $$y=\phi_{rect}(x\cdot\theta_{1})\cdot\theta_{2},$$ and a minimum $\theta=(\theta_{1},\theta_{2})$, such that $\theta_{1}\neq 0$ and $\theta_{2}\neq 0$, $\forall\epsilon>0$ $C(L,\theta,\epsilon)$ has an infinite volume.
```

## Proof

In the source. The rescaling $(\theta_1, \theta_2) \mapsto (s\theta_1, s^{-1}\theta_2)$ leaves the function, and so the loss, unchanged. A ball around $\theta$ on which the loss stays within the tolerance is carried by the rescaling to a set of volume multiplied by $s^{n_1 - n_2}$, where $n_1$ and $n_2$ are the numbers of entries of $\theta_1$ and $\theta_2$; choosing $s$ large or small makes that volume arbitrarily large. When the two numbers are equal the images of the ball under a sequence of rescalings are disjoint and each has the same positive volume, so their union has infinite volume. The union is connected and stays within the tolerance.

## Remarks

- The proof uses that the loss is continuous in the parameters, so that a ball around the minimum stays within the tolerance; the source says so in the proof, and the theorem is stated without it.
- The result concerns the volume of the region, not its shape: the region extends along the rescaling orbit, which is the symmetry orbit of [[Rescaling symmetry|rescaling]], and its volume is infinite; the proof builds it as a union of images of a ball under the rescalings, so the note reads that its extent inside any bounded box may be small, though the source does not say this.
- On [[Flatness after removing symmetries]]: the theorem proves that for a minimum of a one-hidden-layer rectified network the region in which the loss stays within any fixed tolerance $\tau$ of its value has infinite volume for every $\tau$; the source draws from this that all minima are equally flat under the measure, so it cannot gauge the generalization property of a minimum. The region is the union of the images of a ball around the minimum under the rescalings $(\theta_1, \theta_2) \mapsto (s\theta_1, s^{-1}\theta_2)$, which leave the function unchanged — this reading of the proof is the note's, as in the Proof section above.
- [[dinh2017sharp]] draws the consequence that every minimum of a rectified network is equally flat under this measure, so the measure cannot rank minima by how well they generalize.
