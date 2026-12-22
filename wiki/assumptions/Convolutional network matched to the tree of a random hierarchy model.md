---
type: assumption
summary: The learner has one layer for each level of the hierarchy and reads its input in patches that follow the tree, and each layer is a fixed map to random Fourier features followed by a trained matrix.
axis: architecture
source: "[[ren2026provable]]"
locator: "Section 2.2, Eqs. (1) and (2), and Section 4.1.1, Eq. (6)"
models: ["[[Random hierarchy model]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

The learner of a [[Random hierarchy model (definition)|random hierarchy model]] of depth $D$, branching factor $s$ and vocabulary size $v$ has $L = D$ layers, one for each level. Layer $l$ reads a sequence of vectors in $\mathbb{R}^{v}$ and cuts it into patches of $s$ neighbouring vectors that do not overlap: the patches that one feature of the level above generated. The first layer reads the input features as one-hot vectors. Every patch goes through the same two steps.

- A map $\Phi^{(l)}$ that is drawn once and then fixed sends the $s$ vectors of the patch to $M$ pairs of random Fourier features of a Gaussian kernel.
- A trained matrix $W^{(l)}$ maps the features to $\mathbb{R}^{v}$, and the result is divided by the sum of its entries. It is the vector that stands for the patch in the next layer.

The output of layer $D$ is one vector in $\mathbb{R}^{v}$, and its largest entry is the predicted label.

> [!notation]
> - $\Phi^{(l)}$ — the fixed random feature map of layer $l$, applied to one patch.
> - $M$ — the number of random frequencies in the feature map of a layer; the width of the layer is $2M$.

```quote
We assume the branching factor $s$ is known, so that we can design the model architecture to match the tree structure of the RHM by grouping $s$ tokens into a patch. Note that the production rules are still unknown, and since the intermediate nodes are unobservable, learning the production rules is a nontrivial task. As the RHM has an inherent $L$-layer structure and is shift-invariant at the patch level, it is natural to choose our learner model to be an $L$-layer convolutional network.
```

## Remarks

- The learner knows the shape of the tree and not the rules. The source names an unknown tree as a question for later work (Section 5).
- The source counts the levels from the label down, so that its level `L` reads the input. This note counts the layers from the input up. The source also writes the vocabulary size `V` and the depth `L`.
- The source conjectures that any random feature map with a large enough part at high frequencies would do in place of the Fourier features (Section 4.1.1).
