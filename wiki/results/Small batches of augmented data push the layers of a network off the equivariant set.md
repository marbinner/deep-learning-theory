---
type: result
summary: "Convolutional networks on MNIST that start with rotation-equivariant layers stay there for 50 epochs of full gradient descent on augmented data, settle at a small distance with batches of 25 or 100, and move far away with batches of one."
rigor: empirical
provenance: published
source: "[[nordenfors2025optimization]]"
locator: "Section 4, Figure 4"
assumes: ["[[MNIST]]", "[[Compact group acting on every layer with equivariant nonlinearities]]", "[[Admissible layers closed under the group action on the weights]]", "[[Squared loss]]", "[[Stochastic gradient descent (definition)]]", "[[Start with equivariant layers]]"]
uses: ["[[Equivariant layers of an admissible architecture]]"]
supports: ["[[Gradient flow on the group-averaged loss keeps equivariant layers equivariant]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Stochastic collapse]]", "[[Data augmentation theory]]", "[[Learned equivariance]]"]
review: draft
---

Take convolutional networks for [[MNIST]] whose filters have the shape of a cross, so that quarter turns of the image map admissible filters to admissible filters. Train them for 250 epochs with layers that are held [[Equivariant layers of an admissible architecture|equivariant]] to quarter turns. Then release the constraint and train on data augmented with quarter turns, with learning rate $2.5\cdot10^{-4}$. Measure the distance of the layers from the set $\mathcal{A}_G$ of equivariant layers.

- With full gradient descent the distance is of order $10^{-7}$ after 50 epochs.
- With batches of 100 or 25 the distance rises at first and then settles at a small value, which the source gives as around $10^{-3}$. It does not go to zero.
- With batches of one example it stays near $0.05$ during the first epoch, and grows to about $1.2$ after ten epochs.

Networks whose filters have a shape that quarter turns do not preserve move farther away in every case, and so do networks whose filters are trained in coordinates that are not orthonormal.

```quote
It should however be noted that although it appears so in the left figure of the top right and bottom left sub-figures, it does not converge to $0$, but rather to around 1e-3. [...] It is important to note that for SGD with batch size of 1, the cross support also drifts from $\mathcal{E}$ quite dramatically, differing from the other cases.
```

> [!notation]
> - $\mathcal{A}_G$ — the set of equivariant layers of the network.
> - $G$ — the group of the four quarter turns of the image.

## Method

Empirical, Section 4. The network has three convolutional layers with $\tanh$, layer normalization and pooling, and one fully connected layer. The loss is the squared loss on one-hot labels. Each configuration was run with 30 networks. The constrained phase used learning rate $5\cdot10^{-4}$ and batches of 100. The second phase lasted ten epochs with batches, and 50 epochs with full gradient descent. The distance is the Euclidean norm of the difference to the nearest equivariant layers. The numbers for batches of one are read off the medians in Figure 4. The source does not say how the turns were drawn: in general it describes augmentation as sampling from the group (Remark 2.4), and it does not report whether the full-gradient runs averaged over all four turns.

## Remarks

- **Why the batch size matters.** Exact training on all transforms keeps the set ([[Gradient flow on the group-averaged loss keeps equivariant layers equivariant]]). A batch with random transforms does not: its gradient has a part across the set. So the noise does not vanish on the set, and what holds the weights near it is the curvature of the loss across it. With batches of one that was not enough in this experiment. The explanation by noise and curvature is this note's reading. The source says that stochastic gradient descent can jump away from the set.
- **Numbers in the text and in the figure.** The text gives a distance of order $5\cdot10^{-3}$ after 50 batches of size 100. Figure 4 shows less than $2\cdot10^{-3}$ in the whole first epoch. For later epochs the text says around $10^{-3}$ for both batch sizes. The medians in the figure are about $1.4\cdot10^{-3}$ for batches of 100 and $3\cdot10^{-3}$ to $4\cdot10^{-3}$ for batches of 25, so the smaller batch does end up farther away.
- **Preserved is not attracting.** In a second experiment the source trains fully connected networks for four groups, quarter turns among them, from a random start in the equivariant layers, with gradients summed over the whole training set (Appendix E.2, Figure 7). It writes that the set "is not stable under the augmented flow in any of the experiments": the distance grows, though much less than in training without augmentation. Exact dynamics would stay on the set, so what grows must have entered as a small error, by rounding or because not all transforms were averaged at every step. This conclusion is of this note, and the source does not name the cause.
- The runs start on the set. They do not show that training from random weights approaches it.
- [[Training on sampled relabellings leaves the symmetric weights of the search layer and comes back]] is the same comparison for another symmetry. There the weights return.
- The augmented phase uses a small learning rate, which the source chose to be close to gradient flow.
