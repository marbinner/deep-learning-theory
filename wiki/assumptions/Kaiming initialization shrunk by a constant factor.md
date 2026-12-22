---
type: assumption
summary: All weights are drawn by the Kaiming scheme and then multiplied by one small constant, 0.01 or 0.1, so that training starts close to the origin.
axis: initialization
source: "[[gronich2026implicit]]"
locator: "Appendix D.1 and D.2"
uses: ["[[He initialization]]"]
review: draft
---

The weights are drawn by the scheme of [[He initialization|Kaiming initialization]] and then all multiplied by one constant below one. In the source's two-layer networks on MNIST the constant is 0.01, and the scheme is used without the correction for the activation. In its convolutional network on CIFAR-10 the constant is 0.1, and the scheme has the correction for ReLU.

```quote
Network parameters are initialized using Kaiming (He et al., 2015), with no corrections for non-linearities, and multiplied by a uniform factor $\alpha=0.01$. [...] Initialization was done according to (He et al., 2015) with the ReLU correction, and weights later scaled by $\alpha=0.1$.
```

## Remarks

- The source does not say whether the weights are Gaussian or uniform.
