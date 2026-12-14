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
- Once the sharpness reaches $2/\eta$, it ceases to increase further and hovers right at or just above $2/\eta$ for the rest of training. The precise meaning of "just above" varies: for mean squared error the sharpness hovers a minuscule amount above $2/\eta$, while for cross-entropy loss the gap is small yet non-minuscule.
- Once the sharpness reaches $2/\eta$, the training loss behaves non-monotonically yet consistently decreases over long timescales also for the batch-normalized networks of its Appendix K and the standard architectures of its Appendix M.
- The training loss decreases monotonically before the sharpness reaches $2/\eta$ and behaves non-monotonically afterwards, while still decreasing over long timescales; the paper reports this pattern for the network of its Figure 5, for the tanh networks of its Appendix J (Figure 29) and for the Transformer of its Appendix L (Figure 82).
- Step sizes small enough that the sharpness never reaches $2/\eta$ are much slower. For a VGG with batch normalization on CIFAR-10, the paper computes that training to $99\%$ accuracy at any stable step size would require at least $16{,}622$ iterations, while it trains at the edge-of-stability step size of $\eta=0.16$ in $329$ iterations.
- With Polyak or Nesterov momentum, the sharpness rises to the maximum stable sharpness that the paper derives for the algorithm rather than to $2/\eta$, and then plateaus there.

```quote
When training neural networks, it seems to be a general rule that so long as the sharpness is small enough for gradient descent to be stable ($<2/\eta$, for vanilla gradient descent), gradient descent has an overwhelming tendency to continually increase the sharpness. [...] We call this phenomenon progressive sharpening. By "overwhelming tendency," we mean that gradient descent can occasionally decrease the sharpness (especially at the beginning of training), but these brief decreases always seem be followed by a return to continual increase. [...] after the sharpness initially crosses $2/\eta$ (the breakeven point), gradient descent enters a regime we call the Edge of Stability, in which (1) the sharpness hovers right at, or just above, the value $2/\eta$; and (2) the train loss behaves non-monotonically over short timescales, yet decreases consistently over long timescales. [...] Training finishes at time 14.91, so gradient descent at any stable step size would require at least $14.91/0.000897=16,622$ iterations. Yet empirically, this network can be trained to completion at the larger, "Edge of Stability" step size of $\eta=0.16$ in just 329 iterations. [...] Observe that in each case, the sharpness rises until reaching the MSS given by Equation 1, and then plateaus there.
```

## Method

The paper trains fully connected networks with tanh, ReLU, ELU, softplus and hardtanh activations; convolutional networks with max pooling or average pooling; batch-normalized networks; a ResNet and a VGG on CIFAR-10; a transformer on WikiText-2; deep linear networks on Gaussian data; and a one-hidden-layer tanh network on a synthetic regression task. It uses mean squared error and cross-entropy loss. Most experiments train on a $5{,}000$-example subset of CIFAR-10; the standard-architecture experiments use the full CIFAR-10 training set.

Sharpness is computed as the largest eigenvalue of the Hessian of the training loss. For the batch-normalized networks of Appendix K, at very small step sizes this measurement at the iterates themselves plateaus a little below $2/\eta$; the paper instead tracks the maximum sharpness on a grid of eight points between successive iterates, and that quantity rises to $2/\eta$ and hovers there. The paper also runs gradient flow by numerically integrating the gradient flow ordinary differential equation, which separates progressive sharpening from the instability caused by a finite step size.

## Remarks

- The behaviour is reported for full-batch gradient descent. During stochastic gradient descent the sharpness does not settle at a fixed value in the same way (Section 6).
- With cross-entropy loss the sharpness often drops near the end of training, as the margins of the predictions grow (Appendix A and Appendix C).
- For shallow or wide networks, or easy datasets, the sharpness may rise only a little, and stable step sizes may be reasonable (Appendix A).
- With non-differentiable components such as ReLU, instability sometimes begins when the sharpness is a little below $2/\eta$ (Appendix A). For the fully connected ReLU network of Figure 41, the training loss starts behaving non-monotonically and the sharpness begins to plateau before the sharpness hits $2/\eta$ (Appendix J); Figures 43, 45 and 47 behave the same way.
- On the Chebyshev degree 5 dataset of Appendix L, after the sharpness hits $2/\eta$ the training loss first undergoes a temporary period of non-monotonicity in which no progress is made, and then decreases monotonically until training is finished.
- On the deep linear network of Appendix L, the training loss does not really behave non-monotonically: for each step size there is a brief blip at some point, but otherwise it decreases monotonically.
- The paper does not claim that the sharpness is related to generalization.
