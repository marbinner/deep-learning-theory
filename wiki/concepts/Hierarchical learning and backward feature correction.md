---
type: concept
summary: "Deep networks learn hierarchical targets by fitting higher layers first and then correcting the lower features, which a quadratic DenseNet provably does at growing depth where kernel methods need super-polynomially many samples."
home: "[[Feature learning]]"
prerequisites: ["[[Limitations of the kernel regime]]", "[[Lazy and rich regimes]]"]
frameworks: []
models: ["[[Teacher-student setup]]", "[[Random hierarchy model]]", "[[Multiscale single-index model]]"]
architectures: ["[[Convolutional networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Hierarchical targets can be learned by training a deep network as a whole: higher layers fit the part of the target that lower layers cannot represent, and the lower layers' features are then corrected towards the target's. A quadratic DenseNet provably does this in polynomial time at a depth growing with the input dimension, where every kernel method needs super-polynomially many samples; a WideResNet-34 shows the correction reaching at least eight layers.

**Hierarchical learning** is the programme of learning a complicated target by composing simpler functions, one layer at a time. **Backward feature correction** is the part of the programme that layerwise training lacks: when all the layers are trained together, the higher layers can fit the part of the target that the lower layers cannot represent, and the lower layers then improve instead of staying at their first fit. [[allen2020backward]] analyse a deep network in which both steps happen under a variant of stochastic gradient descent, for a target whose degree grows with its depth. This page states the positive result, the mechanism theorem behind it, and the lower bounds that separate the deep learner from kernel methods and two-layer networks.

## Intuition

A layerwise procedure would learn the lower layers first and freeze them. The difficulty is that a lower layer fitted to the target alone can over-fit to high-complexity components that a higher layer would have fitted better. [[allen2020backward]]'s motivating example is a target with a large low-order part and a smaller high-order part: a two-layer quadratic network fitted to the whole target may use a first-layer feature that already mixes part of the high-order term into the low-order one, because that lowers the training error. If the first layer is then frozen, the mixture cannot be taken apart again, and the error stays of the order of the high-order coefficient.

Training all layers together changes what the lower layer is asked to do. Once a higher layer fits the high-order part, that part is subtracted from the objective, and the lower layer can move towards the feature that the low-order part needs. The source calls this **backward feature correction**. The two steps happen at the same time: the higher layer learns from combinations of the lower layer's features, which is *forward feature learning*, and the lower layer is corrected by the presence of the higher one. The theory makes the correction an induction: once the prefix of the network has reached a small error, the features of every layer in that prefix are close to the features of the target network up to a rotation, and the next layer's coefficient controls how close.

![[Backward feature correction]]

## The smallest model that shows it

In [[allen2020backward]] the target and the learner have the same shape. The target is a quadratic DenseNet whose layers are quadratic functions of a few earlier layers, with readout coefficients that decrease with depth; the decrease is the *information gap*. The learner has the same depth and quadratic activation, with skip links, and its output is a weighted sum of all its layers.

![[Hierarchical target network]]

![[Quadratic DenseNet]]

The source works through the case $L = 3$ and $d = 4$ with the target

$$G^\star(x) = x_1^4 + x_2^4 + \alpha\bigl((x_1^4 + x_3)^2 + (x_2^4 + x_4)^2\bigr), \qquad \alpha = o(1).$$

A quadratic network's first layer has features $x_1^2, x_2^2, x_3^2, x_4^2$ (the second layer also sees the input $x_3, x_4$ directly), and its second layer can fit $x_1^4 + x_2^4$ in many different bases. Some bases sum to the right low-order function but cannot be combined by a quadratic third layer into the high-order part; the second layer therefore has to learn the basis that the third layer can use. Over-parameterization is what makes this possible: instead of two neurons, the second layer has many, and its neurons carry a richer set of quadratic features, so a quadratic function of those features and $x_3, x_4$ can fit the high-order remainder. The second layer may still fit a feature that mixes $x_3^2$ into $x_1^2$, with an error of order $\alpha$. Once the third layer fits the high-order remainder, the remaining error is of order $\alpha^2$, so the second layer can be corrected to that accuracy. [[allen2020backward]] describes the same correction repeating until the error is arbitrarily small.

## Formal statement

The main positive result of [[allen2020backward]] says that the variant of SGD learns every target in the class to any accuracy in polynomial time, with probability at least 0.99.

![[A deep quadratic network learns a hierarchical target in polynomial time]]

The induction rests on a statement about the features rather than about the output: once a prefix of the learner fits the target, every layer in that prefix has features close to the target network's features, up to a unitary transformation.

![[Backward feature correction brings lower-layer features close to the target network's]]

## When training layer by layer is enough

Correction is not needed for every hierarchical target. [[ren2026provable]] states when a deep network can be trained from the input up, one layer after another, and calls this **shallow-to-deep chaining** (Informal Principle 1.2). Three conditions suffice.

1. The output is correlated with the lower levels of the target, so that a lower layer can learn something before the higher ones have learned anything.
2. The signal that a lower layer receives is clean: when it is trained to fit the output, it does not overfit the part that belongs to the higher levels.
3. By fitting the lower part the layer also learns features that the next layer can use.

The principle is informal, and the source presents it as sufficient and not as necessary. The target of this page fails the second condition, as the example above shows: the second layer mixes a part of the high-order term into its features. The paper describes [[allen2020backward]] in these terms, as a case with the first and the third condition only (Section 1.1).

The [[Random hierarchy model]] satisfies all three. There the best prediction of the label from one patch depends only on the symbol that generated the patch, so a layer trained to predict the label from a patch learns to group the patches with the same meaning, and has nothing else to fit.

![[A deep convolutional network trained layer by layer provably learns a random hierarchy model]]

A third case lies between the two. In the [[Multiscale single-index model]] all layers are trained together, and each has a single filter to learn. No layer is corrected after the others are done, and none is finished first: the signal of each level is proportional to the overlaps that the other levels have reached, so [[Online SGD on the correlation loss learns every level of a multiscale single-index target|all levels start to grow together]].

## Evidence and limits

The theory is stated for a quadratic DenseNet trained by a modified stochastic gradient descent, not for a ReLU network trained by vanilla SGD. [[allen2020backward]] reports experiments on convolutional networks that check the mechanism on real data, and one of them measures how deep the correction reaches.

![[Backward feature correction on WideResNet-34 is local and reaches at least eight layers]]

The same target class is hard for the non-hierarchical learners the source analyses: [[allen2020backward]] proves that no Mercer kernel can reach a small error from fewer samples than the number of monomials of degree $2^{L-1}$, and that a two-layer network with at most a super-polynomial number of neurons and polynomial activations of degree at most $2^{L-1}$ over the input's quadratic features, hence degree at most $2^L$ in the input, cannot even represent the target well.

![[No kernel method learns the hierarchical target from fewer samples than its monomials]]

![[A two-layer network with at most a super-polynomial number of neurons cannot represent the hierarchical target]]

What the statements do not say is as important as what they say. The positive theorem assumes the information gap and well-conditioned target weights, and its learner is a re-parameterized DenseNet trained by an algorithm that adds layers in stages; [[allen2020backward]] reports that the layerwise schedule performs almost like training all layers from the start, but the theorem is stated for the schedule. The target is generated by a network of the same class, so the result is a teacher-student statement and not a statement about image data. The lower bounds cover kernels and two-layer networks of bounded degree; the source says that it knows of no other simple algorithm that learns the class in polynomial time. The theorem about features is not a representation theorem: a network with a small error need not have features close to the target's, and the source's Remark 3.2 says that the conclusion is about the networks reached by training.

No figure of this wiki plots the mechanism or the experiments on this page. The source's own figures show the layer features and the accuracy differences; the page reports what they measure in the statement above.

## Relation to other ideas

- **[[Limitations of the kernel regime]]** is the general separation this page instantiates: a target that a network learns efficiently and a kernel method does not. The lower bounds here are stated for the hierarchical target, and they quantify the sample size as the number of monomials of its degree.
- **[[Lazy and rich regimes]]** is the spectrum on which the page sits at the rich end: the learner's features move during training, and the theorem bounds how close they end up to the target's features.
- **[[Staircase property]]** is the closest hierarchical target in which layerwise training is enough. [[allen2020backward]] contrasts the two settings in Section 7: over the Boolean cube the lower-degree monomials are orthogonal to the higher-degree ones, so no backward correction is needed, whereas over the Gaussian inputs of this page the lower layer over-fits to the higher-degree part.
- **[[Neural low-degree filtering]]** is a proposed picture of layerwise learning for general targets: each layer keeps the directions of its input whose squares correlate most with the label. It has no correction of lower layers, and its source names backward feature correction as something to add ([[dandi2026deep]], Section 5).
- **[[Role of depth in feature learning]]** is the open problem this page bears on: what depth adds beyond representation. The positive result and the lower bounds give a case in which a deep network is trained in polynomial time where the shallow learners of the lower bounds are not.
