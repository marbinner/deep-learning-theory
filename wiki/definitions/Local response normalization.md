---
type: definition
kind: object
family: normalization
summary: A layer that divides the activity of each channel at each spatial position by a power of the sum of the squared activities of its neighbouring channels, used in AlexNet.
axis: architecture
aliases: [LRN]
source: "[[AlexNet]]"
locator: "Section 3.3"
normalizes-over: channel
centres: no
learned-scale: no
learned-shift: no
batch-statistics: no
review: draft
---

**Local response normalization** is a layer that divides the activity of each channel at each spatial position by a power of the sum of the squared activities of its neighbouring channels at the same position. It subtracts no mean, and it has no learned gain or shift.

Let $a_{c,uv}$ be the activity of channel $c$ at spatial position $(u,v)$ in a layer of $m$ channels, computed after the activation function. With $q$ adjacent channels in the sum, local response normalization computes

$$\bar a_{c,uv} = \frac{a_{c,uv}}{\left(\kappa + \alpha \sum_{j=\max(0,\,c-q/2)}^{\min(m-1,\,c+q/2)} a_{j,uv}^2\right)^{\beta}},$$

where $\bar a_{c,uv}$ replaces $a_{c,uv}$ in the layer, and $\kappa$, $\alpha$ and $\beta$ are constants. The sum runs over the $q$ channels around $c$ in the fixed ordering of the channels, at the same spatial position, clipped at the two ends of the layer.

```quote
However, we still find that the following local normalization scheme aids generalization. Denoting by $a^i_{x,y}$ the activity of a neuron computed by applying kernel $i$ at position $(x,y)$ and then applying the ReLU nonlinearity, the response-normalized activity $b^i_{x,y}$ is given by the expression [...] where the sum runs over $n$ “adjacent” kernel maps at the same spatial position, and $N$ is the total number of kernels in the layer. [...] This sort of response normalization implements a form of lateral inhibition inspired by the type found in real neurons, creating competition for big activities amongst neuron outputs computed using different kernels. The constants $k$, $n$, $\alpha$, and $\beta$ are hyper-parameters whose values are determined using a validation set; we used $k = 2$, $n = 5$, $\alpha = 10^{-4}$, and $\beta = 0.75$.
```

> [!notation]
> - $a$ — the activity of a channel at a spatial position, before normalization; $a_{c,uv}$ is that of channel $c$ at position $(u,v)$.
> - $\bar a_{c,uv}$ — the response-normalized activity of channel $c$ at position $(u,v)$.
> - $c$ — the index of a channel.
> - $u$, $v$ — a spatial position in a feature map.
> - $q$ — the number of adjacent channels in the sum.
> - $\kappa$ — a constant added to the sum before the power is taken.
> - $\alpha$ — the coefficient of the sum of squared activities.
> - $\beta$ — the exponent that the sum is raised to.

## Remarks

- The constants are hyper-parameters chosen on a validation set. In the network of the source they are $\kappa = 2$, $q = 5$, $\alpha = 10^{-4}$ and $\beta = 0.75$, and the normalization follows the rectified linear unit in the first and second convolutional layers ([[AlexNet]], Sections 3.3 and 3.5).
- The sum runs over channels at one spatial position of one example, so the layer uses no statistic of the batch, and the formula is the same in training and in inference.
- The source writes the activity of a kernel as `a^i_{x,y}`, the normalized activity as `b^i_{x,y}`, the number of adjacent kernels as `n`, the total number of kernels as `N`, and the constants as `k`, `\alpha` and `\beta`. This note writes them $a_{c,uv}$, $\bar a_{c,uv}$, $q$, $m$, $\kappa$, $\alpha$ and $\beta$, because $n$ is the number of training examples and $k$ is an index in this wiki, and $m$ is the width of a layer.
- It is not a local contrast normalization: the source states that its scheme does not subtract the mean activity, and that it would more correctly be called "brightness normalization" for that reason ([[AlexNet]], Section 3.3).
- The source reports that the normalization reduces the top-1 and top-5 error rates of its network by 1.4% and 1.2%, and that a four-layer CNN on CIFAR-10 reaches a 13% test error rate without it and 11% with it ([[AlexNet]], Section 3.3).