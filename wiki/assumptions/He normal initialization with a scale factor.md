---
type: assumption
summary: The biases are initialized to zero and all other parameters with the He normal algorithm, with a scale factor.
axis: initialization
source: "[[maennel2020what]]"
locator: "Appendix A.3"
review: draft
---

The biases are initialized to zero, and all other parameters (convolutional filters and the weight matrices of the dense layers) are initialized with the He normal algorithm, with a scale factor `init_scale`.

```quote
All biases in the models are initialized with zeros, while all the other parameters (convolutional filters and weight matrices of the dense layers) are initialized using He normal algorithm [21] with init_scale scaling.
```

## Remarks

- The scale factor `init_scale` is a hyperparameter the source sets per experiment; it is not the same as the initialization scheme.
