---
type: assumption
title: "NTK normalization with a weight scale of √2"
summary: "The network uses the source's NTK normalization with a weight scale of the square root of two: every weight of a layer of fan-in m has variance two over m, and the biases are zero."
axis: initialization
source: "[[lewkowycz2020large]]"
locator: "Appendix A, line 914; also line 918"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Every weight of a layer of fan-in $m$ is drawn independently from $\mathcal{N}(0,2/m)$, so that its standard deviation is $\sqrt{2}/\sqrt{m}$. The source calls this NTK normalization with $\sigma_w=\sqrt{2}$, and NTK initialization for the networks of Figures 4 and 6. The biases are zero.

```quote
Figure 3a,3b,3c. Fully connected, three hidden layers $w=2048$, ReLU non-linearity trained using SGD (no momentum) on MNIST. Batch size$=512$, using NTK normalization, $\sigma_{w}=\sqrt{2},\sigma_{b}=0$.
```

## Remarks

- The source sets the bias scale to zero in these experiments (Appendix A, line 914) and in the NTK initialization of Figures 4 and 6 (line 918).
- The variance is two over the fan-in because the source takes $\sigma_w=\sqrt{2}$; without the scale it is one over the fan-in.
