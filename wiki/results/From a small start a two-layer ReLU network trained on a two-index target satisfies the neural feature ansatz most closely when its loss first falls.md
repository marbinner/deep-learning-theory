---
type: result
summary: "Trained by gradient descent from small weights on the product of two input coordinates, a two-layer ReLU network has a first-layer Gram matrix that correlates at 0.93 with its average gradient outer product, then less."
rigor: empirical
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
experiment: neural-feature-ansatz-two-layer
assumes: ["[[Gaussian inputs with an isotropic covariance]]", "[[Multi-index model (definition)]]", "[[Bias-free fully connected ReLU network]]", "[[Small initialization of the weights]]", "[[Squared loss]]", "[[Gradient descent (definition)]]"]
supports: ["[[Neural feature ansatz]]"]
uses: ["[[Neural feature matrix]]", "[[Average gradient outer product (definition)]]"]
about: ["[[Average gradient outer product]]", "[[Feature learning in deep non-linear networks]]"]
review: draft
---

Take $n = 200$ inputs in dimension $d = 10$ drawn from [[Gaussian inputs with an isotropic covariance|isotropic Gaussian inputs]], labelled by $x_1 x_2$, a [[Multi-index model (definition)|target that depends on two directions]]. Fit them with a [[Bias-free fully connected ReLU network|two-layer ReLU network without biases]], $f(x) = \sum_{j=1}^{m} a_j \max(w_j^\top x, 0)$, of width $m = 32$. Train it by full-batch [[Gradient descent (definition)|gradient descent]] on the [[Squared loss|squared loss]] from [[Small initialization of the weights|small weights]]: independent normal entries of variance $s^2/d$ in the first layer and $s^2/m$ in the second, with $s = 0.1$.

The [[Neural feature matrix|neural feature matrix]] $N^{(1)} = W^\top W$ of the first layer and the [[Average gradient outer product (definition)|average gradient outer product]] $G$ of the network are then strongly correlated, as the [[Neural feature ansatz|neural feature ansatz]] says. The Pearson correlation of their entries, averaged over four starts, is $0.93$ at the first step at which the training loss is below $1\%$ of its starting value. The correlation then falls, to $0.87$ after $6000$ steps, by when the loss is about a thousandth of its start. With the starting weights subtracted from the first layer, as the source of the ansatz does, it is $0.86$ at the end. The untrained network gives $0.52$.

> [!notation]
> - $a_j$ — the weight of the second layer on hidden unit $j$.
> - $s$ — the scale of the starting weights: the first layer has variance $s^2/d$ and the second $s^2/m$.

## Method

The experiment is `neural-feature-ansatz-two-layer`. Its findings are bounds on the numbers above: at least $0.9$ when the loss first falls, a fall of at least $0.03$ from then to the end, at least $0.8$ at the end with the starting weights subtracted, and at least $0.4$ for the untrained network.

- **Data.** The $200$ inputs have independent standard normal coordinates, drawn once (seed $1$), and each label is the product of the first two.
- **Training.** Four starts (seeds $101$ to $104$) are trained by full-batch gradient descent on half the mean squared error, with learning rate $0.2$, for $6000$ steps.
- **The two matrices.** $W$ is the $m \times d$ matrix whose rows are the $w_j$. $G$ is the mean over the training inputs of $\nabla f(x) \nabla f(x)^\top$, with the gradient taken with respect to the input.
- **The measure.** The correlation is the Pearson correlation of the $100$ entries of $N^{(1)}$ with the $100$ entries of $G$, the measure of the source of the ansatz ([[radhakrishnan2022mechanism]], Section 2). It is taken on the untrained network, at the first step at which the training loss is below $1\%$ of its starting value, and after the last step. At the end it is taken again with the starting weights subtracted from $W$ before the Gram matrix is formed.

Each number is the mean over the four starts. The experiment also trains the same four starts with $s = 1$: that is [[From a unit-scale start a two-layer ReLU network fits a two-index target without satisfying the neural feature ansatz]].

## Remarks

- The alignment is largest when the network has just learned the target, and it decreases as gradient descent continues towards interpolating the finite sample. The ansatz speaks of a trained network without saying at which point of training. In this small network the two matrices are closest to proportional at one moment and drift apart afterwards, so the answer depends on when training is stopped.
- The measure is not small for a network that has learned nothing. Two Gram matrices that are both near a multiple of the identity correlate through their diagonals, and the untrained network already gives $0.52$. A correlation is evidence for the ansatz only by how far it exceeds that baseline.
- The source reports a median above $0.85$ on 121 tabular tasks, for deep networks with the first layer started near zero and trained by minibatch gradient descent ([[radhakrishnan2022mechanism]], Fig. 2A). This experiment is much smaller: two layers, one synthetic target, full-batch gradient descent.
