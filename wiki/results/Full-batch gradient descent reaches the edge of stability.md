---
type: result
summary: For full-batch gradient descent on neural network objectives, the sharpness rises to two over the step size and then hovers there while the training loss falls non-monotonically.
rigor: empirical
provenance: published
source: "[[cohen2021gradient]]"
locator: "Sections 3 and 4"
about: ["[[Edge of stability]]"]
review: draft
---

Let $\mathcal{L}(\theta)$ be the training objective, $H=\nabla_\theta^2\mathcal{L}(\theta)$ its Hessian, and $\lambda_{\max}(H)$ the sharpness. Run full-batch gradient descent

$$\theta_{t+1}=\theta_t-\eta\nabla_\theta\mathcal{L}(\theta_t)$$

with a fixed step size $\eta>0$. For the networks and tasks listed under Method, the paper reports the following behaviour.

- So long as the sharpness is below $2/\eta$, it has an overwhelming tendency to increase throughout training, though it can occasionally decrease, especially at the beginning of training. The paper calls this [[progressive sharpening]].
- Once the sharpness reaches $2/\eta$, it hovers at or just above $2/\eta$ for the rest of training.
- For the network in its Figure 5, the training loss decreases monotonically before the sharpness reaches $2/\eta$ and behaves non-monotonically afterwards, while still decreasing over long timescales.
- Step sizes small enough that the sharpness never reaches $2/\eta$ are much slower. For a VGG with batch normalization on CIFAR-10, the paper computes that training to $99\%$ accuracy at any stable step size would require at least $16{,}622$ iterations, while it trains at the edge-of-stability step size in $329$ iterations.
- With Polyak or Nesterov momentum, the sharpness rises to the maximum stable sharpness that the paper derives for the algorithm rather than to $2/\eta$.

## Method

The paper trains fully connected networks with tanh, ReLU, ELU, softplus and hardtanh activations; convolutional networks with max pooling or average pooling; batch-normalized networks; a ResNet and a VGG on CIFAR-10; a transformer on WikiText-2; deep linear networks on Gaussian data; and a one-hidden-layer tanh network on a synthetic regression task. It uses mean squared error and cross-entropy loss. Most experiments train on a $5{,}000$-example subset of CIFAR-10; the standard-architecture experiments use the full CIFAR-10 training set.

Sharpness is computed as the largest eigenvalue of the Hessian of the training loss. The paper also runs gradient flow by numerically integrating the gradient flow ordinary differential equation, which separates progressive sharpening from the instability caused by a finite step size.

## Remarks

- The behaviour is reported for full-batch gradient descent. During stochastic gradient descent the sharpness does not settle at a fixed value in the same way (Section 6).
- With cross-entropy loss the sharpness often drops near the end of training, as the margins of the predictions grow (Appendix A and Appendix C).
- For shallow or wide networks, or easy datasets, the sharpness may rise only a little, and stable step sizes may be reasonable (Appendix A).
- With non-differentiable components such as ReLU, instability sometimes begins when the sharpness is a little below $2/\eta$ (Appendix A).
- The paper does not claim that the sharpness is related to generalization.
