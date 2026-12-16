---
type: result
summary: On MNIST and CIFAR-10, large-batch minima have larger spectral norms of the Riemannian Hessian on the rescaling quotient manifold and lower test accuracy than small-batch minima.
rigor: empirical
provenance: published
source: "[[rangamani2019scale]]"
locator: "Section 4.2 and Table 4"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Adam]]", "[[Stochastic gradient descent (definition)]]", "[[Trained from different random initializations]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
unreported: [regime]
quantity: ["[[Riemannian flatness on the rescaling quotient manifold]]"]
about: ["[[Flat minima]]", "[[Implicit regularization of SGD]]"]
review: draft
---

On MNIST, a five-hidden-layer fully connected network and a LeNet-type convolutional network are trained with [[Adam]] at batch sizes $256$ and $5000$; on CIFAR-10, AlexNet-type and VGG16-type convolutional networks are trained with [[Stochastic gradient descent (definition)|stochastic gradient descent]] at batch sizes $256$ and $2000$. The training loss is cross-entropy. For every network and dataset, the [[Riemannian flatness on the rescaling quotient manifold]] at the large-batch minimum is larger than at the small-batch minimum, and the large-batch minimum has lower test accuracy: on MNIST the fully connected network reaches $98.6\%$ at batch $256$ against $96.8\%$ at batch $5000$, and LeNet reaches $98.4\%$ against $97.8\%$; on CIFAR-10 AlexNet reaches $73.16\%$ against $71.47\%$ and VGG16 reaches $75.85\%$ against $68.55\%$. Table 4 gives ratios of about $7.7\times 10^5$ and $6.7\times 10^4$ for the fully connected and LeNet networks on MNIST, about $16$ for AlexNet and about $370$ for VGG16.

```quote
Five different repetitions of these experiments were conducted, from different random initializations. [...]
We observe that the estimated spectral norms for the large-batch minima are orders of magnitude larger than those of the small-batch minima for every network and dataset. This also correlates with test accuracy, with the small-batch minima having better generalization abilities.

We see that the difference in the spectral norm is 3-4 orders of magnitude.
```

## Method

The networks are trained to $100\%$ training accuracy with the cross-entropy loss. On MNIST the optimizer is Adam with batch sizes $256$ and $5000$; on CIFAR-10 it is SGD with batch sizes $256$ and $2000$. The learning rate is $0.0001$ for small batches and $0.001$ for large batches, and five repetitions from different random initializations are run. The flatness is the spectral norm of the Riemannian Hessian of the empirical loss on the quotient manifold, computed with the source's Riemannian power method; on CIFAR-10 it is computed on $10{,}000$ training examples because of memory limits. Test accuracy and the spectral norm are reported in Table 4.

## Remarks

- The source reports the same direction of difference for all four networks and datasets, but it does not prove a generalization bound from the quotient flatness.
- The measure is computed on the empirical training loss; the result is a correlation across batch sizes and is not a claim that changing the batch size causes the difference in generalization.
