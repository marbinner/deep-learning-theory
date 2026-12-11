---
type: assumption
title: "LeCun initialization with a weight scale of √2"
summary: Every weight of a layer of fan-in m is drawn from a normal distribution of variance two over m, so that the weight standard deviation is the square root of two over the square root of m.
axis: initialization
source: "[[lewkowycz2020large]]"
locator: "Appendix A, line 916; also line 921"
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

Every weight of a layer of fan-in $m$ is drawn independently from $\mathcal{N}(0,2/m)$, so that its standard deviation is $\sqrt{2}/\sqrt{m}$. The source calls this LeCun initialization with $\sigma_w=\sqrt{2}$, where $\sigma_w$ is the width-independent coefficient of the weight standard deviation.

```quote
Figures 3d,3e,3f. Wide ResNet 28-18 trained on CIFAR10 with SGD (no momentum). Batch size of $128$, LeCun initialization with $\sigma_{w}=\sqrt{2},\sigma_{b}=0$, $L_{2}=0$.
```

## Remarks

- The Wide ResNet of Figures 3d to 3f has zero biases; the convolutional network of Figures 5a and 5b uses the same weight scale with $\sigma_b=0.05$ (Appendix A, line 921).
- The catalogue's LeCun initialization has $\sigma_w=1$, that is, weight variance $1/m$; this condition is the same scheme with $\sigma_w=\sqrt{2}$.
