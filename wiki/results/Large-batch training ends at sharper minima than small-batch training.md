---
type: result
summary: On CIFAR-10 and CIFAR-100, large-batch training ends at convolutional-network minima that are sharper in a neighbourhood measure and generalize worse than the minima that small-batch training reaches.
rigor: empirical
provenance: published
source: "[[keskar2016large]]"
locator: "Section 2.1, the main observation; Section 2.2.2 and Tables 2, 3 and 4"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[Cross-entropy loss]]", "[[Adam]]"]
unreported: [initialization, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Flat minima]]"]
review: draft
---

On the four convolutional networks of the source — an AlexNet-style network with two convolution stacks followed by dense layers of 384 and 192 units, and a VGG-style network with thirteen convolution layers, each on [[CIFAR-10]] and on [[CIFAR-100]] — trained with [[Adam]] on the [[Cross-entropy loss|mean cross-entropy loss]] until the loss stopped improving, the runs with a large batch (a tenth of the training set) reach a training accuracy close to that of the runs with a small batch (256 examples) and a lower test accuracy on every configuration. The test accuracy falls from $80.04\%$ to $77.26\%$ and from $89.24\%$ to $87.26\%$ on CIFAR-10, and from $49.58\%$ to $46.45\%$ and from $63.08\%$ to $57.81\%$ on CIFAR-100. The large-batch solutions are also sharper: their [[Neighborhood loss sharpness (definition)|neighbourhood loss sharpness]] is one to two orders of magnitude larger than that of the small-batch solutions, both in the full parameter space and in a random subspace of dimension 100. The paper presents this as numerical evidence for the view that the generalization gap of large-batch training is due to its convergence to sharp minima.

```quote
The main observation of this paper is as follows: The lack of generalization ability is due to the fact that large-batch methods tend to converge to sharp minimizers of the training function. These minimizers are characterized by a significant number of large positive eigenvalues in $\nabla^{2}f(x)$, and tend to generalize less well. In contrast, small-batch methods converge to flat minimizers characterized by having numerous small eigenvalues of $\nabla^{2}f(x)$. We have observed that the loss function landscape of deep neural networks is such that large-batch methods are attracted to regions with sharp minimizers and that, unlike small-batch methods, are unable to escape basins of attraction of these minimizers.
```

## Method

The four configurations are an AlexNet-style convolutional network with two convolution stacks followed by dense layers of 384 and 192 units, and a VGG-style convolutional network with thirteen convolution layers, each on CIFAR-10 and on CIFAR-100. The large-batch size is $10\%$ of the training set and the small-batch size is $256$; both use Adam, the networks are trained without a budget until the loss stops improving, and every run is repeated from five random starting points, with the mean and standard deviation reported. Sharpness is the neighbourhood loss sharpness of the source, maximized inexactly by ten iterations of L-BFGS-B over a box whose half-width along each coordinate scales with the magnitude of the corresponding coordinate of the solution, with $\varepsilon = 10^{-3}$ and $\varepsilon = 5 \cdot 10^{-4}$. The source also runs two fully connected networks, on MNIST and TIMIT; this statement is about the four convolutional networks, and the source reports the same pattern for the other two.

## Remarks

- The evidence is a comparison of final solutions across batch sizes on these networks; the source does not prove that large-batch methods converge to sharp minima, and it lists that as an open question (Section 4).
- The source reports that its sharp minimizers do not rise steeply in every direction: the loss rises steeply only along a small subspace, about $5\%$ of the whole space, and is relatively flat in most other directions (Section 2.2.2).
- The sharpness measure is a neighbourhood maximum of the training loss, not the largest eigenvalue of the Hessian; the source says that, for a small enough neighbourhood and with the identity in place of the random projection, the measure relates to the largest eigenvalue.
- The paper's reading of the result, that noise in the gradient pushes the iterates out of the basin of a sharp minimum, is stated as what the experiments appear to show (Section 3); the paper explores it with a warm-starting experiment, which is consistent with the reading but does not isolate the noise.
- [[dinh2017sharp]] object that the sharpness of a minimum can be changed without changing the function the network computes, by a rescaling of its weights, so a comparison of sharpness across two solutions is not by itself a comparison of the functions they compute.
