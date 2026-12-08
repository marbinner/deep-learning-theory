---
type: result
summary: For VGG, ResNet and Wide ResNet models on CIFAR-10 and CIFAR-100, a one-bend polygonal chain or a Bezier curve between two independently trained networks keeps the training loss close to its endpoint value.
rigor: empirical
provenance: published
source: "[[garipov2018loss]]"
locator: "Sections 3 and 4, and Table 2"
about: ["[[Mode connectivity]]"]
uses: ["[[Connecting curve between two parameter vectors]]"]
review: draft
---

Let $\mathcal{L}$ be the training objective and let $\theta_1, \theta_2$ be the parameters of two networks trained independently from different random initializations with the same hyper-parameters. In [[garipov2018loss]], a [[connecting curve between two parameter vectors|connecting curve]] $\gamma$ from $\theta_1$ to $\theta_2$ is chosen from a family, either a one-bend polygonal chain with bend $\vartheta$ or a quadratic Bezier curve, by minimizing the average loss

$$\int_0^1 \mathcal{L}(\gamma(s)) \, \mathrm{d}s$$

over $\vartheta$, with the endpoints held fixed.

The paper reports the following.

- For VGG-16, ResNet-158 and Wide ResNet-28-10 on CIFAR-10, VGG-16 and ResNet-164 on CIFAR-100, a network with three convolutional and three fully connected layers on CIFAR-10, a fully connected network on MNIST, and a recurrent network on PTB, such curves are found and the training loss (perplexity for the recurrent network) along them stays close to the loss at the endpoints (Tables 2 and 3).
- The test error along the curves is close to the endpoint test error on most of these models. The largest maximum among the curves in Table 2 is 31.23% for the Bezier curve on VGG-16 with CIFAR-100, against 29.44% and 29.94% at the two endpoints. The polygonal chain on Wide ResNet-28-10 with CIFAR-10 reaches 10.38%, against 4.49% and 4.56% at its two endpoints, while the Bezier curve for that network reaches at most 4.83%. For ResNet-164 on CIFAR-100 the test error lies between 23.98% and 26.12% along the polygonal chain, against 24.41% for the single network.
- A straight line segment between the same endpoints does not stay at low error: the test error reaches 90% in the centre of the segment for VGG-16 on CIFAR-10, and its worst value along the segment is 80% for ResNet-158 and 66% for Wide ResNet-28-10 (Section 4).
- The length of a found curve is between 1.3 and 3.5 times the length of the straight line between the endpoints (Table 2).
- The curves are not unique: two polygonal chains for the same endpoints, trained from different random seeds, have turning points at a Euclidean distance of 29.6 from each other, while the endpoints are 50 apart (Section 4).

## Method

The average loss is minimized by stochastic gradient descent on $\vartheta$: at each iteration a point $s$ is drawn uniformly from $[0,1]$, a gradient step is taken on $\mathcal{L}(\gamma_\vartheta(s))$, and this is an unbiased estimate of the gradient of the average (Section 3.1). The experiments report the minimum, maximum and integral of the loss and error over 121 equally spaced points on each curve, with the trapezoidal rule for the integral (Appendix A.4). The networks are the architectures and data sets of the source's Table 2.

## Remarks

- The result is empirical: the paper reports curves found by its procedure, not a proof that a curve exists for every pair of networks or that the optimization finds the lowest one.
- The source writes the parameter vector as `w`, the number of weights as `|net|`, and the curve as `\phi`; they are $\theta$, $p$ and $\gamma$ here.
- The source calls the curves the paper finds "paths" and the whole observation mode connectivity.
