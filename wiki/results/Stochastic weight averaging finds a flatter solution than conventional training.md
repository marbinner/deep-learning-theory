---
type: result
summary: On CIFAR-100, the train loss and test error around the stochastic weight average rise more slowly along random directions and along the line to the conventional solution than around the conventional endpoint.
rigor: empirical
provenance: published
source: "[[izmailov2018averaging]]"
locator: "Section 3.4 and Figures 4 and 5"
assumes: ["[[Stochastic weight averaging (definition)]]", "[[Initialization from a conventionally trained model]]", "[[CIFAR-100]]", "[[Cross-entropy loss]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Weight averaging]]"]
review: draft
---

For a preactivation ResNet-164 and a VGG-16 trained on [[CIFAR-100]], the source compares the solution found by [[Stochastic weight averaging (definition)|stochastic weight averaging]] with the endpoint of conventional [[Stochastic gradient descent (definition)|stochastic gradient descent]]. Along ten random directions from each of the two solutions of the ResNet-164, and along the line that joins the two solutions of the ResNet-164 and of the VGG-16, both the [[Cross-entropy loss|training loss]] and the test error rise more slowly around the averaged solution than around the endpoint: the averaged solution lies in a flatter region of the training loss than the endpoint, although the source says that it is not a local optimum of the loss. Its training loss is slightly higher at the solution itself. The source reads the comparison as evidence that the averaged solution lies nearer the centre of a broad region of low loss, in the same basin of attraction as the endpoint.

```quote
Let $w_{\text{SWA}}$ and $w_{\text{SGD}}$ denote the weights of DNNs trained using SWA and conventional SGD, respectively. [...] Further, the shapes of both train loss and test error curves are considerably wider for $w_{\text{SWA}}$ than for $w_{\text{SGD}}$, suggesting that SWA indeed converges to a wider solution: we have to step much further away from $w_{\text{SWA}}$ to increase error by a given amount. We even see the error curve for SGD has an inflection point that is not present for these distances with SWA.
```

## Method

For the preactivation ResNet-164 the source evaluates the network at points along rays from each of the two solutions in ten directions drawn uniformly from the unit sphere, and for the ResNet-164 and the VGG-16 at points on the segment that joins the two solutions; it plots the training loss and the test error against the distance travelled (Section 3.4). The networks are a preactivation ResNet-164 and a VGG-16 on CIFAR-100, trained with the source's schedule, and the loss is the cross-entropy with an $\ell_2$ penalty.

## Remarks

- The comparison measures the rise of the loss and the error along particular directions, not a sharpness of the Hessian, and the source calls the result evidence for a wider solution rather than a measurement of width.
- The source reports that the averaged solution has a slightly higher training loss than the endpoint, so the comparison is not between two minima of the training objective; it calls the averaged point a solution in a general sense, not a local minimum.
- The two networks are the ones in the figure; the statement does not claim that every averaged network is flatter than its endpoint.