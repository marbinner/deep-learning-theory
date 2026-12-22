---
type: assumption
summary: The network is fully connected with two hidden layers of 8192 ReLU units with biases, and its output is measured from its value at initialization.
axis: architecture
source: "[[karkada2026predicting]]"
locator: "Section 6 and Appendix G"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The network is fully connected with two hidden layers of width $m = 8192$, ReLU units and biases. Its output at time $t$ is $f(x; \theta_t) - f(x; \theta_0)$, so it is zero at initialization.

```quote
In order to avoid network outputs exploding for $\zeta\ll 1$, we have all MLPs output the difference $f({\bm{x}};\theta_{t})-f({\bm{x}};\theta_{0})$ for network parameters at gradient step $t$ being $\theta_{t}$.
```

## Remarks

- The source calls it a three-layer network and gives its depth as the number of hidden layers, 2.
- Variations of the experiment use a network of another depth and one of width 1024 (Appendix G, Fig. 20).
