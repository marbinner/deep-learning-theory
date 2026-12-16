---
type: assumption
summary: The weights in the plateau experiments are initialized by Kaiming initialization and all biases are set to zero.
axis: initialization
source: "[[wang2023plateau]]"
locator: "Section 5 and Appendix D"
review: draft
---

The weights of the network are initialized with Kaiming initialization, and every bias term is initialized to zero. In the initialization-scale sweep the weight matrices of each layer are additionally rescaled so that the network output is scaled by a factor (the standard setting has output scale one; smaller scales are also tested).

```quote
We use Kaiming initialization (He et al., 2015) for the weights and set all bias terms as zeros.
```

## Remarks

- The source reports the Kaiming initialization and zero biases in Section 5 and repeats the setup in Appendix D.
- In the default MNIST experiments the weights are scaled so that the output is scaled by $0.001$ (Section 5); the sweep compares output scales $1, 0.1, 0.01$ and $0.001$ (Section 5, Figure 6).
