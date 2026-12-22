---
type: result
summary: "Convolutional networks on MNIST that start with rotation-equivariant layers stay there under full gradient descent on augmented data, settle at a small distance with batches of 25 or 100, and move far away with batches of one."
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

Take convolutional networks for [[MNIST]] whose filters have the shape of a cross, so that quarter turns of the image map admissible filters to admissible filters. Train them for 250 epochs with layers that are held [[Equivariant layers of an admissible architecture|equivariant]] to quarter turns. Then release the constraint and train on images turned by random quarter turns, with learning rate $2.5\cdot10^{-4}$. Measure the distance of the layers from the set $\mathcal{A}_G$ of equivariant layers.

- With full gradient descent the distance is of order $10^{-7}$ after 50 epochs.
- With batches of 100 or 25 the distance rises at first and then settles around $10^{-3}$. It does not go to zero.
- With batches of one example it stays near $0.05$ during the first epoch, and grows to about $1.2$ after ten epochs.

Networks whose filters have a shape that quarter turns do not preserve move farther away in every case, and so do networks whose filters are trained in coordinates that are not orthonormal.

```quote
It should however be noted that although it appears so in the left figure of the top right and bottom left sub-figures, it does not converge to $0$, but rather to around 1e-3. [...] It is important to note that for SGD with batch size of 1, the cross support also drifts from $\mathcal{E}$ quite dramatically, differing from the other cases.
```

> [!notation]
> - $\mathcal{A}_G$ — the set of equivariant layers of the network.
> - $G$ — the group of the four quarter turns of the image.

## Method

Empirical, Section 4. The network has three convolutional layers with $\tanh$, layer normalization and pooling, and one fully connected layer. The loss is the squared loss on one-hot labels. Each configuration was run with 30 networks. The constrained phase used learning rate $5\cdot10^{-4}$ and batches of 100. The second phase lasted ten epochs with batches, and 50 epochs with full gradient descent. The distance is the Euclidean norm of the difference to the nearest equivariant layers. The numbers for batches of one are read off the medians in Figure 4.

## Remarks

- **Why the batch size matters.** Exact training on all transforms keeps the set ([[Gradient flow on the group-averaged loss keeps equivariant layers equivariant]]). A batch with random transforms does not: its gradient has a part across the set. So the noise does not vanish on the set, and what holds the weights near it is the curvature of the loss across it. With batches of one that was not enough in this experiment. The explanation by noise and curvature is this note's reading. The source says that stochastic gradient descent can jump away from the set.
- **Two numbers of the source differ.** The text gives a distance of order $5\cdot10^{-3}$ after 50 batches of size 100. Figure 4 shows less than $2\cdot10^{-3}$ in the whole first epoch. The value $10^{-3}$ after later epochs is in the text and fits the figure.
- The runs start on the set. They do not show that training from random weights approaches it.
- [[Training on sampled relabellings leaves the symmetric weights of the search layer and comes back]] is the same comparison for another symmetry. There the weights return.
- The augmented phase uses a small learning rate, which the source chose to be close to gradient flow.
