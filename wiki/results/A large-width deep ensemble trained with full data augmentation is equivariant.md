---
type: result
summary: An infinite-width deep ensemble trained with data augmentation over a whole finite group is equivariant at every training time on every input, while its individual members are generically not equivariant.
rigor: proved
kind: theorem
provenance: published
source: "[[gerken2024emergent]]"
locator: "Theorem 5.3"
assumes: ["[[Full data augmentation over a finite group]]", "[[Wide hidden layers]]", "[[Squared loss]]", "[[Gradient descent (definition)]]"]
uses: ["[[Ensemble predictor]]", "[[Equivariant network (definition)]]"]
independent-of: [initialization]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
about: ["[[Learned equivariance]]"]
review: draft
---

Let a finite group act on the inputs through a representation $\rho_{\mathrm{in}}$ and on the outputs through a representation $\rho_{\mathrm{out}}$. Let the network be trained on the MSE loss, which the source names as its loss, by gradient descent on a training set that contains, for every example, the whole orbit of its input under the group ([[Full data augmentation over a finite group]]). Consider the deep ensemble of the architecture — the prediction of an [[Ensemble predictor|ensemble predictor]] whose members are networks of this architecture trained from independent initializations, its weights equal — in the limit of [[Wide hidden layers|infinite width]], where the members' distribution is governed by the [[Neural tangent kernel (definition)|neural tangent kernel]]. Then the ensemble prediction at training time $t$ is equivariant: it obeys

$$\bar{f}_t\bigl(\rho_{\mathrm{in}}(g)\,x\bigr) = \rho_{\mathrm{out}}(g)\,\bar{f}_t(x)$$

for every group element $g$ and every input $x$, at every training time $t$, including at initialization and off the data manifold. The architectures covered are those of convolutional, fully-connected, flattening and local aggregation layers. The result holds for any initialization density $p$ from which the members' initial weights are drawn: it holds at initialization and at every training time, whatever $p$ is ([[Gradient descent (definition)|gradient descent]] moves the weights away from it). The equivariance is emergent: the individual members are generically not equivariant, only their average is.

> [!notation]
> - $\rho_{\mathrm{in}}$ — the representation of the group on the input space: $g$ acts on an input by the linear map $\rho_{\mathrm{in}}$.
> - $\rho_{\mathrm{out}}$ — the representation of the group on the output space: $g$ acts on a prediction by the linear map $\rho_{\mathrm{out}}$. The source writes the two representations with subscripts `X` and `Y` on the letter rho; the upright labels keep the symbol name one symbol, and say which space each acts on.
> - $g$ — an element of the finite group.
> - $\bar{f}_t$ — the prediction of the deep ensemble at training time $t$: the expectation of the member predictions over initializations.
> - $M$ — the number of members of the ensemble, as in [[Ensemble predictor]].

```quote
Under the assumptions stated above, the distribution of large-width ensemble members $f_{w}:X\to Y$ is equivariant with respect to the representations $\rho_{\mathrm{in}}$ and $\rho_{\mathrm{out}}$ of the group $G$ if data augmentation is applied. In particular, the ensemble is equivariant, [...] for all $g\in G$. This result holds - 1. at any training time $t$, - 2. for any element of the input space $x\in X$. [...] We stress that this results holds even off the data manifold, i.e., for out-of-distribution data, and in the early stages of training as well as at initialization. [...] the individual members will generically not be equivariant. However, their averaged prediction will be (at least in the large width limit). In this sense, the equivariance is emergent.
```

## Proof

[[gerken2024emergent]], Theorem 5.3 and Appendix B, in three steps. Theorem 5.1 of the source says that the neural tangent kernel and the neural network Gaussian process kernel of the architecture, evaluated on transformed inputs, transform by the representation acting on the kernels' spatial axes; for a multilayer perceptron, which has no spatial axes, the kernels are invariant. Lemma 5.2 says that full data augmentation over a finite group makes the action of every group element on the training set a permutation of its examples, and that this permutation commutes with any matrix-valued analytic function of the kernel Gram matrices and their inverses. Combining the two, the permutation moves from the training-set index of the kernel to the labels, and the closed-form infinite-width expression of the ensemble mean at time $t$ transforms exactly like the transformed labels: it is equivariant. The general architectures are handled in Appendix B through the same two steps with the representation acting on the spatial axes kept explicit.

## Remarks

- The theorem is about the exact ensemble, the expectation over initializations at infinite width. A finite ensemble of $M$ members deviates from it by the bound of Lemma 6.1 of the source, which holds with high probability once $M$ exceeds an explicit function of the closed-form output variance; finite-width corrections to the kernel limit are outside the theorem, and the source states that they are of significant technical difficulty and beyond its scope. The theorem's own conditions are those of the source's Assumptions paragraph (Section 5): a finite group with orthogonal representations on the input and output spaces, data augmentation over the whole group, and architectures of convolutional, fully-connected, flattening and local aggregation layers trained on the MSE loss. The theorem itself adds no condition on the initialization of the weights: the members are sampled from any density $p$ (the source's Equation (1)), and the result holds at initialization and at every training time. On the target the source states no separate condition: in the augmented training set the labels transform under the output representation along with the inputs (the source's Equation (10)), which the assumption note [[Full data augmentation over a finite group]] records.
- The group must be finite and the augmentation must cover the whole group. A continuous group enters only through Lemma 6.2 of the source, which bounds the deviation of an ensemble trained on a finite subgroup by the subgroup's discretization error times a constant independent of the group element; augmentation by random draws from the group instead of the whole orbit is not controlled.
- The statement is about the symmetry of the predictor, not its error: it says nothing about whether the ensemble is accurate, and the paper's comparison of its accuracy with an equivariant architecture is empirical only (Section 7, Table 1).
- The result is one exact way a model can carry a symmetry the architecture does not impose; [[Data augmentation, reduced capacity and convolutions increase learned equivariance in image classifiers]] measures what a single trained network does without ensembling, and finds it substantially less equivariant.